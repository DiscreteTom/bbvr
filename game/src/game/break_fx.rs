//! The spark burst a block leaves when its last hit point breaks it.
//!
//! A break is a one-shot 3D particle burst at the broken cell. It is deliberately
//! short and compact: bright enough to register through the cube's window, but
//! damped before the sparks can cross into the neighbouring part of the container.
//! The emitter lives in the container's own space, so working the container carries the
//! burst with the blocks it belongs to.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    ChildOf, EmissionShape3D, ParticleProcessMaterial3D, Particles3D, Transform, Vec2, Vec3,
};

use crate::game::tuning::*;
use crate::sim::grid::cell_center;

/// The live break emitters, and how long each has left before it is despawned.
#[derive(Resource, Default)]
pub struct BreakBursts {
    active: Vec<(Entity, f32)>,
}

/// Whether a break burst is still visible or waiting for cleanup.
pub fn busy(world: &World) -> bool {
    world
        .get_resource::<BreakBursts>()
        .is_some_and(|bursts| !bursts.active.is_empty())
}

/// Start one break burst at `cell`, parented to the container's root.
pub(crate) fn start(world: &mut World, container: Entity, cell: (i32, i32, i32)) {
    start_at(
        world,
        Some(container),
        cell_center(cell.0, cell.1, cell.2),
        seed_at(cell),
    );
}

/// Start one break burst at a world point. A parent keeps the particles with a
/// moving scene node; the menu uses `None` so its selection burst survives the
/// cube grid standing down.
pub(crate) fn start_at(world: &mut World, parent: Option<Entity>, at: Vec3, seed: u32) {
    if world.get_resource::<BreakBursts>().is_none() {
        world.insert_resource(BreakBursts::default());
    }

    let material = ParticleProcessMaterial3D {
        direction: Vec3::Y,
        spread_deg: 180.0,
        initial_velocity_min: BREAK_BURST_VELOCITY_MIN,
        initial_velocity_max: BREAK_BURST_VELOCITY_MAX,
        angular_velocity_min: 2.0,
        angular_velocity_max: 7.0,
        gravity: Vec3::new(0.0, BREAK_BURST_GRAVITY, 0.0),
        radial_accel_min: BREAK_BURST_RADIAL_ACCEL,
        radial_accel_max: BREAK_BURST_RADIAL_ACCEL * 1.6,
        damping_min: BREAK_BURST_DAMPING,
        damping_max: BREAK_BURST_DAMPING,
        scale_min: 0.7,
        scale_max: 1.15,
        scale_end_factor: 0.05,
        color: BREAK_BURST_COLOR,
        color_end: Some(BREAK_BURST_END_COLOR),
        emission_shape: EmissionShape3D::Sphere,
        emission_sphere_radius: BREAK_BURST_RADIUS,
        ..Default::default()
    };
    let mut particles = Particles3D::new(BREAK_BURST_PARTICLES)
        .with_lifetime(BREAK_BURST_SECS)
        .with_size(Vec2::splat(BREAK_BURST_SIZE))
        .with_material(material)
        .with_seed(seed)
        .one_shot()
        .local_coords();
    particles.explosiveness_ratio = 1.0;
    // Every spark must share the emitter's lifetime. A shorter randomised
    // lifetime makes the engine recycle that slot while the one-shot emitter is
    // still alive, which reads as the burst jumping back to the cell when the
    // next round arrives.
    particles.lifetime_randomness = 0.0;

    let entity = world
        .spawn((
            particles,
            Transform {
                translation: at,
                ..Default::default()
            },
        ))
        .id();
    if let Some(parent) = parent {
        world.entity_mut(entity).insert(ChildOf(parent));
    }
    world
        .resource_mut::<BreakBursts>()
        .active
        .push((entity, BREAK_BURST_SECS + BREAK_BURST_CLEANUP_PAD));
}

/// Despawn emitters whose one-shot burst has finished.
pub(crate) fn update(world: &mut World, dt: f32) {
    let Some(active) = world
        .get_resource_mut::<BreakBursts>()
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
    if let Some(mut bursts) = world.get_resource_mut::<BreakBursts>() {
        bursts.active = live;
    }
}

/// A stable, cell-specific seed, so neighbouring breaks do not look stamped
/// from exactly the same pattern.
fn seed_at(cell: (i32, i32, i32)) -> u32 {
    (cell.0 as u32).wrapping_mul(0x9E37_79B1).rotate_left(7)
        ^ (cell.1 as u32).wrapping_mul(0x85EB_CA6B)
        ^ (cell.2 as u32).wrapping_mul(0xC2B2_AE35)
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;

    #[test]
    fn a_break_starts_a_short_compact_burst_at_its_cell() {
        let mut world = World::new();
        let container = world.spawn(Transform::default()).id();

        start(&mut world, container, (4, 5, 6));

        let mut emitters = QueryState::<(&Particles3D, &Transform)>::new(&mut world);
        let (particles, transform) = emitters.iter(&world).next().expect("a burst was spawned");
        assert_eq!(transform.translation, cell_center(4, 5, 6));
        assert!(particles.one_shot, "the burst fires once");
        assert!(particles.local_coords, "it stays with the container");
        assert_eq!(particles.explosiveness_ratio, 1.0);
        assert_eq!(
            particles.lifetime_randomness, 0.0,
            "no spark is recycled into a second burst at the origin"
        );
        assert!(particles.material.initial_velocity_max < 1.5);
        assert!(particles.material.damping_min > 0.0);
        assert_eq!(particles.material.spread_deg, 180.0);
    }

    #[test]
    fn a_finished_burst_takes_its_emitter_with_it() {
        let mut world = World::new();
        let container = world.spawn(Transform::default()).id();
        start(&mut world, container, (4, 5, 6));

        update(&mut world, BREAK_BURST_SECS + BREAK_BURST_CLEANUP_PAD);

        let mut emitters = QueryState::<&Particles3D>::new(&mut world);
        assert_eq!(emitters.iter(&world).count(), 0);
        assert!(
            world.resource::<BreakBursts>().active.is_empty(),
            "the pool forgets the emitter too"
        );
    }
}
