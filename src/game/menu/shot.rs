//! The single ball used to select a floating menu entry.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{despawn_recursive, Mesh3D, Transform, Vec3};

use crate::game::tuning::{MENU_BALL_RADIUS, MENU_MISS_SECS, MENU_RETURN_SECS, MENU_SHOT_SPEED};

use super::super::muzzle_fx::{self, Moment as MuzzleMoment};
use super::scene::MenuCube;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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

/// The menu's one ball. There is no second projectile until this one either
/// strikes an option or has flown back to the muzzle.
#[derive(Resource, Default)]
pub(crate) struct MenuShot {
    shot: Option<Shot>,
}

impl MenuShot {
    pub(crate) fn in_flight(&self) -> bool {
        self.shot.is_some()
    }

    #[cfg(test)]
    pub(super) fn entity(&self) -> Option<Entity> {
        self.shot.as_ref().map(|shot| shot.entity)
    }

    #[cfg(test)]
    pub(super) fn returning(&self) -> bool {
        self.shot
            .as_ref()
            .is_some_and(|shot| shot.phase == Phase::Returning)
    }

    #[cfg(test)]
    pub(super) fn position(&self) -> Option<Vec3> {
        self.shot.as_ref().map(|shot| shot.position)
    }
}

/// Fire the one ball when the gun's trigger goes down.
pub(super) fn fire(world: &mut World, _root: Entity, origin: Vec3, direction: Vec3) {
    let hand = super::super::aim::preferred_hand(world);
    let trigger = super::super::input::fire_pressed(world, hand);
    if !trigger {
        return;
    }
    if world
        .get_resource::<MenuShot>()
        .map(|shot| shot.shot.is_some())
        .unwrap_or(true)
    {
        return;
    }
    let entity = world
        .spawn((
            Mesh3D::sphere(MENU_BALL_RADIUS, draclyn::Color::rgb(0.90, 0.98, 1.0)),
            Transform::from_translation(origin),
        ))
        .id();
    super::super::trails::attach(world, entity, draclyn::Color::rgb(0.90, 0.98, 1.0));
    muzzle_fx::start_burst(world, None, MuzzleMoment::Fired, origin, direction);
    super::super::feedback::fired(world, origin);
    world.resource_mut::<MenuShot>().shot = Some(Shot {
        entity,
        phase: Phase::Flying,
        elapsed: 0.0,
        position: origin,
        velocity: direction.normalize_or_zero() * MENU_SHOT_SPEED,
        return_from: origin,
        return_velocity: Vec3::ZERO,
        return_elapsed: 0.0,
    });
}

/// Move the ball, select a cube it crosses, or begin its return after a miss.
pub(super) fn update(
    world: &mut World,
    dt: f32,
    root: Entity,
    items: &[MenuCube],
    title_blocks: &[super::scene::TitleBlock],
) {
    let Some(mut shot) = world
        .get_resource_mut::<MenuShot>()
        .and_then(|mut menu| menu.shot.take())
    else {
        return;
    };
    shot.elapsed += dt;

    match shot.phase {
        Phase::Flying => {
            let next = shot.position + shot.velocity * dt;
            if let Some((target, at)) =
                super::scene::hit_segment(world, root, items, title_blocks, shot.position, next)
            {
                let seed = shot.elapsed.to_bits()
                    ^ shot.position.x.to_bits().rotate_left(7)
                    ^ shot.position.y.to_bits().rotate_left(13)
                    ^ shot.position.z.to_bits().rotate_left(19);
                super::super::feedback::impact(world, at, true);
                super::super::break_fx::start_at(world, None, at, seed);
                begin_return(&mut shot, at);
                dim_ball(world, shot.entity);
                if let Some(mut transform) = world.get_mut::<Transform>(shot.entity) {
                    transform.translation = shot.position;
                }
                world.resource_mut::<MenuShot>().shot = Some(shot);
                match target {
                    super::scene::Target::Item(item) => super::select(world, item),
                    super::scene::Target::Title(entity) => super::break_title_block(world, entity),
                }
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
            if step_return(world, &mut shot, dt) {
                return;
            }
        }
    }

    if let Some(mut transform) = world.get_mut::<Transform>(shot.entity) {
        transform.translation = shot.position;
    }
    world.resource_mut::<MenuShot>().shot = Some(shot);
}

/// Keep a hit ball coming home after its screen has already changed.
pub(super) fn return_home(world: &mut World, dt: f32) {
    let Some(mut shot) = world
        .get_resource_mut::<MenuShot>()
        .and_then(|mut menu| menu.shot.take())
    else {
        return;
    };
    if shot.phase != Phase::Returning {
        let from = shot.position;
        begin_return(&mut shot, from);
        dim_ball(world, shot.entity);
    }
    if step_return(world, &mut shot, dt) {
        return;
    }
    if let Some(mut transform) = world.get_mut::<Transform>(shot.entity) {
        transform.translation = shot.position;
    }
    world.resource_mut::<MenuShot>().shot = Some(shot);
}

/// Keep an interface ball at the same camera-local position when the room rig
/// jumps during a start, continue or recentre.
pub(crate) fn follow_rig(world: &mut World, delta: Transform) {
    let Some(mut shot) = world
        .get_resource_mut::<MenuShot>()
        .and_then(|mut menu| menu.shot.take())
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
    super::super::trails::transform_points(world, shot.entity, delta);
    world.resource_mut::<MenuShot>().shot = Some(shot);
}

/// Cubic Hermite interpolation: `from`/`to` with tangents scaled to the curve's
/// unit parameter. Matching the outbound tangent at `t = 0` is what removes the
/// speed kink when the ball turns for home; a zero incoming tangent eases it into
/// the muzzle.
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
    let color = draclyn::Color::rgb(0.90 * dim, 0.98 * dim, dim);
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.color = color;
    }
    super::super::trails::recolor(world, entity, color);
}

fn step_return(world: &mut World, shot: &mut Shot, dt: f32) -> bool {
    let target = super::aim_ray(world)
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
        shot.position = target;
        super::super::feedback::home(world, target, None);
        despawn_recursive(world, shot.entity);
        return true;
    }
    false
}
