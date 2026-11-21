//! The small, continuous sparkle a `+1` ball pickup gives off.
//!
//! It deliberately shares the white-to-clear language of a block break, but
//! uses a much shorter reach and a lower emission rate. The emitter is a child
//! of the pickup, so the container carries it, the pickup's `+1` sits over it, and
//! collecting the device removes the effect with the device.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{EmissionShape3D, ParticleProcessMaterial3D, Particles3D, Transform, Vec2, Vec3};

use crate::game::tuning::*;

/// Attach the pickup's continuous sparkle to `pickup`.
pub(super) fn spawn(world: &mut World, pickup: Entity) {
    let material = ParticleProcessMaterial3D {
        direction: Vec3::Y,
        spread_deg: 180.0,
        initial_velocity_min: PICKUP_GLOW_VELOCITY_MIN,
        initial_velocity_max: PICKUP_GLOW_VELOCITY_MAX,
        angular_velocity_min: 1.0,
        angular_velocity_max: 4.0,
        gravity: Vec3::new(0.0, PICKUP_GLOW_GRAVITY, 0.0),
        radial_accel_min: PICKUP_GLOW_RADIAL_ACCEL,
        radial_accel_max: PICKUP_GLOW_RADIAL_ACCEL * 1.5,
        damping_min: PICKUP_GLOW_DAMPING,
        damping_max: PICKUP_GLOW_DAMPING,
        scale_min: 0.8,
        scale_max: 1.2,
        scale_end_factor: 0.05,
        color: PICKUP_GLOW_COLOR,
        color_end: Some(PICKUP_GLOW_END_COLOR),
        emission_shape: EmissionShape3D::SphereSurface,
        emission_sphere_radius: PICKUP_GLOW_RADIUS,
        ..Default::default()
    };
    let mut particles = Particles3D::new(PICKUP_GLOW_PARTICLES)
        .with_lifetime(PICKUP_GLOW_SECS)
        .with_size(Vec2::splat(PICKUP_GLOW_SIZE))
        .with_material(material)
        .local_coords();
    particles.randomness_ratio = 0.35;
    particles.lifetime_randomness = 0.25;

    world.spawn((particles, Transform::default(), ChildOf(pickup)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;

    #[test]
    fn a_pickup_emits_a_small_continuous_sparkle() {
        let mut world = World::new();
        let pickup = world.spawn(Transform::default()).id();

        spawn(&mut world, pickup);

        let mut emitters = QueryState::<(&Particles3D, &ChildOf)>::new(&mut world);
        let (particles, parent) = emitters.iter(&world).next().expect("the pickup sparkles");
        assert_eq!(parent.0, pickup, "the effect belongs to the pickup");
        assert!(particles.emitting);
        assert!(!particles.one_shot, "the pickup keeps emitting");
        assert!(
            particles.local_coords,
            "the container carries the sparkle with it"
        );
        assert_eq!(
            particles.explosiveness_ratio, 0.0,
            "the slots are spread continuously over the emission cycle"
        );
        assert_eq!(particles.amount, PICKUP_GLOW_PARTICLES);
        assert!(
            particles.material.initial_velocity_max < BREAK_BURST_VELOCITY_MAX,
            "the pickup's reach is smaller than a block-break burst"
        );
        assert!(particles.size.x < BREAK_BURST_SIZE);
        assert_eq!(
            particles.material.emission_shape,
            EmissionShape3D::SphereSurface
        );
        assert!(
            particles.material.emission_sphere_radius > pickup_radius(),
            "the emission shell sits outside the opaque pickup"
        );
        assert_eq!(
            particles.material.gravity,
            Vec3::ZERO,
            "the sparkle is symmetric instead of sinking downward"
        );
        assert_eq!(particles.material.color, BREAK_BURST_COLOR);
        assert_eq!(particles.material.color_end, Some(BREAK_BURST_END_COLOR));
    }
}
