//! Shootable controls for every interface except the main menu.
//!
//! Each control is a one-hit-point cube with engine-rendered text beside it.
//! One shared ball flies from the gun, selects the first cube it crosses, and
//! returns after a miss. Screens keep their own text layout and turn the
//! resulting entity into their existing action.

mod buttons;

use draclyn::ecs::prelude::{ChildOf, Component, Entity, QueryState, Resource, World};
use draclyn::{despawn_recursive, Quat, SpriteTexture, Transform, Vec3};

use crate::game::components::CubePose;
use crate::game::menu_cube::{self, CubeVisual};
use crate::game::tuning::{MENU_MISS_SECS, MENU_RETURN_SECS, MENU_SHOT_SPEED};
use crate::sim::BallType;

const BUTTON_REACH: f32 = 6.0;

#[cfg(test)]
pub use buttons::{action_color, button};
pub use buttons::{button_with_text, remove_button, set_button_visible, Button};

/// Marks one cube that acts as an interface control.
#[derive(Component, Clone, Copy, Debug)]
pub struct BlockButton(pub CubeVisual);

/// Hit points on a control that takes more than one strike.
///
/// Ordinary menu controls omit this component and are destroyed by their first
/// hit. A multi-hit control owns its count and updates it when its screen
/// consumes the press.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlHits(pub u8);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Flying,
    Returning,
}

struct Shot {
    entity: Entity,
    ball: BallType,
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

/// Keep an interface ball at the same camera-local position when the container rig
/// jumps during a recentre or interface reset.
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

#[cfg(test)]
pub fn segment_hit_for_test(world: &mut World, from: Vec3, to: Vec3) -> Option<Entity> {
    hit_segment(world, from, to).map(|(entity, _)| entity)
}

/// One shared number tile for a screen's controls.
pub fn number_tile() -> SpriteTexture {
    crate::game::digits::menu_tile()
}

/// Set a control's remaining hit points and write the same number on its three
/// visible faces.
pub fn set_control_hits(world: &mut World, button: Button, hits: u8, tile: &SpriteTexture) {
    world.entity_mut(button.cube).insert(ControlHits(hits));
    for number in button.hp {
        if let Some(mut mesh) = world.get_mut::<draclyn::Mesh3D>(number) {
            mesh.texture = Some(tile.clone());
        }
    }
}

/// Move the interface ball, select a cube, and fire when the trigger goes down.
pub fn update(world: &mut World, dt: f32) {
    update_after_handover(world, dt, false);
}

/// Update shootable controls after this frame's gun handover was resolved.
///
/// The empty hand's pull belongs to the handover, not to the ball that would
/// otherwise hit a control.
pub(crate) fn update_after_handover(world: &mut World, dt: f32, took_gun: bool) {
    if world.get_resource::<BlockUi>().is_none() {
        world.insert_resource(BlockUi::default());
    }
    if is_active(world) {
        animate(world, dt);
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
                    let destroyed = world
                        .get::<ControlHits>(cube)
                        .map(|hits| hits.0 <= 1)
                        .unwrap_or(true);
                    super::feedback::impact(world, at, destroyed);
                    if destroyed {
                        super::break_fx::start_at(world, None, at, seed);
                    }
                    begin_return(&mut shot, at);
                    super::balls::dim_interface_ball(world, shot.entity, shot.ball);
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
                    super::balls::dim_interface_ball(world, shot.entity, shot.ball);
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
    if super::fade::switching(world) {
        return;
    }
    if took_gun {
        return;
    }
    let Some((origin, direction)) = super::menu::aim_ray(world) else {
        return;
    };
    let hand = super::aim::preferred_hand(world);
    if !super::input::fire_pressed(world, hand) {
        return;
    }
    let (entity, ball) = super::balls::spawn_interface_ball(world, origin);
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
        ball,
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
    target_hit(world).map(|(_, placed, side, _)| (placed, side))
}

fn target_hit(world: &mut World) -> Option<(Entity, Transform, f32, Vec3)> {
    if !is_active(world) {
        return None;
    }
    let (origin, direction) = super::menu::aim_ray(world)?;
    let mut buttons = QueryState::<(Entity, &BlockButton)>::new(world);
    let mut nearest: Option<(Entity, Transform, f32, f32, Vec3)> = None;
    for (entity, button) in buttons.iter(world) {
        let placed = world_pose(world, entity)?;
        let local_origin = placed.rotation.inverse() * (origin - placed.translation);
        let local_ray = placed.rotation.inverse() * direction;
        let Some(t) = ray_box(
            local_origin,
            local_ray * BUTTON_REACH,
            placed.scale.abs() * (button.0.side * 0.5),
            0.0,
        ) else {
            continue;
        };
        let distance = t * BUTTON_REACH;
        if nearest
            .map(|(_, _, _, at, _)| distance < at)
            .unwrap_or(true)
        {
            nearest = Some((
                entity,
                placed,
                distance,
                button.0.side,
                origin + direction * distance,
            ));
        }
    }
    nearest.map(|(entity, placed, _, side, at)| (entity, placed, side, at))
}

/// A straight beam from the drawn muzzle to the control under it.
pub fn laser_path(world: &mut World) -> Option<Vec<Vec3>> {
    if super::fade::switching(world) {
        return None;
    }
    let (origin, direction) = super::menu::aim_ray(world)?;
    let end = target_hit(world)
        .map(|(_, _, _, at)| at)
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

fn animate(world: &mut World, dt: f32) {
    let root = world
        .resource::<BlockUi>()
        .root
        .expect("the panel is active");
    let root_pose = world.get::<Transform>(root).copied().unwrap_or_default();
    let eye = eye_world(world).unwrap_or(root_pose.translation + root_pose.rotation * Vec3::Z);
    let cubes = {
        let mut buttons = QueryState::<&BlockButton>::new(world);
        buttons
            .iter(world)
            .map(|button| button.0)
            .collect::<Vec<_>>()
    };
    for cube in &cubes {
        menu_cube::animate(world, *cube, root_pose, eye);
    }
    let hovered = if super::fade::switching(world) {
        None
    } else {
        target_hit(world).map(|(entity, _, _, _)| entity)
    };
    for cube in cubes {
        menu_cube::animate_text(world, cube.label, hovered == Some(cube.entity), dt);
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
    let ball = super::balls::current_type(world);
    let radius = ball.diameter() * 0.5;
    let mut buttons = QueryState::<(Entity, &BlockButton)>::new(world);
    let mut nearest: Option<(Entity, f32)> = None;
    for (entity, button) in buttons.iter(world) {
        let placed = world_pose(world, entity)?;
        let local_from = placed.rotation.inverse() * (from - placed.translation);
        let local_to = placed.rotation.inverse() * (to - placed.translation);
        if let Some(t) = ray_box(
            local_from,
            local_to - local_from,
            placed.scale.abs() * (button.0.side * 0.5),
            radius,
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
            translation: above.translation + above.rotation * (above.scale * placed.translation),
            rotation: above.rotation * placed.rotation,
            scale: above.scale * placed.scale,
        };
        current = parent.0;
    }
    Some(placed)
}

fn ray_box(origin: Vec3, delta: Vec3, half: Vec3, padding: f32) -> Option<f32> {
    let mut near = f32::NEG_INFINITY;
    let mut far = f32::INFINITY;
    for axis in 0..3 {
        let half = half[axis] + padding;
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

#[cfg(test)]
mod tests;
