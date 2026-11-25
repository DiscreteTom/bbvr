//! The small, continuous sparkle that marks a readable device.
//!
//! It deliberately shares the visual language of a block break, but uses a much
//! shorter reach and a lower emission rate. Each emitter is a child of its
//! device, so the container carries it, the device's marker sits over it, and
//! collecting or removing the device removes the effect with it.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{
    Color, EmissionShape3D, ParticleProcessMaterial3D, Particles3D, Transform, Vec2, Vec3,
};

use crate::game::tuning::*;

/// Attach a continuous sparkle in `color` to `device`.
pub(super) fn spawn(world: &mut World, device: Entity, color: Color) {
    let material = ParticleProcessMaterial3D {
        direction: Vec3::Y,
        spread_deg: 180.0,
        initial_velocity_min: DEVICE_GLOW_VELOCITY_MIN,
        initial_velocity_max: DEVICE_GLOW_VELOCITY_MAX,
        angular_velocity_min: 1.0,
        angular_velocity_max: 4.0,
        gravity: Vec3::new(0.0, DEVICE_GLOW_GRAVITY, 0.0),
        radial_accel_min: DEVICE_GLOW_RADIAL_ACCEL,
        radial_accel_max: DEVICE_GLOW_RADIAL_ACCEL * 1.5,
        damping_min: DEVICE_GLOW_DAMPING,
        damping_max: DEVICE_GLOW_DAMPING,
        scale_min: 0.8,
        scale_max: 1.2,
        scale_end_factor: 0.05,
        color,
        color_end: Some(Color::rgba(color.r, color.g, color.b, 0.0)),
        emission_shape: EmissionShape3D::SphereSurface,
        emission_sphere_radius: DEVICE_GLOW_RADIUS,
        ..Default::default()
    };
    let mut particles = Particles3D::new(DEVICE_GLOW_PARTICLES)
        .with_lifetime(DEVICE_GLOW_SECS)
        .with_size(Vec2::splat(DEVICE_GLOW_SIZE))
        .with_material(material)
        .local_coords();
    particles.randomness_ratio = 0.35;
    particles.lifetime_randomness = 0.25;

    world.spawn((particles, Transform::default(), ChildOf(device)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;

    #[test]
    fn a_device_emits_a_colored_continuous_sparkle() {
        let mut world = World::new();
        let device = world.spawn(Transform::default()).id();

        spawn(&mut world, device, LASER_COLOR);

        let mut emitters = QueryState::<(&Particles3D, &ChildOf)>::new(&mut world);
        let (particles, parent) = emitters.iter(&world).next().expect("the device sparkles");
        assert_eq!(parent.0, device, "the effect belongs to the device");
        assert!(particles.emitting);
        assert!(!particles.one_shot, "the device keeps emitting");
        assert!(
            particles.local_coords,
            "the container carries the sparkle with it"
        );
        assert_eq!(
            particles.explosiveness_ratio, 0.0,
            "the slots are spread continuously over the emission cycle"
        );
        assert_eq!(particles.amount, DEVICE_GLOW_PARTICLES);
        assert!(
            particles.material.initial_velocity_max < BREAK_BURST_VELOCITY_MAX,
            "the device's reach is smaller than a block-break burst"
        );
        assert!(particles.size.x < BREAK_BURST_SIZE);
        assert_eq!(
            particles.material.emission_shape,
            EmissionShape3D::SphereSurface
        );
        assert!(
            particles.material.emission_sphere_radius > pickup_radius(),
            "the emission shell sits outside the opaque device"
        );
        assert_eq!(
            particles.material.gravity,
            Vec3::ZERO,
            "the sparkle is symmetric instead of sinking downward"
        );
        assert_eq!(particles.material.color, LASER_COLOR);
        assert_eq!(
            particles.material.color_end,
            Some(Color::rgba(
                LASER_COLOR.r,
                LASER_COLOR.g,
                LASER_COLOR.b,
                0.0
            ))
        );
    }
}
