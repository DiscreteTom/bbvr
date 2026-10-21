//! Shootable controls for every interface except the main menu.
//!
//! Each control is a one-hit-point cube with engine-rendered text beside it.
//! One shared ball flies from the gun, selects the first cube it crosses, and
//! returns after a miss. Screens keep their own text layout and turn the
//! resulting entity into their existing action.

use draclyn::ecs::prelude::{ChildOf, Component, Entity, QueryState, Resource, World};
use draclyn::{
    despawn_recursive, Color, I18nKey, LabelBuilder, Mesh3D, Quat, SpriteTexture, TextAlign, Time,
    Transform, Translated, UiNode, UiPresenter, Vec2, Vec3,
};

use crate::game::components::{CubePose, PanelRoot};
use crate::game::digits::NumberPage;
use crate::game::hp_text::face_rotation;
use crate::game::i18n::Key;
use crate::game::tuning::{
    block_color, block_size, HP_NUMBER_COLOR, HP_NUMBER_HEIGHT, HP_NUMBER_LIFT, MENU_BALL_RADIUS,
    MENU_MISS_SECS, MENU_RETURN_SECS, MENU_SHOT_SPEED,
};
use crate::sim::Rng;

const LABEL_CANVAS: Vec2 = Vec2::new(640.0, 112.0);
const LABEL_METERS: Vec2 = Vec2::new(0.42, 0.0735);
const LABEL_FONT: f32 = 46.0;
const SMALL_LABEL_CANVAS: Vec2 = Vec2::new(192.0, 112.0);
const SMALL_LABEL_METERS: Vec2 = Vec2::new(0.126, 0.0735);
const LABEL_DROP: f32 = 0.075;
const BUTTON_DEPTH: f32 = 0.07;
const BUTTON_REACH: f32 = 6.0;

/// Marks one cube that acts as an interface control.
#[derive(Component, Clone, Copy)]
pub struct BlockButton {
    pub side: f32,
    root: Entity,
    base: Vec3,
    phase: f32,
    spin: Vec3,
    label: Entity,
    numbers: [Entity; 3],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Flying,
    Returning,
}

struct Shot {
    entity: Entity,
    phase: Phase,
    elapsed: f32,
    position: Vec3,
    velocity: Vec3,
    return_from: Vec3,
    return_velocity: Vec3,
    return_elapsed: f32,
}

/// The one interface ball and the control it most recently selected.
#[derive(Resource, Default)]
pub struct BlockUi {
    root: Option<Entity>,
    pressed: Option<Entity>,
    shot: Option<Shot>,
}

/// The parts of a spawned control a screen may need to keep.
pub struct Button {
    pub cube: Entity,
    pub label: Entity,
}

/// Register `root` as the interface currently driven by the shared ball.
pub fn open(world: &mut World, root: Entity) {
    if world.get_resource::<BlockUi>().is_none() {
        world.insert_resource(BlockUi::default());
    }
    let mut ui = world.resource_mut::<BlockUi>();
    ui.root = Some(root);
    ui.pressed = None;
}

/// Unregister `root` when its screen closes.
pub fn close(world: &mut World, root: Entity) {
    if world.get_resource::<BlockUi>().is_none() {
        return;
    }
    let mut ui = world.resource_mut::<BlockUi>();
    if ui.root == Some(root) {
        ui.root = None;
        ui.pressed = None;
    }
}

/// Whether a shootable screen is up.
pub fn is_active(world: &World) -> bool {
    world
        .get_resource::<BlockUi>()
        .is_some_and(|ui| ui.root.is_some())
}

/// Whether the interface ball is out or on its way home.
pub fn shot_in_flight(world: &World) -> bool {
    world
        .get_resource::<BlockUi>()
        .is_some_and(|ui| ui.shot.is_some())
}

/// Keep an interface ball at the same camera-local position when the room rig
/// jumps during a start, continue or recentre.
pub(crate) fn follow_rig(world: &mut World, delta: Transform) {
    let Some(mut shot) = world
        .get_resource_mut::<BlockUi>()
        .and_then(|mut ui| ui.shot.take())
    else {
        return;
    };
    let move_point = |point: Vec3| delta.translation + delta.rotation * (delta.scale * point);
    shot.position = move_point(shot.position);
    shot.return_from = move_point(shot.return_from);
    shot.return_velocity = delta.rotation * (delta.scale * shot.return_velocity);
    shot.velocity = delta.rotation * (delta.scale * shot.velocity);
    if let Some(mut transform) = world.get_mut::<Transform>(shot.entity) {
        transform.translation = shot.position;
    }
    super::trails::transform_points(world, shot.entity, delta);
    world.resource_mut::<BlockUi>().shot = Some(shot);
}

/// Take the control selected this frame. A screen consumes this once.
pub fn take_pressed(world: &mut World) -> Option<Entity> {
    world
        .get_resource_mut::<BlockUi>()
        .and_then(|mut ui| ui.pressed.take())
}

/// Test hook: stand in for a ball striking `cube`.
#[cfg(test)]
pub fn press_for_test(world: &mut World, cube: Entity) {
    if world.get_resource::<BlockUi>().is_none() {
        world.insert_resource(BlockUi::default());
    }
    world.resource_mut::<BlockUi>().pressed = Some(cube);
}

/// A point in a logical interface canvas, in the root's local meters.
pub fn local(canvas: Vec2, meters: Vec2, pixel: Vec2, depth: f32) -> Vec3 {
    Vec3::new(
        (pixel.x / canvas.x - 0.5) * meters.x,
        (0.5 - pixel.y / canvas.y) * meters.y,
        depth,
    )
}

/// Spawn a one-hit-point cube and a translated text label.
pub fn button(
    world: &mut World,
    root: Entity,
    at: Vec3,
    tile: &SpriteTexture,
    label: Key,
) -> Button {
    let side = block_size();
    let cube = spawn_cube(world, root, at, side);
    let numbers = spawn_hp(world, root, at, side, tile);
    let text = label.tr(crate::game::i18n::language_of(world));
    let (label_presenter, label_entity) = spawn_label(
        world,
        root,
        at,
        &text,
        LABEL_CANVAS,
        LABEL_METERS,
        LABEL_FONT,
    );
    world.entity_mut(label_entity).insert(Translated(label));
    world
        .entity_mut(cube)
        .insert(button_motion(root, at, side, label_presenter, numbers));
    Button {
        cube,
        label: label_entity,
    }
}

/// Spawn a control whose text is written by its screen and refreshed in place.
pub fn button_with_text(
    world: &mut World,
    root: Entity,
    at: Vec3,
    tile: &SpriteTexture,
    text: &str,
) -> Button {
    let side = block_size();
    let cube = spawn_cube(world, root, at, side);
    let numbers = spawn_hp(world, root, at, side, tile);
    let (label_presenter, label) = spawn_label(
        world,
        root,
        at,
        text,
        SMALL_LABEL_CANVAS,
        SMALL_LABEL_METERS,
        LABEL_FONT,
    );
    world
        .entity_mut(cube)
        .insert(button_motion(root, at, side, label_presenter, numbers));
    Button { cube, label }
}

/// One shared number tile for a screen's controls.
pub fn number_tile() -> SpriteTexture {
    NumberPage::up_to(1).tile(1)
}

fn spawn_cube(world: &mut World, root: Entity, at: Vec3, side: f32) -> Entity {
    world
        .spawn((
            Mesh3D::cube(side, block_color(1)).single_sided(),
            Transform {
                translation: at,
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id()
}

fn spawn_hp(
    world: &mut World,
    root: Entity,
    at: Vec3,
    side: f32,
    tile: &SpriteTexture,
) -> [Entity; 3] {
    let page = NumberPage::up_to(1);
    let size = Vec2::new(HP_NUMBER_HEIGHT * page.aspect(), HP_NUMBER_HEIGHT);
    std::array::from_fn(|index| {
        let axis = [Vec3::X, Vec3::Y, Vec3::Z][index];
        let mut mesh = Mesh3D::quad(size, HP_NUMBER_COLOR)
            .textured(tile.clone())
            .blended()
            .single_sided()
            .unlit();
        mesh.unlit = true;
        world
            .spawn((
                mesh,
                Transform {
                    translation: at + axis * (side * 0.5 + HP_NUMBER_LIFT),
                    rotation: face_rotation(Vec3::Y, axis),
                    ..Default::default()
                },
                ChildOf(root),
            ))
            .id()
    })
}

fn spawn_label(
    world: &mut World,
    root: Entity,
    at: Vec3,
    text: &str,
    canvas: Vec2,
    meters: Vec2,
    font_size: f32,
) -> (Entity, Entity) {
    let presenter = world
        .spawn((
            UiPresenter::panel(canvas, meters),
            PanelRoot,
            Transform {
                translation: at - Vec3::Y * LABEL_DROP + Vec3::Z * BUTTON_DEPTH,
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();
    let label = LabelBuilder::new(text)
        .font_size(font_size)
        .colored(Color::WHITE)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(presenter));
    (presenter, label)
}

fn button_motion(
    root: Entity,
    at: Vec3,
    side: f32,
    label: Entity,
    numbers: [Entity; 3],
) -> BlockButton {
    let seed = at.x.to_bits() as u64
        ^ (at.y.to_bits() as u64).rotate_left(17)
        ^ (at.z.to_bits() as u64).rotate_left(33);
    let mut rng = Rng::new(seed);
    BlockButton {
        side,
        root,
        base: at,
        phase: rng.unit() * core::f32::consts::TAU,
        spin: Vec3::new(
            signed_speed(&mut rng, 0.04, 0.12),
            signed_speed(&mut rng, 0.08, 0.22),
            signed_speed(&mut rng, 0.03, 0.10),
        ),
        label,
        numbers,
    }
}

fn signed_speed(rng: &mut Rng, low: f32, high: f32) -> f32 {
    let speed = low + rng.unit() * (high - low);
    if rng.bool_with(0.5) {
        speed
    } else {
        -speed
    }
}

/// Move the interface ball, select a cube, and fire when the trigger goes down.
pub fn update(world: &mut World, dt: f32) {
    if world.get_resource::<BlockUi>().is_none() {
        world.insert_resource(BlockUi::default());
    }
    if is_active(world) {
        animate(world);
    }
    let mut shot = world
        .get_resource_mut::<BlockUi>()
        .and_then(|mut ui| ui.shot.take());
    if let Some(mut shot) = shot.take() {
        shot.elapsed += dt;
        match shot.phase {
            Phase::Flying => {
                let Some((_, _direction)) = super::menu::aim_ray(world) else {
                    world.resource_mut::<BlockUi>().shot = Some(shot);
                    return;
                };
                let next = shot.position + shot.velocity * dt;
                if let Some((cube, at)) = hit_segment(world, shot.position, next) {
                    let seed = shot.elapsed.to_bits()
                        ^ shot.position.x.to_bits().rotate_left(7)
                        ^ shot.position.y.to_bits().rotate_left(13)
                        ^ shot.position.z.to_bits().rotate_left(19);
                    super::feedback::impact(world, at, true);
                    super::break_fx::start_at(world, None, at, seed);
                    begin_return(&mut shot, at);
                    dim_ball(world, shot.entity);
                    world.resource_mut::<BlockUi>().pressed = Some(cube);
                    if let Some(mut transform) = world.get_mut::<Transform>(shot.entity) {
                        transform.translation = shot.position;
                    }
                    world.resource_mut::<BlockUi>().shot = Some(shot);
                    return;
                }
                shot.position = next;
                if shot.elapsed >= MENU_MISS_SECS {
                    let from = shot.position;
                    begin_return(&mut shot, from);
                    dim_ball(world, shot.entity);
                }
            }
            Phase::Returning => {
                let target = super::menu::aim_ray(world)
                    .map(|(origin, _)| origin)
                    .unwrap_or(shot.position);
                shot.return_elapsed += dt;
                let t = (shot.return_elapsed / MENU_RETURN_SECS).clamp(0.0, 1.0);
                shot.position = hermite(
                    shot.return_from,
                    target,
                    shot.return_velocity * MENU_RETURN_SECS,
                    Vec3::ZERO,
                    t,
                );
                if t >= 1.0 {
                    super::feedback::home(world, target, None);
                    despawn_recursive(world, shot.entity);
                    return;
                }
            }
        }
        if let Some(mut transform) = world.get_mut::<Transform>(shot.entity) {
            transform.translation = shot.position;
        }
        world.resource_mut::<BlockUi>().shot = Some(shot);
        return;
    }

    if !is_active(world) {
        return;
    }
    let Some((origin, direction)) = super::menu::aim_ray(world) else {
        return;
    };
    let hand = super::aim::preferred_hand(world);
    if !super::input::fire_pressed(world, hand) {
        return;
    }
    let entity = world
        .spawn((
            Mesh3D::sphere(MENU_BALL_RADIUS, Color::rgb(0.90, 0.98, 1.0)),
            Transform::from_translation(origin),
        ))
        .id();
    super::trails::attach(world, entity, Color::rgb(0.90, 0.98, 1.0));
    super::muzzle_fx::start_burst(
        world,
        None,
        super::muzzle_fx::Moment::Fired,
        origin,
        direction,
    );
    super::feedback::fired(world, origin);
    shot = Some(Shot {
        entity,
        phase: Phase::Flying,
        elapsed: 0.0,
        position: origin,
        velocity: direction.normalize_or_zero() * MENU_SHOT_SPEED,
        return_from: origin,
        return_velocity: Vec3::ZERO,
        return_elapsed: 0.0,
    });
    world.resource_mut::<BlockUi>().shot = shot;
}

/// The nearest control under the gun ray, as its world pose and cube side.
pub fn target(world: &mut World) -> Option<(Transform, f32)> {
    target_hit(world).map(|(placed, side, _)| (placed, side))
}

fn target_hit(world: &mut World) -> Option<(Transform, f32, Vec3)> {
    if !is_active(world) {
        return None;
    }
    let (origin, direction) = super::menu::aim_ray(world)?;
    let mut buttons = QueryState::<(Entity, &BlockButton)>::new(world);
    let mut nearest: Option<(Transform, f32, f32, Vec3)> = None;
    for (entity, button) in buttons.iter(world) {
        let placed = world_pose(world, entity)?;
        let local_origin = placed.rotation.inverse() * (origin - placed.translation);
        let local_ray = placed.rotation.inverse() * direction;
        let Some(t) = ray_box(
            local_origin,
            local_ray * BUTTON_REACH,
            button.side * 0.5,
            0.0,
        ) else {
            continue;
        };
        let distance = t * BUTTON_REACH;
        if nearest.map(|(_, at, _, _)| distance < at).unwrap_or(true) {
            nearest = Some((placed, distance, button.side, origin + direction * distance));
        }
    }
    nearest.map(|(placed, _, side, at)| (placed, side, at))
}

/// A straight beam from the drawn muzzle to the control under it.
pub fn laser_path(world: &mut World) -> Option<Vec<Vec3>> {
    let (origin, direction) = super::menu::aim_ray(world)?;
    let end = target_hit(world)
        .map(|(_, _, at)| at)
        .unwrap_or(origin + direction * BUTTON_REACH);
    let (translation, rotation) = world
        .get_resource::<CubePose>()
        .copied()
        .map(|pose| pose.rig())
        .unwrap_or((Vec3::ZERO, Quat::IDENTITY));
    Some(vec![
        rotation.inverse() * (origin - translation),
        rotation.inverse() * (end - translation),
    ])
}

fn animate(world: &mut World) {
    let time = world
        .get_resource::<Time>()
        .map(|time| time.elapsed_secs)
        .unwrap_or(0.0);
    let placed: Vec<(BlockButton, Transform)> = {
        let mut buttons = QueryState::<(Entity, &BlockButton, &mut Transform)>::new(world);
        let mut placed = Vec::new();
        for (_, button, mut transform) in buttons.iter_mut(world) {
            let bob = (time * 1.25 + button.phase).sin() * 0.018;
            transform.translation = button.base + Vec3::Y * bob;
            transform.rotation = Quat::from_rotation_y(button.spin.y * time + button.phase)
                * Quat::from_rotation_x(button.spin.x * time)
                * Quat::from_rotation_z(button.spin.z * time + button.phase * 0.5);
            placed.push((*button, *transform));
        }
        placed
    };
    for (button, cube) in placed {
        if let Some(mut label) = world.get_mut::<Transform>(button.label) {
            label.translation = cube.translation - Vec3::Y * LABEL_DROP + Vec3::Z * BUTTON_DEPTH;
        }
        let root = world_pose(world, button.root).unwrap_or_default();
        let eye = eye_world(world)
            .map(|eye| root.rotation.inverse() * (eye - root.translation))
            .unwrap_or(cube.translation + Vec3::Z);
        let to_eye = eye - cube.translation;
        for (index, number) in button.numbers.into_iter().enumerate() {
            let axis = [Vec3::X, Vec3::Y, Vec3::Z][index];
            let facing = cube.rotation * axis;
            let sign = if to_eye.dot(facing) < 0.0 { -1.0 } else { 1.0 };
            let local_axis = axis * sign;
            let normal = cube.rotation * local_axis;
            if let Some(mut transform) = world.get_mut::<Transform>(number) {
                transform.translation =
                    cube.translation + normal * (button.side * 0.5 + HP_NUMBER_LIFT);
                transform.rotation = cube.rotation * face_rotation(Vec3::Y, local_axis);
            }
        }
    }
}

fn eye_world(world: &World) -> Option<Vec3> {
    let head = world.get_resource::<super::components::Aim>()?.head;
    let (translation, rotation) = world
        .get_resource::<CubePose>()
        .copied()
        .map(|pose| pose.rig())
        .unwrap_or((Vec3::ZERO, Quat::IDENTITY));
    Some(translation + rotation * head)
}

fn hit_segment(world: &mut World, from: Vec3, to: Vec3) -> Option<(Entity, Vec3)> {
    let delta = to - from;
    if delta.length_squared() <= f32::EPSILON {
        return None;
    }
    let mut buttons = QueryState::<(Entity, &BlockButton)>::new(world);
    let mut nearest: Option<(Entity, f32)> = None;
    for (entity, button) in buttons.iter(world) {
        let placed = world_pose(world, entity)?;
        let local_from = placed.rotation.inverse() * (from - placed.translation);
        let local_to = placed.rotation.inverse() * (to - placed.translation);
        if let Some(t) = ray_box(
            local_from,
            local_to - local_from,
            button.side * 0.5,
            MENU_BALL_RADIUS,
        ) {
            if nearest.map(|(_, at)| t < at).unwrap_or(true) {
                nearest = Some((entity, t));
            }
        }
    }
    nearest.map(|(entity, t)| (entity, from + delta * t))
}

fn world_pose(world: &World, entity: Entity) -> Option<Transform> {
    let mut placed = *world.get::<Transform>(entity)?;
    let mut current = entity;
    while let Some(parent) = world.get::<ChildOf>(current) {
        let above = *world.get::<Transform>(parent.0)?;
        placed = Transform {
            translation: above.translation + above.rotation * placed.translation,
            rotation: above.rotation * placed.rotation,
            scale: above.scale * placed.scale,
        };
        current = parent.0;
    }
    Some(placed)
}

fn ray_box(origin: Vec3, delta: Vec3, half: f32, padding: f32) -> Option<f32> {
    let half = half + padding;
    let mut near = f32::NEG_INFINITY;
    let mut far = f32::INFINITY;
    for axis in 0..3 {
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

fn hermite(from: Vec3, to: Vec3, start_tangent: Vec3, end_tangent: Vec3, t: f32) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    from * h00 + start_tangent * h10 + to * h01 + end_tangent * h11
}

fn begin_return(shot: &mut Shot, from: Vec3) {
    shot.phase = Phase::Returning;
    shot.position = from;
    shot.return_from = from;
    shot.return_velocity = shot.velocity;
    shot.return_elapsed = 0.0;
}

fn dim_ball(world: &mut World, entity: Entity) {
    let dim = crate::game::tuning::BALL_RECALL_DIM;
    let color = Color::rgb(0.90 * dim, 0.98 * dim, dim);
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.color = color;
    }
    super::trails::recolor(world, entity, color);
}

#[cfg(test)]
mod tests;
