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
    return_speed: f32,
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
    muzzle_fx::start_burst(world, None, MuzzleMoment::Fired, origin, direction);
    world.resource_mut::<MenuShot>().shot = Some(Shot {
        entity,
        phase: Phase::Flying,
        elapsed: 0.0,
        position: origin,
        velocity: direction.normalize_or_zero() * MENU_SHOT_SPEED,
        return_speed: 0.0,
    });
}

/// Move the ball, select a cube it crosses, or begin its return after a miss.
pub(super) fn update(world: &mut World, dt: f32, root: Entity, items: &[MenuCube]) {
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
            if let Some((item, at)) =
                super::scene::hit_segment(world, root, items, shot.position, next)
            {
                let seed = shot.elapsed.to_bits()
                    ^ shot.position.x.to_bits().rotate_left(7)
                    ^ shot.position.y.to_bits().rotate_left(13)
                    ^ shot.position.z.to_bits().rotate_left(19);
                super::super::break_fx::start_at(world, None, at, seed);
                despawn_recursive(world, shot.entity);
                super::select(world, item);
                return;
            }
            shot.position = next;
            if shot.elapsed >= MENU_MISS_SECS {
                shot.phase = Phase::Returning;
                if let Some((target, _)) = super::aim_ray(world) {
                    shot.return_speed = shot.position.distance(target) / MENU_RETURN_SECS;
                }
            }
        }
        Phase::Returning => {
            let target = super::aim_ray(world)
                .map(|(origin, _)| origin)
                .unwrap_or(shot.position);
            let to_gun = target - shot.position;
            let distance = to_gun.length();
            let step = shot.return_speed * dt;
            if distance <= step + 0.015 {
                muzzle_fx::start_burst(world, None, MuzzleMoment::Home, target, Vec3::ZERO);
                despawn_recursive(world, shot.entity);
                return;
            }
            shot.position += to_gun / distance * step;
        }
    }

    if let Some(mut transform) = world.get_mut::<Transform>(shot.entity) {
        transform.translation = shot.position;
    }
    world.resource_mut::<MenuShot>().shot = Some(shot);
}

/// Remove the ball with the menu, or when a new menu replaces it.
pub(super) fn clear(world: &mut World) {
    let shot = world
        .get_resource_mut::<MenuShot>()
        .and_then(|mut menu| menu.shot.take());
    if let Some(shot) = shot {
        despawn_recursive(world, shot.entity);
    }
}
