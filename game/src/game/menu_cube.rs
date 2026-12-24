//! The shared visual and motion of every one-hit-point menu control.

use draclyn::ecs::prelude::{ChildOf, Component, Entity, World};
use draclyn::{
    despawn_recursive, Color, LabelBuilder, Mesh3D, Quat, TextAlign, Transform, UiNode, Vec2, Vec3,
};

use crate::game::hp_text::face_rotation;
use crate::game::tuning::{
    HOVER_TEXT_PULSE_PEAK, HOVER_TEXT_PULSE_PEAK_AT, HOVER_TEXT_PULSE_SECS, HP_NUMBER_COLOR,
    HP_NUMBER_HEIGHT, HP_NUMBER_LIFT, MENU_TEXT_OUTLINE, TEXT_OUTLINE_COLOR,
};
use crate::sim::Rng;

pub(super) const BOB_AMPLITUDE: f32 = 0.018;

/// One label's hover response. `rest_scale` keeps any editor-authored scale,
/// while the elapsed time is `None` whenever the label is back at rest.
#[derive(Component, Clone, Copy, Debug)]
struct HoverText {
    elapsed: Option<f32>,
    hovered: bool,
    rest_scale: Vec3,
}

/// The label size and placement a control uses below its cube.
#[derive(Clone, Copy)]
pub struct LabelStyle {
    pub color: Color,
    pub canvas: Vec2,
    pub meters: Vec2,
    pub font_size: f32,
    pub drop: f32,
    pub depth: f32,
}

/// One spawned menu cube and every mesh that moves with it.
#[derive(Component, Clone, Copy, Debug)]
pub struct CubeVisual {
    pub entity: Entity,
    /// The world presenter that holds the word.
    pub label: Entity,
    /// The engine text entity inside the presenter.
    pub label_text: Entity,
    pub hp: [Entity; 3],
    pub side: f32,
    pub base: Vec3,
    pub phase: f32,
    pub spin: Vec3,
    rest_rotation: Quat,
    scale: Vec3,
    label_drop: f32,
    label_depth: f32,
}

/// Spawn the cube, its label, and its three `1`s.
pub fn spawn(
    world: &mut World,
    root: Entity,
    at: Vec3,
    text: &str,
    side: f32,
    style: LabelStyle,
    tile: draclyn::SpriteTexture,
) -> CubeVisual {
    let entity = world
        .spawn((
            Mesh3D::cube(side, style.color).single_sided(),
            Transform {
                translation: at,
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();
    let (label, label_text) = spawn_label(world, root, at, text, style);
    attach(
        world,
        root,
        entity,
        (label, label_text),
        side,
        Vec2::new(style.drop, style.depth),
        tile,
    )
}

/// Add motion and face numbers to a cube with an existing world-space label.
pub fn attach(
    world: &mut World,
    root: Entity,
    entity: Entity,
    (label, label_text): (Entity, Entity),
    side: f32,
    offset: Vec2,
    tile: draclyn::SpriteTexture,
) -> CubeVisual {
    let rest = *world.get::<Transform>(entity).expect("menu cube transform");
    let at = rest.translation;
    let rest_label_scale = world
        .get::<Transform>(label)
        .map(|transform| transform.scale)
        .unwrap_or(Vec3::ONE);
    let size = Vec2::new(
        HP_NUMBER_HEIGHT * crate::game::digits::tile_aspect(),
        HP_NUMBER_HEIGHT,
    );
    let hp = std::array::from_fn(|_| spawn_hp(world, root, tile.clone(), size));
    let seed = at.x.to_bits() as u64
        ^ (at.y.to_bits() as u64).rotate_left(17)
        ^ (at.z.to_bits() as u64).rotate_left(33);
    let mut rng = Rng::new(seed);
    let visual = CubeVisual {
        entity,
        label,
        label_text,
        hp,
        side,
        base: at,
        phase: rng.unit() * core::f32::consts::TAU,
        spin: Vec3::new(
            signed_speed(&mut rng, 0.04, 0.12),
            signed_speed(&mut rng, 0.08, 0.22),
            signed_speed(&mut rng, 0.03, 0.10),
        ),
        rest_rotation: rest.rotation,
        scale: rest.scale,
        label_drop: offset.x,
        label_depth: offset.y,
    };
    world.entity_mut(entity).insert(visual);
    world.entity_mut(label).insert(HoverText {
        elapsed: None,
        hovered: false,
        rest_scale: rest_label_scale,
    });
    visual
}

/// Bob and turn one control, keep its numbers on the player-facing side of
/// each axis, and turn its word square-on to the player.
pub fn animate(world: &mut World, cube: CubeVisual, root_pose: Transform, eye: Vec3) {
    let time = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.elapsed_secs)
        .unwrap_or(0.0);
    let eye_local = root_pose.rotation.inverse() * (eye - root_pose.translation);
    let up = Vec3::Y;
    let bob = (time * 1.25 + cube.phase).sin() * BOB_AMPLITUDE;
    let rotation = Quat::from_rotation_y(cube.spin.y * time + cube.phase)
        * Quat::from_rotation_x(cube.spin.x * time)
        * Quat::from_rotation_z(cube.spin.z * time + cube.phase * 0.5);
    let local = Transform {
        translation: cube.base + Vec3::Y * bob,
        rotation: cube.rest_rotation * rotation,
        scale: cube.scale,
    };
    if let Some(mut transform) = world.get_mut::<Transform>(cube.entity) {
        *transform = local;
    }
    let to_eye = eye_local - local.translation;
    for (number, axis) in cube.hp.into_iter().zip([Vec3::X, Vec3::Y, Vec3::Z]) {
        let facing = local.rotation * axis;
        let normal = if to_eye.dot(facing) < 0.0 {
            -facing
        } else {
            facing
        };
        face_number(
            world,
            local.translation,
            number,
            normal,
            up,
            cube.side * cube.scale.dot(axis).abs(),
        );
    }
    below_label(
        world,
        local.translation,
        cube.label,
        eye_local,
        up,
        cube.label_drop,
        cube.label_depth,
    );
}

/// Play or advance a button label's one-shot hover pulse.
///
/// Entering hover starts a pulse. Continuously hovering never restarts it, and
/// leaving mid-pulse lets it ease back to rest before the next hover can play
/// it again.
pub fn animate_text(world: &mut World, label: Entity, hovered: bool, dt: f32) {
    let scale = {
        let Some(mut text) = world.get_mut::<HoverText>(label) else {
            return;
        };
        if hovered && !text.hovered {
            text.elapsed = Some(0.0);
        }
        text.hovered = hovered;
        match text.elapsed {
            None => text.rest_scale,
            Some(elapsed) => {
                let elapsed = elapsed + dt.max(0.0);
                if elapsed >= HOVER_TEXT_PULSE_SECS {
                    text.elapsed = None;
                    text.rest_scale
                } else {
                    text.elapsed = Some(elapsed);
                    text.rest_scale * hover_text_scale(elapsed / HOVER_TEXT_PULSE_SECS)
                }
            }
        }
    };
    if let Some(mut transform) = world.get_mut::<Transform>(label) {
        transform.scale = scale;
    }
}

/// Return a label to its authored scale and forget any pending hover pulse.
///
/// Controls such as the settings level endpoints can hide while a pulse is in
/// flight. Resetting them prevents the pulse resuming from a stale point when
/// the control becomes visible again.
pub fn reset_text(world: &mut World, label: Entity) {
    let scale = {
        let Some(mut text) = world.get_mut::<HoverText>(label) else {
            return;
        };
        text.elapsed = None;
        text.hovered = false;
        text.rest_scale
    };
    if let Some(mut transform) = world.get_mut::<Transform>(label) {
        transform.scale = scale;
    }
}

/// The label's scale at `progress` through its one-shot hover pulse.
///
/// The rise is a fast cubic ease-out; the return is a smoothstep ease so the
/// peak turns cleanly into the shrink without a linear triangle.
pub(super) fn hover_text_scale(progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    if progress < HOVER_TEXT_PULSE_PEAK_AT {
        let t = progress / HOVER_TEXT_PULSE_PEAK_AT;
        let eased = 1.0 - (1.0 - t).powi(3);
        1.0 + (HOVER_TEXT_PULSE_PEAK - 1.0) * eased
    } else {
        let t = (progress - HOVER_TEXT_PULSE_PEAK_AT) / (1.0 - HOVER_TEXT_PULSE_PEAK_AT);
        let eased = t * t * (3.0 - 2.0 * t);
        1.0 + (HOVER_TEXT_PULSE_PEAK - 1.0) * (1.0 - eased)
    }
}

/// Remove a control, its word, and its three numbers together.
pub fn remove(world: &mut World, entity: Entity, label: Entity, hp: [Entity; 3]) {
    despawn_recursive(world, entity);
    despawn_recursive(world, label);
    for number in hp {
        despawn_recursive(world, number);
    }
}

fn spawn_label(
    world: &mut World,
    root: Entity,
    at: Vec3,
    text: &str,
    style: LabelStyle,
) -> (Entity, Entity) {
    let presenter = world
        .spawn((
            crate::game::panel::control(style.canvas, style.meters),
            Transform {
                translation: at - Vec3::Y * style.drop + Vec3::Z * style.depth,
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();
    let label_text = LabelBuilder::new(text)
        .font_size(style.font_size)
        .colored(Color::WHITE)
        .outlined(MENU_TEXT_OUTLINE)
        .outline_color(TEXT_OUTLINE_COLOR)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(presenter));
    (presenter, label_text)
}

fn spawn_hp(world: &mut World, root: Entity, tile: draclyn::SpriteTexture, size: Vec2) -> Entity {
    let mut mesh = Mesh3D::quad(size, HP_NUMBER_COLOR)
        .textured(tile)
        .sampler(
            draclyn::PbrMap::BaseColor,
            crate::game::digits::texture_sampler(),
        )
        .blended()
        .single_sided()
        .unlit();
    mesh.unlit = true;
    world
        .spawn((mesh, Transform::default(), ChildOf(root)))
        .id()
}

fn signed_speed(rng: &mut Rng, low: f32, high: f32) -> f32 {
    let speed = low + rng.unit() * (high - low);
    if rng.bool_with(0.5) {
        speed
    } else {
        -speed
    }
}

fn face_number(world: &mut World, center: Vec3, number: Entity, normal: Vec3, up: Vec3, side: f32) {
    let at = center + normal * (side * 0.5 + HP_NUMBER_LIFT);
    if let Some(mut transform) = world.get_mut::<Transform>(number) {
        transform.translation = at;
        transform.rotation = face_rotation(up, normal);
    }
}

fn below_label(
    world: &mut World,
    center: Vec3,
    label: Entity,
    eye: Vec3,
    up: Vec3,
    drop: f32,
    depth: f32,
) {
    let label_at = center - up * drop + Vec3::Z * depth;
    let out = (eye - label_at).normalize_or(Vec3::Z);
    if let Some(mut transform) = world.get_mut::<Transform>(label) {
        transform.translation = label_at;
        transform.rotation = face_rotation(up, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hover_text_pulse_rises_fast_peaks_then_eases_back_non_linearly() {
        assert!((hover_text_scale(0.0) - 1.0).abs() < 1e-6);
        assert!((hover_text_scale(1.0) - 1.0).abs() < 1e-6);
        assert!((hover_text_scale(HOVER_TEXT_PULSE_PEAK_AT) - HOVER_TEXT_PULSE_PEAK).abs() < 1e-6);

        let rising_at_half = hover_text_scale(HOVER_TEXT_PULSE_PEAK_AT * 0.5);
        let linear_rising = 1.0 + (HOVER_TEXT_PULSE_PEAK - 1.0) * 0.5;
        assert!(
            rising_at_half > linear_rising + 0.05,
            "the ease-out rise should lead a linear ramp: {rising_at_half} vs {linear_rising}"
        );

        let falling_fraction = 0.25;
        let falling = hover_text_scale(
            HOVER_TEXT_PULSE_PEAK_AT + (1.0 - HOVER_TEXT_PULSE_PEAK_AT) * falling_fraction,
        );
        let linear_falling = 1.0 + (HOVER_TEXT_PULSE_PEAK - 1.0) * (1.0 - falling_fraction);
        assert!(
            falling > linear_falling + 0.01,
            "the smoothstep return should hold near the peak instead of shrinking linearly: \
             {falling} vs {linear_falling}"
        );
    }
}
