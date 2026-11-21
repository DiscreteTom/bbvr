//! The two short bursts at the gun's muzzle.
//!
//! Every ball gets its own yellow burst as it leaves the locked volley point,
//! and its own blue burst when it reaches the gun again. The effects are
//! one-shot and deliberately brief: during a stream they should read as a
//! sequence of small events, not as a continuous flame or a trail.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    ChildOf, EmissionShape3D, ParticleProcessMaterial3D, Particles3D, Quat, Transform, Vec2, Vec3,
};

use crate::game::tuning::*;

/// Which of the gun's two moments a burst marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// A ball has just left the muzzle.
    Fired,
    /// A ball has just reached the muzzle again.
    Home,
}

/// The live muzzle bursts and how long each has left before it is despawned.
#[derive(Resource, Default)]
pub struct MuzzleBursts {
    active: Vec<(Entity, f32)>,
    next_seed: u32,
}

/// Start one burst at `at`, in the container's own space.
///
/// `dir` is the locked volley direction for a fired ball and is ignored for a
/// returning one, whose burst sprays in every direction.
pub(crate) fn start(world: &mut World, container: Entity, moment: Moment, at: Vec3, dir: Vec3) {
    start_burst(world, Some(container), moment, at, dir);
}

/// Start one burst at a world position. `parent` keeps the burst attached to a
/// moving scene node; `None` leaves it fixed at the point where the effect
/// happened, which is what the title menu needs for a particle that outlives the
/// cube grid's selection.
pub(crate) fn start_burst(
    world: &mut World,
    parent: Option<Entity>,
    moment: Moment,
    at: Vec3,
    dir: Vec3,
) {
    if world.get_resource::<MuzzleBursts>().is_none() {
        world.insert_resource(MuzzleBursts::default());
    }
    let seed = {
        let mut bursts = world.resource_mut::<MuzzleBursts>();
        let seed = bursts.next_seed.wrapping_mul(0x9E37_79B1)
            ^ match moment {
                Moment::Fired => 0xA511_E9B3,
                Moment::Home => 0x63D8_3595,
            };
        bursts.next_seed = bursts.next_seed.wrapping_add(1);
        seed
    };

    let aim = dir.normalize_or_zero();
    let rotation = if moment == Moment::Fired && aim != Vec3::ZERO {
        Quat::from_rotation_arc(Vec3::Y, aim)
    } else {
        Quat::IDENTITY
    };
    let amount = match moment {
        Moment::Fired => FIRE_BURST_PARTICLES,
        Moment::Home => HOME_BURST_PARTICLES,
    };
    let mut particles = Particles3D::new(amount)
        .with_lifetime(MUZZLE_BURST_SECS)
        .with_size(Vec2::splat(MUZZLE_BURST_SIZE))
        .with_material(material(moment))
        .with_seed(seed)
        .one_shot()
        .local_coords();
    particles.explosiveness_ratio = 1.0;
    particles.lifetime_randomness = 0.2;

    let entity = world
        .spawn((
            particles,
            Transform {
                translation: at,
                rotation,
                ..Default::default()
            },
        ))
        .id();
    if let Some(parent) = parent {
        world.entity_mut(entity).insert(ChildOf(parent));
    }
    world
        .resource_mut::<MuzzleBursts>()
        .active
        .push((entity, MUZZLE_BURST_SECS + MUZZLE_BURST_CLEANUP_PAD));
}

/// Despawn emitters whose one-shot burst has finished.
pub(crate) fn update(world: &mut World, dt: f32) {
    let Some(active) = world
        .get_resource_mut::<MuzzleBursts>()
        .map(|mut bursts| std::mem::take(&mut bursts.active))
    else {
        return;
    };
    let mut live = Vec::with_capacity(active.len());
    for (entity, left) in active {
        let left = left - dt;
        if left > 0.0 {
            live.push((entity, left));
        } else {
            world.despawn(entity);
        }
    }
    if let Some(mut bursts) = world.get_resource_mut::<MuzzleBursts>() {
        bursts.active = live;
    }
}

fn material(moment: Moment) -> ParticleProcessMaterial3D {
    match moment {
        Moment::Fired => ParticleProcessMaterial3D {
            direction: Vec3::Y,
            spread_deg: FIRE_BURST_SPREAD,
            initial_velocity_min: FIRE_BURST_VELOCITY_MIN,
            initial_velocity_max: FIRE_BURST_VELOCITY_MAX,
            damping_min: FIRE_BURST_DAMPING,
            damping_max: FIRE_BURST_DAMPING,
            scale_min: 0.75,
            scale_max: 1.1,
            scale_end_factor: 0.05,
            color: FIRE_BURST_COLOR,
            color_end: Some(FIRE_BURST_END_COLOR),
            emission_shape: EmissionShape3D::Sphere,
            emission_sphere_radius: FIRE_BURST_RADIUS,
            ..Default::default()
        },
        Moment::Home => ParticleProcessMaterial3D {
            direction: Vec3::Y,
            spread_deg: 180.0,
            initial_velocity_min: HOME_BURST_VELOCITY_MIN,
            initial_velocity_max: HOME_BURST_VELOCITY_MAX,
            damping_min: HOME_BURST_DAMPING,
            damping_max: HOME_BURST_DAMPING,
            scale_min: 0.75,
            scale_max: 1.1,
            scale_end_factor: 0.05,
            color: HOME_BURST_COLOR,
            color_end: Some(HOME_BURST_END_COLOR),
            emission_shape: EmissionShape3D::Sphere,
            emission_sphere_radius: HOME_BURST_RADIUS,
            ..Default::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;

    fn bursts(world: &mut World) -> Vec<(Color, Vec3)> {
        let mut emitters = QueryState::<(&Particles3D, &Transform)>::new(world);
        emitters
            .iter(world)
            .map(|(particles, transform)| (particles.material.color, transform.translation))
            .collect()
    }

    use draclyn::Color;

    #[test]
    fn every_ball_gets_a_yellow_fire_burst_and_a_blue_home_burst() {
        let mut world = World::new();
        let container = world.spawn(Transform::default()).id();
        let first = Vec3::new(0.0, 0.0, -0.8);
        let second = Vec3::new(0.1, 0.0, -0.8);
        let home = Vec3::new(0.1, 0.2, -0.8);

        start(&mut world, container, Moment::Fired, first, Vec3::Z);
        start(&mut world, container, Moment::Fired, second, Vec3::Z);
        start(&mut world, container, Moment::Home, home, Vec3::ZERO);

        let drawn = bursts(&mut world);
        assert_eq!(drawn.len(), 3, "two shots and one return, one burst each");
        assert_eq!(drawn[0], (FIRE_BURST_COLOR, first));
        assert_eq!(drawn[1], (FIRE_BURST_COLOR, second));
        assert_eq!(drawn[2], (HOME_BURST_COLOR, home));
    }

    #[test]
    fn a_fired_burst_follows_the_ball_down_the_shot() {
        let mut world = World::new();
        let container = world.spawn(Transform::default()).id();
        start(&mut world, container, Moment::Fired, Vec3::ZERO, Vec3::X);

        let mut emitters = QueryState::<(&Particles3D, &Transform)>::new(&mut world);
        let (particles, transform) = emitters.iter(&world).next().expect("a burst");
        assert!(particles.one_shot);
        assert!(
            particles.local_coords,
            "the container carries the burst with it"
        );
        assert_eq!(particles.explosiveness_ratio, 1.0);
        assert_eq!(particles.material.spread_deg, FIRE_BURST_SPREAD);
        assert!(
            (transform.rotation * Vec3::Y - Vec3::X).length() < 1e-5,
            "the yellow cone points the way the volley was fired"
        );
    }

    #[test]
    fn a_finished_muzzle_burst_takes_its_emitter_with_it() {
        let mut world = World::new();
        let container = world.spawn(Transform::default()).id();
        start(&mut world, container, Moment::Home, Vec3::ZERO, Vec3::ZERO);

        update(&mut world, MUZZLE_BURST_SECS + MUZZLE_BURST_CLEANUP_PAD);

        let mut emitters = QueryState::<&Particles3D>::new(&mut world);
        assert_eq!(emitters.iter(&world).count(), 0);
        assert!(world.resource::<MuzzleBursts>().active.is_empty());
    }
}
