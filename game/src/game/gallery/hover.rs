//! The ray targets that reveal an exhibit's information card.

use draclyn::ecs::prelude::World;
use draclyn::{Transform, Vec3};

use super::shelf;
use super::Gallery;
use crate::sim::GalleryItem;

pub(super) fn update(world: &mut World) {
    let Some((origin, direction)) = super::super::menu::aim_ray(world) else {
        world.resource_mut::<Gallery>().hovered = None;
        return;
    };
    let root = *world
        .get::<Transform>(
            world
                .resource::<Gallery>()
                .root
                .expect("the gallery is open"),
        )
        .expect("the gallery root is placed");
    let displays = world
        .resource::<Gallery>()
        .displays
        .iter()
        .map(|display| {
            (
                display.item,
                display.slot,
                display.model,
                display.hit_radius,
            )
        })
        .collect::<Vec<_>>();
    let mut nearest = None;
    for (item, slot, model, hit_radius) in displays {
        let Some(slot) = world.get::<Transform>(slot).copied() else {
            continue;
        };
        let slot_at = root.translation + root.rotation * slot.translation;
        let slot_rotation = root.rotation * slot.rotation;
        let model_at = world
            .get::<Transform>(model)
            .map(|model| slot_at + slot_rotation * (slot.scale * model.translation))
            .unwrap_or(slot_at);
        let distance = [
            ray_sphere(
                origin,
                direction,
                model_at,
                hit_radius * slot.scale.abs().max_element(),
            ),
            ray_slot_panel(origin, direction, slot_at, slot_rotation, slot.scale.abs()),
        ]
        .into_iter()
        .flatten()
        .reduce(f32::min);
        if let Some(distance) = distance {
            if nearest
                .map(|(_, nearest): (GalleryItem, f32)| distance < nearest)
                .unwrap_or(true)
            {
                nearest = Some((item, distance));
            }
        }
    }
    world.resource_mut::<Gallery>().hovered = nearest.map(|(item, _)| item);
}

pub(super) fn item_radius(item: GalleryItem) -> f32 {
    match item {
        GalleryItem::Ball(ball) => ball.diameter() * 0.5,
        _ => 0.0,
    }
}

fn ray_sphere(origin: Vec3, direction: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let offset = origin - center;
    let half_b = offset.dot(direction);
    let c = offset.length_squared() - radius * radius;
    let discriminant = half_b * half_b - c;
    if discriminant < 0.0 {
        return None;
    }
    let root = discriminant.sqrt();
    let near = -half_b - root;
    let far = -half_b + root;
    (near >= 0.0)
        .then_some(near)
        .or_else(|| (far >= 0.0).then_some(far))
}

fn ray_slot_panel(
    origin: Vec3,
    direction: Vec3,
    slot_at: Vec3,
    slot_rotation: draclyn::Quat,
    scale: Vec3,
) -> Option<f32> {
    let inverse = slot_rotation.inverse();
    let local_origin = inverse * (origin - slot_at);
    let local_direction = inverse * direction;
    if local_direction.z >= 0.0 {
        return None;
    }
    let front = shelf::SLOT_DEPTH * scale.z * 0.5;
    let distance = (front - local_origin.z) / local_direction.z;
    if distance < 0.0 {
        return None;
    }
    let at = local_origin + local_direction * distance;
    let half = shelf::SLOT_SIDE * 0.5;
    (at.x.abs() <= half * scale.x && at.y.abs() <= half * scale.y).then_some(distance)
}
