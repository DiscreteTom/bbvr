//! The cubes, their labels, and the geometry used to shoot them.

mod binding;
mod version;

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Modulate, Transform, Vec3};

use super::Item;
use crate::game::components::{Aim, CubePose};
use crate::game::menu_cube::{self, CubeVisual};
use crate::game::tuning::{MENU_HINT_BRIGHT_SECS, MENU_HINT_DIM_SECS, MENU_HINT_FADE_SECS};
pub(super) use binding::spawn;
pub(super) use project_components::menu::BUTTON_SIDE as CUBE_SIDE;
pub(super) const LASER_REACH: f32 = 6.0;
pub(super) const TITLE_BLOCK: f32 = CUBE_SIDE;
#[cfg(test)]
pub(super) const CUBE_RADIUS: f32 = CUBE_SIDE * 0.866_025_4;
#[cfg(test)]
pub(super) use project_components::menu::LABEL_DROP;
#[cfg(test)]
pub(super) use version::version_tag;
pub(super) use version::Version;

/// One selectable cube.
#[derive(Clone)]
pub(super) struct MenuCube {
    pub visual: CubeVisual,
    pub item: Item,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct TitleBlock {
    pub entity: Entity,
    #[cfg(test)]
    pub base: Vec3,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Item(Item),
    Title(Entity),
}

pub(super) struct Built {
    pub root: Entity,
    pub title_blocks: Vec<TitleBlock>,
    pub items: Vec<MenuCube>,
    pub hint: Hint,
    pub version: Option<Version>,
}

/// The one instruction under the title blocks, held in the menu's own frame so
/// it turns with the interface and keeps facing the player.
#[derive(Clone, Copy)]
pub(super) struct Hint {
    pub presenter: Entity,
    #[cfg(test)]
    pub text: Entity,
    pub base: Vec3,
}

/// Float and gently turn every cube, keep three `1`s on the sides visible to the
/// player, and stand the entry name below the cube. The text and numbers keep
/// their own rotations, so neither reads backward while the cube spins.
pub(super) fn animate(world: &mut World, root: Entity, items: &[MenuCube], hint: Hint) {
    let Some(root_pose) = world.get::<Transform>(root).copied() else {
        return;
    };
    let eye = eye_in_world(world).unwrap_or(root_pose.translation + root_pose.rotation * Vec3::Z);

    for cube in items {
        menu_cube::animate(world, cube.visual, root_pose, eye);
    }
    face_hint(world, hint, root_pose, eye);
}

/// Drive every entry label's one-shot hover response from the current target.
pub(super) fn animate_labels(
    world: &mut World,
    items: &[MenuCube],
    hovered: Option<Item>,
    dt: f32,
) {
    for cube in items {
        menu_cube::animate_text(world, cube.visual.label, hovered == Some(cube.item), dt);
    }
}

fn face_hint(world: &mut World, hint: Hint, root: Transform, eye: Vec3) {
    let eye = camera_in_world(world).unwrap_or(eye);
    let eye_local = root.rotation.inverse() * (eye - root.translation);
    let out = (eye_local - hint.base).normalize_or(Vec3::Z);
    if let Some(mut transform) = world.get_mut::<Transform>(hint.presenter) {
        transform.translation = hint.base;
        transform.rotation = crate::game::hp_text::face_rotation(Vec3::Y, out);
    }
    let time = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.elapsed_secs)
        .unwrap_or(0.0);
    let alpha = hint_alpha(time);
    world
        .entity_mut(hint.presenter)
        .insert(Modulate::alpha(alpha));
}

/// The hint's opacity through one relaxed pulse.
///
/// It starts dark, eases up, rests fully bright, eases down and starts over.
/// Unlike a sine wave, the bright phase has real dwell time rather than only
/// touching 100% for an instant.
pub(super) fn hint_alpha(elapsed: f32) -> f32 {
    let period = MENU_HINT_DIM_SECS + MENU_HINT_BRIGHT_SECS + 2.0 * MENU_HINT_FADE_SECS;
    let phase = elapsed.rem_euclid(period);
    let fade_in_end = MENU_HINT_DIM_SECS + MENU_HINT_FADE_SECS;
    let bright_end = fade_in_end + MENU_HINT_BRIGHT_SECS;
    let fade_out_end = bright_end + MENU_HINT_FADE_SECS;

    if phase < MENU_HINT_DIM_SECS {
        0.0
    } else if phase < fade_in_end {
        smoothstep((phase - MENU_HINT_DIM_SECS) / MENU_HINT_FADE_SECS)
    } else if phase < bright_end {
        1.0
    } else if phase < fade_out_end {
        smoothstep((fade_out_end - phase) / MENU_HINT_FADE_SECS)
    } else {
        0.0
    }
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn camera_in_world(world: &World) -> Option<Vec3> {
    let refs = world.get_resource::<crate::game::components::RigRefs>()?;
    let camera = world.get::<Transform>(refs.camera)?.translation;
    let pose = world.get_resource::<CubePose>()?;
    let (translation, rotation) = pose.rig();
    Some(translation + rotation * camera)
}

fn eye_in_world(world: &World) -> Option<Vec3> {
    let head = world.get_resource::<Aim>()?.head;
    let (translation, rotation) = world
        .get_resource::<CubePose>()
        .copied()
        .map(|pose| pose.rig())
        .unwrap_or((Vec3::ZERO, draclyn::Quat::IDENTITY));
    Some(translation + rotation * head)
}

/// The nearest cube under a ray, and where the ray enters it.
pub(super) fn hit_ray(
    world: &World,
    root: Entity,
    items: &[MenuCube],
    title_blocks: &[TitleBlock],
    origin: Vec3,
    direction: Vec3,
    reach: f32,
) -> Option<(Target, Vec3, Transform)> {
    let delta = direction * reach;
    let (target, t, pose) = first_hit(world, root, items, title_blocks, origin, delta, 0.0)?;
    Some((target, origin + delta * t, pose))
}

/// The nearest cube a moving shot crosses this frame.
pub(super) fn hit_segment(
    world: &World,
    root: Entity,
    items: &[MenuCube],
    title_blocks: &[TitleBlock],
    from: Vec3,
    to: Vec3,
) -> Option<(Target, Vec3)> {
    let delta = to - from;
    if delta.length() <= f32::EPSILON {
        return None;
    }
    let radius = crate::game::balls::current_type(world).diameter() * 0.5;
    let (target, t, _) = first_hit(world, root, items, title_blocks, from, delta, radius)?;
    Some((target, from + delta * t))
}

/// Both the laser and a moving ball use the visible, animated prefab geometry.
fn first_hit(
    world: &World,
    root: Entity,
    items: &[MenuCube],
    blocks: &[TitleBlock],
    origin: Vec3,
    delta: Vec3,
    padding: f32,
) -> Option<(Target, f32, Transform)> {
    let root_pose = *world.get::<Transform>(root)?;
    let buttons = items
        .iter()
        .map(|cube| (Target::Item(cube.item), cube.visual.entity, CUBE_SIDE));
    let title = blocks
        .iter()
        .map(|block| (Target::Title(block.entity), block.entity, TITLE_BLOCK));
    buttons
        .chain(title)
        .filter_map(|(target, entity, side)| {
            let placed = world_of(root_pose, *world.get::<Transform>(entity)?);
            let inverse = placed.rotation.inverse();
            let half = placed.scale.abs() * (side * 0.5) + Vec3::splat(padding);
            let t = ray_box(
                inverse * (origin - placed.translation),
                inverse * delta,
                half,
            )?;
            Some((target, t, placed))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Where a cube's centre is in the world, for aiming and tests.
#[cfg(test)]
pub(super) fn cube_center(world: &World, root: Entity, cube: &MenuCube) -> Option<Vec3> {
    let root_pose = *world.get::<Transform>(root)?;
    let local = *world.get::<Transform>(cube.visual.entity)?;
    Some(world_of(root_pose, local).translation)
}

fn world_of(root: Transform, local: Transform) -> Transform {
    Transform {
        translation: root.translation + root.rotation * (root.scale * local.translation),
        rotation: root.rotation * local.rotation,
        scale: root.scale * local.scale,
    }
}

/// Slab test against an axis-aligned box in the cube's own frame.
fn ray_box(origin: Vec3, delta: Vec3, half: Vec3) -> Option<f32> {
    let mut near = f32::NEG_INFINITY;
    let mut far = f32::INFINITY;
    for axis in 0..3 {
        let half = half[axis];
        let at = origin[axis];
        let along = delta[axis];
        if along.abs() < 1e-6 {
            if at < -half || at > half {
                return None;
            }
            continue;
        }
        let first = (-half - at) / along;
        let second = (half - at) / along;
        near = near.max(first.min(second));
        far = far.min(first.max(second));
        if near > far {
            return None;
        }
    }
    (far >= 0.0 && near <= 1.0).then_some(near.max(0.0))
}
