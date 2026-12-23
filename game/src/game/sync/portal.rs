//! The shot chooses the window immediately. Only opening its appearance takes
//! time; the face it replaces closes at once.

use draclyn::ecs::prelude::{Component, Entity, Resource, World};
use draclyn::{
    ChildOf, Color, EmissionShape3D, ParticleProcessMaterial3D, Particles3D, Quat, Transform, Vec2,
    Vec3,
};
use project_components::container::Cage;

use crate::game::components::{Game, RigRefs};
use crate::game::physics;
use crate::sim::Face;

const PORTAL_SECS: f32 = 0.2;
const PORTAL_BURST_DIRECTIONS: usize = 16;
const PORTAL_BURST_PER_DIRECTION: usize = 2;
const PORTAL_BURST_SECS: f32 = PORTAL_SECS;
const PORTAL_BURST_CLEANUP_PAD: f32 = 0.06;
const PORTAL_BURST_SIZE: f32 = 0.018;
const PORTAL_BURST_SPREAD: f32 = 8.0;
const PORTAL_BURST_ANGULAR_MIN: f32 = 1.5;
const PORTAL_BURST_ANGULAR_MAX: f32 = 5.0;
const PORTAL_BURST_COLOR: Color = Color::rgba(0.62, 0.98, 1.0, 1.0);
const PORTAL_BURST_END_COLOR: Color = Color::rgba(0.20, 0.72, 1.0, 0.0);

/// Fraction of the distance from the centre to a corner, per glass pane.
#[derive(Component)]
struct Opening(f32);

/// One-shot emitters released while a window starts opening.
#[derive(Resource, Default)]
struct PortalBursts {
    active: Vec<(Entity, f32)>,
    next_seed: u32,
}

pub(super) fn sync_faces(world: &mut World, dt: f32) {
    let dt = dt.max(0.0);
    age_bursts(world, dt);
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let window = world.resource::<Game>().0.window;
    physics::set_window(world, &refs.cage, window);
    let style = world
        .get::<Cage>(refs.cube.root)
        .map(|cage| cage.style)
        .unwrap_or_default();
    let step = dt / PORTAL_SECS;
    for (face, parts) in Face::ALL.into_iter().zip(&refs.cube.faces) {
        let mut starts_opening = false;
        let progress = if face == window {
            if let Some(mut opening) = world.get_mut::<Opening>(parts.glass) {
                if opening.0 >= 1.0 {
                    continue;
                }
                let before = opening.0;
                let next = (before + step).min(1.0);
                if before == next {
                    continue;
                }
                opening.0 = next;
                starts_opening = before == 0.0;
                next
            } else {
                // Start in the selected pose, independent of the prefab preview.
                world.entity_mut(parts.glass).insert(Opening(1.0));
                1.0
            }
        } else {
            // A face that ceases to be the window snaps closed immediately.
            if let Some(mut opening) = world.get_mut::<Opening>(parts.glass) {
                if opening.0 == 0.0 {
                    continue;
                }
                opening.0 = 0.0;
            } else {
                world.entity_mut(parts.glass).insert(Opening(0.0));
            }
            0.0
        };
        style.paint_portal(world, parts, progress);
        if starts_opening {
            start_burst(world, parts.glass);
        }
    }
}

fn start_burst(world: &mut World, face: Entity) {
    if world.get_resource::<PortalBursts>().is_none() {
        world.insert_resource(PortalBursts::default());
    }
    let seed = {
        let mut bursts = world.resource_mut::<PortalBursts>();
        let seed = bursts.next_seed.wrapping_mul(0x9E37_79B1) ^ 0x504F_5254;
        bursts.next_seed = bursts.next_seed.wrapping_add(1);
        seed
    };
    // The glass shader reaches a corner after PORTAL_SECS. Every spark follows
    // that same radial speed, but is spread evenly around the whole face.
    let portal_speed =
        project_components::container::SIDE * std::f32::consts::FRAC_1_SQRT_2 / PORTAL_SECS;
    let material = ParticleProcessMaterial3D {
        direction: Vec3::Y,
        spread_deg: PORTAL_BURST_SPREAD,
        initial_velocity_min: portal_speed,
        initial_velocity_max: portal_speed,
        angular_velocity_min: PORTAL_BURST_ANGULAR_MIN,
        angular_velocity_max: PORTAL_BURST_ANGULAR_MAX,
        scale_min: 0.65,
        scale_max: 1.15,
        scale_end_factor: 0.08,
        color: PORTAL_BURST_COLOR,
        color_end: Some(PORTAL_BURST_END_COLOR),
        emission_shape: EmissionShape3D::Point,
        ..Default::default()
    };
    for direction in 0..PORTAL_BURST_DIRECTIONS {
        let angle = direction as f32 * std::f32::consts::TAU / PORTAL_BURST_DIRECTIONS as f32;
        let radial = Vec3::new(angle.cos(), angle.sin(), 0.0);
        let mut particles = Particles3D::new(PORTAL_BURST_PER_DIRECTION)
            .with_lifetime(PORTAL_BURST_SECS)
            .with_size(Vec2::splat(PORTAL_BURST_SIZE))
            .with_material(material.clone())
            .with_seed(seed.wrapping_add((direction as u32).wrapping_mul(0x9E37_79B1)))
            .one_shot()
            .local_coords();
        particles.explosiveness_ratio = 1.0;
        let emitter = world
            .spawn((
                particles,
                Transform {
                    rotation: Quat::from_rotation_arc(Vec3::Y, radial),
                    ..Default::default()
                },
                ChildOf(face),
            ))
            .id();
        world
            .resource_mut::<PortalBursts>()
            .active
            .push((emitter, PORTAL_BURST_SECS + PORTAL_BURST_CLEANUP_PAD));
    }
}

fn age_bursts(world: &mut World, dt: f32) {
    let Some(active) = world
        .get_resource_mut::<PortalBursts>()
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
    if let Some(mut bursts) = world.get_resource_mut::<PortalBursts>() {
        bursts.active = live;
    }
}
