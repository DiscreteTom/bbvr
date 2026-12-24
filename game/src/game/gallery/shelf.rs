//! The recessed cells and world models on the gallery wall.

use draclyn::ecs::prelude::{ChildOf, Component, Entity, World};
use draclyn::{Color, Mesh3D, Transform, Vec3};

use crate::sim::GalleryItem;

use super::MODEL_LIFT;
pub(super) use project_components::panels::{SLOT_DEPTH, SLOT_SIDE};

/// Marks the placeholder shown instead of a locked item's model.
#[derive(Component)]
pub(super) struct LockedDisplay;

pub(super) fn spawn_item_model(
    world: &mut World,
    slot: Entity,
    item: GalleryItem,
    locked: bool,
) -> Entity {
    let model = world
        .spawn((
            Transform {
                translation: Vec3::new(0.0, MODEL_LIFT, 0.045),
                ..Default::default()
            },
            ChildOf(slot),
        ))
        .id();
    if locked {
        world.entity_mut(model).insert(LockedDisplay);
        spawn_lock(world, model);
        return model;
    }
    match item {
        GalleryItem::Ball(ball) => {
            let ball = super::super::balls::spawn_display(world, ball, Vec3::ZERO);
            world.entity_mut(ball).insert(ChildOf(model));
        }
    }
    model
}

fn spawn_lock(world: &mut World, parent: Entity) {
    let metal = Color::rgb(0.62, 0.48, 0.18);
    for (translation, size) in [
        (Vec3::new(0.0, -0.012, 0.0), Vec3::new(0.064, 0.048, 0.030)),
        (
            Vec3::new(-0.020, 0.033, 0.0),
            Vec3::new(0.008, 0.042, 0.014),
        ),
        (Vec3::new(0.020, 0.033, 0.0), Vec3::new(0.008, 0.042, 0.014)),
        (Vec3::new(0.0, 0.052, 0.0), Vec3::new(0.048, 0.008, 0.014)),
    ] {
        world.spawn((
            Mesh3D::cuboid(size, metal).single_sided(),
            Transform {
                translation,
                ..Default::default()
            },
            ChildOf(parent),
        ));
    }
    world.spawn((
        Mesh3D::cuboid(Vec3::new(0.008, 0.018, 0.004), Color::BLACK).single_sided(),
        Transform {
            translation: Vec3::new(0.0, -0.012, 0.017),
            ..Default::default()
        },
        ChildOf(parent),
    ));
}
