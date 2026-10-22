//! The recessed cells and world models on the gallery wall.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{Color, Mesh3D, Sphere3D, Transform, Vec3};

use crate::game::tuning::{
    pickup_radius, scrambler_radius, GOLDEN_DEVICE_COLOR, LASER_COLOR, PICKUP_COLOR,
    SCRAMBLER_COLOR,
};
use crate::sim::{DeviceKind, GalleryItem};

const SLOT_SIDE: f32 = 0.225;
const MODEL_LIFT: f32 = 0.045;

pub(super) fn spawn_slot(world: &mut World, slot: Entity) {
    world.spawn((
        Mesh3D::cuboid(
            Vec3::new(SLOT_SIDE, SLOT_SIDE, 0.014),
            Color::rgb(0.055, 0.075, 0.11),
        )
        .single_sided(),
        Transform::default(),
        ChildOf(slot),
    ));
    let edge = 0.008;
    for (at, size) in [
        (
            Vec3::new(0.0, SLOT_SIDE * 0.5, 0.012),
            Vec3::new(SLOT_SIDE, edge, edge),
        ),
        (
            Vec3::new(0.0, -SLOT_SIDE * 0.5, 0.012),
            Vec3::new(SLOT_SIDE, edge, edge),
        ),
        (
            Vec3::new(SLOT_SIDE * 0.5, 0.0, 0.012),
            Vec3::new(edge, SLOT_SIDE, edge),
        ),
        (
            Vec3::new(-SLOT_SIDE * 0.5, 0.0, 0.012),
            Vec3::new(edge, SLOT_SIDE, edge),
        ),
    ] {
        world.spawn((
            Mesh3D::cuboid(size, Color::rgb(0.22, 0.38, 0.52)).single_sided(),
            Transform {
                translation: at,
                ..Default::default()
            },
            ChildOf(slot),
        ));
    }
}

pub(super) fn spawn_item_model(world: &mut World, slot: Entity, item: GalleryItem) -> Entity {
    let model = world
        .spawn((
            Transform {
                translation: Vec3::new(0.0, MODEL_LIFT, 0.045),
                ..Default::default()
            },
            ChildOf(slot),
        ))
        .id();
    match item {
        GalleryItem::Ball(ball) => {
            let ball = super::super::balls::spawn_display(world, ball, Vec3::ZERO);
            world.entity_mut(ball).insert(ChildOf(model));
        }
        GalleryItem::Gun(gun) => {
            let display = world
                .spawn((
                    Transform {
                        scale: Vec3::splat(0.72),
                        rotation: draclyn::Quat::from_rotation_y(0.55),
                        ..Default::default()
                    },
                    ChildOf(model),
                ))
                .id();
            super::super::spawn::spawn_gun_model(world, display, gun, false);
        }
        GalleryItem::Device(kind) => spawn_device_model(world, model, kind),
    }
    model
}

fn spawn_device_model(world: &mut World, parent: Entity, kind: DeviceKind) {
    let (radius, color) = match kind {
        DeviceKind::Pickup => (pickup_radius(), PICKUP_COLOR),
        DeviceKind::Laser => (0.035, LASER_COLOR),
        DeviceKind::Scrambler => (scrambler_radius(), SCRAMBLER_COLOR),
        DeviceKind::Golden => (scrambler_radius(), GOLDEN_DEVICE_COLOR),
    };
    let sphere = world
        .spawn((
            Mesh3D::sphere_with(
                Sphere3D {
                    radius,
                    height: radius * 2.0,
                    radial_segments: 12,
                    rings: 8,
                    ..Default::default()
                },
                color,
            )
            .single_sided(),
            Transform::default(),
            ChildOf(parent),
        ))
        .id();
    if kind == DeviceKind::Laser {
        for rotation in [
            draclyn::Quat::IDENTITY,
            draclyn::Quat::from_rotation_z(core::f32::consts::FRAC_PI_2),
        ] {
            world.spawn((
                Mesh3D::cuboid(Vec3::new(0.005, 0.14, 0.005), LASER_COLOR).single_sided(),
                Transform {
                    rotation,
                    ..Default::default()
                },
                ChildOf(sphere),
            ));
        }
    }
}
