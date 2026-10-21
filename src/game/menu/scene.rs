//! The cubes, their labels, and the geometry used to shoot them.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{Color, LabelBuilder, Mesh3D, TextAlign, Transform, UiNode, UiPresenter, Vec2, Vec3};

use crate::game::components::{Aim, CubePose, PanelRoot};
use crate::game::digits::NumberPage;
use crate::game::hp_text::face_rotation;
use crate::game::tuning::{
    block_color, block_size, HP_NUMBER_COLOR, HP_NUMBER_HEIGHT, HP_NUMBER_LIFT,
};
use crate::sim::Rng;

use super::Item;

pub(super) const LASER_REACH: f32 = 6.0;
pub(super) const CUBE_SIDE: f32 = crate::sim::tuning::CELL * crate::game::tuning::BLOCK_FILL;
const CUBE_GAP_X: f32 = 0.58;
const CUBE_GAP_Y: f32 = 0.34;
const GRID_DEPTH: f32 = -0.45;
const LABEL_HEIGHT: f32 = 0.045;
const LABEL_LIFT: f32 = 0.006;
const LABEL_PANEL_HEIGHT: f32 = 0.0805;
/// The radius of the sphere through every corner of a menu cube.
pub(super) const CUBE_RADIUS: f32 = CUBE_SIDE * 0.866_025_4;
pub(super) const LABEL_DROP: f32 = CUBE_RADIUS + LABEL_LIFT + LABEL_PANEL_HEIGHT * 0.5;
const TITLE_HEIGHT: f32 = 0.085;
const LABEL_CANVAS: Vec2 = Vec2::new(640.0, 112.0);
const LABEL_METERS: Vec2 = Vec2::new(0.46, LABEL_PANEL_HEIGHT);

/// One selectable cube.
#[derive(Clone)]
pub(super) struct MenuCube {
    pub entity: Entity,
    pub label: Entity,
    /// One `1` for each local axis, placed on the side facing the player.
    pub hp: [Entity; 3],
    pub item: Item,
    pub base: Vec3,
    pub phase: f32,
    pub spin: Vec3,
}

pub(super) struct Built {
    pub root: Entity,
    pub title: Entity,
    pub title_at: Vec3,
    pub items: Vec<MenuCube>,
}

/// Spawn the world-space menu. The root carries the interface's place so the
/// existing recentre and fade machinery keeps working.
pub(super) fn spawn(world: &mut World, labels: &[(Item, String)]) -> Built {
    let root = world.spawn((PanelRoot, Transform::default())).id();
    let mut rng = Rng::new(crate::game::input::fresh_seed());
    let number_page = NumberPage::up_to(1);
    let number_tile = number_page.tile(1);
    let number_size = Vec2::new(HP_NUMBER_HEIGHT * number_page.aspect(), HP_NUMBER_HEIGHT);
    let columns = 3usize;
    let rows = labels.len().div_ceil(columns).max(1);
    let top = (rows.saturating_sub(1)) as f32 * CUBE_GAP_Y * 0.5;

    let title_at = Vec3::new(0.0, top + 0.32, GRID_DEPTH);
    let title = spawn_label(world, "BBVR", TITLE_HEIGHT);
    if let Some(mut transform) = world.get_mut::<Transform>(title) {
        transform.translation = title_at;
    }

    let mut items = Vec::with_capacity(labels.len());
    for (slot, (item, text)) in labels.iter().enumerate() {
        let row = slot / columns;
        let column = slot % columns;
        let in_last_row = rows - 1 - row;
        let columns_here = if row + 1 == rows {
            labels.len() - row * columns
        } else {
            columns
        };
        let x = (column as f32 - (columns_here.saturating_sub(1)) as f32 * 0.5) * CUBE_GAP_X;
        let y = in_last_row as f32 * CUBE_GAP_Y - top;
        let base = Vec3::new(x, y, GRID_DEPTH);
        let entity = world
            .spawn((
                Mesh3D::cube(block_size(), block_color(1)).single_sided(),
                Transform {
                    translation: base,
                    ..Default::default()
                },
                ChildOf(root),
            ))
            .id();
        let label = spawn_label(world, text, LABEL_HEIGHT);
        let hp = std::array::from_fn(|_| spawn_hp(world, number_tile.clone(), number_size));
        let spin = Vec3::new(
            signed_speed(&mut rng, 0.04, 0.12),
            signed_speed(&mut rng, 0.08, 0.22),
            signed_speed(&mut rng, 0.03, 0.10),
        );
        items.push(MenuCube {
            entity,
            label,
            hp,
            item: *item,
            base,
            phase: slot as f32 * 0.73,
            spin,
        });
    }

    Built {
        root,
        title,
        title_at,
        items,
    }
}

fn spawn_label(world: &mut World, text: &str, height: f32) -> Entity {
    let scale = height / LABEL_HEIGHT;
    let meters = LABEL_METERS * scale;
    let presenter = world
        .spawn((
            UiPresenter::panel(LABEL_CANVAS, meters),
            PanelRoot,
            Transform::default(),
        ))
        .id();
    LabelBuilder::new(text)
        .font_size(52.0 * scale)
        .colored(Color::WHITE)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(presenter));
    presenter
}

fn spawn_hp(world: &mut World, tile: draclyn::SpriteTexture, size: Vec2) -> Entity {
    let mut mesh = Mesh3D::quad(size, HP_NUMBER_COLOR)
        .textured(tile)
        .blended()
        .single_sided()
        .unlit();
    mesh.unlit = true;
    world.spawn((mesh, PanelRoot, Transform::default())).id()
}

/// Float and gently turn every cube, keep three `1`s on the sides visible to the
/// player, and stand the entry name below the cube. The text and numbers keep
/// their own rotations, so neither reads backward while the cube spins.
pub(super) fn animate(world: &mut World, root: Entity, items: &[MenuCube]) {
    let Some(root_pose) = world.get::<Transform>(root).copied() else {
        return;
    };
    let time = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.elapsed_secs)
        .unwrap_or(0.0);
    let eye = eye_in_world(world).unwrap_or(root_pose.translation + root_pose.rotation * Vec3::Z);
    let up = root_pose.rotation * Vec3::Y;

    for cube in items {
        let bob = (time * 1.25 + cube.phase).sin() * 0.018;
        let rock = draclyn::Quat::from_rotation_y(cube.spin.y * time + cube.phase)
            * draclyn::Quat::from_rotation_x(cube.spin.x * time)
            * draclyn::Quat::from_rotation_z(cube.spin.z * time + cube.phase * 0.5);
        let local = Transform {
            translation: cube.base + Vec3::Y * bob,
            rotation: rock,
            ..Default::default()
        };
        if let Some(mut transform) = world.get_mut::<Transform>(cube.entity) {
            *transform = local;
        }
        let cube_world = world_of(root_pose, local);
        let to_eye = eye - cube_world.translation;
        for (number, axis) in cube.hp.into_iter().zip([Vec3::X, Vec3::Y, Vec3::Z]) {
            let facing = cube_world.rotation * axis;
            let normal = if to_eye.dot(facing) < 0.0 {
                -facing
            } else {
                facing
            };
            face_number(world, cube_world.translation, number, normal, up);
        }
        below_label(world, cube_world.translation, cube.label, eye, up);
    }

    let menu = world.resource::<super::MainMenu>();
    if let Some(entity) = menu.title {
        let at = root_pose.translation + root_pose.rotation * menu.title_at;
        face_at(world, at, entity, eye, up);
    }
}

fn signed_speed(rng: &mut Rng, low: f32, high: f32) -> f32 {
    let speed = low + rng.unit() * (high - low);
    if rng.bool_with(0.5) {
        speed
    } else {
        -speed
    }
}

fn face_number(world: &mut World, center: Vec3, number: Entity, normal: Vec3, up: Vec3) {
    let world_at = center + normal * (CUBE_SIDE * 0.5 + HP_NUMBER_LIFT);
    let world_rotation = face_rotation(up, normal);
    if let Some(mut transform) = world.get_mut::<Transform>(number) {
        transform.translation = world_at;
        transform.rotation = world_rotation;
    }
}

fn below_label(world: &mut World, center: Vec3, label: Entity, eye: Vec3, up: Vec3) {
    let world_at = center - up * LABEL_DROP;
    let out = (eye - world_at).normalize_or(Vec3::Z);
    let world_rotation = face_rotation(up, out);
    if let Some(mut transform) = world.get_mut::<Transform>(label) {
        transform.translation = world_at;
        transform.rotation = world_rotation;
    }
}

fn face_at(world: &mut World, at: Vec3, label: Entity, eye: Vec3, up: Vec3) {
    let out = (eye - at).normalize_or(Vec3::Z);
    let world_rotation = face_rotation(up, out);
    if let Some(mut transform) = world.get_mut::<Transform>(label) {
        transform.translation = at;
        transform.rotation = world_rotation;
    }
}

fn eye_in_world(world: &World) -> Option<Vec3> {
    let head = world.get_resource::<Aim>()?.head;
    let (translation, rotation) = world
        .get_resource::<CubePose>()
        .copied()
        .map(|pose| pose.rig())
        .unwrap_or((Vec3::ZERO, draclyn::Quat::IDENTITY));
    Some(translation + rotation * head)
}

/// The nearest cube under a ray, and where the ray enters it.
pub(super) fn hit_ray(
    world: &World,
    root: Entity,
    items: &[MenuCube],
    origin: Vec3,
    direction: Vec3,
    reach: f32,
) -> Option<(Item, Vec3, Transform)> {
    let root_pose = *world.get::<Transform>(root)?;
    let mut nearest: Option<(Item, f32, Transform)> = None;
    for cube in items {
        let local = *world.get::<Transform>(cube.entity)?;
        let placed = world_of(root_pose, local);
        let from = placed.rotation.inverse() * (origin - placed.translation);
        let ray = placed.rotation.inverse() * direction;
        if let Some(t) = ray_box(from, ray * reach, CUBE_SIDE * 0.5, 0.0) {
            let distance = t * reach;
            if nearest.map(|(_, at, _)| distance < at).unwrap_or(true) {
                nearest = Some((cube.item, distance, placed));
            }
        }
    }
    nearest.map(|(item, distance, placed)| (item, origin + direction * distance, placed))
}

/// The nearest cube a moving shot crosses this frame.
pub(super) fn hit_segment(
    world: &World,
    root: Entity,
    items: &[MenuCube],
    from: Vec3,
    to: Vec3,
) -> Option<(Item, Vec3)> {
    let root_pose = *world.get::<Transform>(root)?;
    let delta = to - from;
    let length = delta.length();
    if length <= f32::EPSILON {
        return None;
    }
    let mut nearest: Option<(Item, f32)> = None;
    for cube in items {
        let local = *world.get::<Transform>(cube.entity)?;
        let placed = world_of(root_pose, local);
        let local_from = placed.rotation.inverse() * (from - placed.translation);
        let local_to = placed.rotation.inverse() * (to - placed.translation);
        if let Some(t) = ray_box(
            local_from,
            local_to - local_from,
            CUBE_SIDE * 0.5,
            crate::game::tuning::MENU_BALL_RADIUS,
        ) {
            if nearest.map(|(_, at)| t < at).unwrap_or(true) {
                nearest = Some((cube.item, t));
            }
        }
    }
    nearest.map(|(item, t)| (item, from + delta * t))
}

/// Where a cube's centre is in the world, for aiming and tests.
#[cfg(test)]
pub(super) fn cube_center(world: &World, root: Entity, cube: &MenuCube) -> Option<Vec3> {
    let root_pose = *world.get::<Transform>(root)?;
    let local = *world.get::<Transform>(cube.entity)?;
    Some(world_of(root_pose, local).translation)
}

fn world_of(root: Transform, local: Transform) -> Transform {
    Transform {
        translation: root.translation + root.rotation * local.translation,
        rotation: root.rotation * local.rotation,
        scale: root.scale * local.scale,
    }
}

/// Slab test against an axis-aligned box in the cube's own frame.
fn ray_box(origin: Vec3, delta: Vec3, half: f32, padding: f32) -> Option<f32> {
    let half = half + padding;
    let mut near = f32::NEG_INFINITY;
    let mut far = f32::INFINITY;
    for axis in 0..3 {
        let at = origin[axis];
        let along = delta[axis];
        if along.abs() < 1e-6 {
            if at < -half || at > half {
                return None;
            }
            continue;
        }
        let first = (-half - at) / along;
        let second = (half - at) / along;
        near = near.max(first.min(second));
        far = far.min(first.max(second));
        if near > far {
            return None;
        }
    }
    (far >= 0.0 && near <= 1.0).then_some(near.max(0.0))
}
