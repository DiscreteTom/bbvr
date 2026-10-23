//! The cubes, their labels, and the geometry used to shoot them.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{Mesh3D, Transform, Vec2, Vec3};

use super::Item;
use crate::game::components::{Aim, CubePose, PanelRoot};
use crate::game::menu_cube::{self, CubeVisual, LabelStyle};
use crate::game::tuning::{block_color, block_size};

pub(super) const LASER_REACH: f32 = 6.0;
pub(super) const CUBE_SIDE: f32 = crate::sim::tuning::CELL * crate::game::tuning::BLOCK_FILL;
const CUBE_GAP_X: f32 = 0.48;
const CUBE_GAP_Y: f32 = 0.22;
const GRID_DEPTH: f32 = -0.45;
const LABEL_LIFT: f32 = 0.006;
const LABEL_PANEL_HEIGHT: f32 = 0.0805;
/// The radius of the sphere through every corner of a menu cube.
pub(super) const CUBE_RADIUS: f32 = CUBE_SIDE * 0.866_025_4;
pub(super) const LABEL_DROP: f32 = CUBE_RADIUS + LABEL_LIFT + LABEL_PANEL_HEIGHT * 0.5;
pub(super) const TITLE_BLOCK: f32 = crate::sim::tuning::CELL * crate::game::tuning::BLOCK_FILL;
const TITLE_GAP: f32 = 0.006;
const LABEL_CANVAS: Vec2 = Vec2::new(640.0, 112.0);
const LABEL_METERS: Vec2 = Vec2::new(0.46, LABEL_PANEL_HEIGHT);

/// One selectable cube.
#[derive(Clone)]
pub(super) struct MenuCube {
    pub visual: CubeVisual,
    pub item: Item,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct TitleBlock {
    pub entity: Entity,
    pub base: Vec3,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Item(Item),
    Title(Entity),
}

pub(super) struct Built {
    pub root: Entity,
    pub title_blocks: Vec<TitleBlock>,
    pub items: Vec<MenuCube>,
}

/// Spawn the world-space menu. The root carries the interface's place so the
/// existing recentre and fade machinery keeps working.
pub(super) fn spawn(world: &mut World, labels: &[(Item, String)]) -> Built {
    let root = world.spawn((PanelRoot, Transform::default())).id();
    let number_tile = crate::game::digits::NumberPage::up_to(1).tile(1);
    let columns = 3usize;
    let rows = labels.len().div_ceil(columns).max(1);
    let top = (rows.saturating_sub(1)) as f32 * CUBE_GAP_Y * 0.5;

    let title_at = Vec3::new(0.0, top + 0.38, GRID_DEPTH);
    let title_blocks = spawn_title(world, root, title_at);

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
        let y = in_last_row as f32 * CUBE_GAP_Y - top - 0.08;
        let base = Vec3::new(x, y, GRID_DEPTH);
        let visual = menu_cube::spawn(
            world,
            root,
            base,
            text,
            block_size(),
            LabelStyle {
                canvas: LABEL_CANVAS,
                meters: LABEL_METERS,
                font_size: 52.0,
                drop: LABEL_DROP,
                depth: 0.0,
            },
            number_tile.clone(),
        );
        items.push(MenuCube {
            visual,
            item: *item,
        });
    }

    Built {
        root,
        title_blocks,
        items,
    }
}

fn spawn_title(world: &mut World, root: Entity, center: Vec3) -> Vec<TitleBlock> {
    const LETTERS: [[&str; 7]; 4] = [
        [
            "11110", "10001", "10001", "11110", "10001", "10001", "11110",
        ],
        [
            "11110", "10001", "10001", "11110", "10001", "10001", "11110",
        ],
        [
            "10001", "10001", "10001", "10001", "01010", "01010", "00100",
        ],
        [
            "11110", "10001", "10001", "11110", "10100", "10010", "10001",
        ],
    ];
    let step = TITLE_BLOCK + TITLE_GAP;
    let letter_width = 5.0 * step;
    let gap = step * 0.75;
    let total_width = letter_width * LETTERS.len() as f32 + gap * (LETTERS.len() - 1) as f32;
    let mut blocks = Vec::new();
    for (letter_index, letter) in LETTERS.iter().enumerate() {
        let left = -total_width * 0.5 + letter_index as f32 * (letter_width + gap);
        for (row, line) in letter.iter().enumerate() {
            for (column, ink) in line.chars().enumerate() {
                if ink != '1' {
                    continue;
                }
                let base = center
                    + Vec3::new(
                        left + (column as f32 + 0.5) * step,
                        (3 - row as i32) as f32 * step,
                        0.0,
                    );
                let entity = world
                    .spawn((
                        Mesh3D::cube(TITLE_BLOCK, block_color(1)).single_sided(),
                        Transform {
                            translation: base,
                            ..Default::default()
                        },
                        ChildOf(root),
                    ))
                    .id();
                blocks.push(TitleBlock { entity, base });
            }
        }
    }
    blocks
}

/// Float and gently turn every cube, keep three `1`s on the sides visible to the
/// player, and stand the entry name below the cube. The text and numbers keep
/// their own rotations, so neither reads backward while the cube spins.
pub(super) fn animate(world: &mut World, root: Entity, items: &[MenuCube]) {
    let Some(root_pose) = world.get::<Transform>(root).copied() else {
        return;
    };
    let eye = eye_in_world(world).unwrap_or(root_pose.translation + root_pose.rotation * Vec3::Z);

    for cube in items {
        menu_cube::animate(world, cube.visual, root_pose, eye);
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
    title_blocks: &[TitleBlock],
    origin: Vec3,
    direction: Vec3,
    reach: f32,
) -> Option<(Target, Vec3, Transform)> {
    let root_pose = *world.get::<Transform>(root)?;
    let mut nearest: Option<(Target, f32, Transform)> = None;
    for cube in items {
        let local = *world.get::<Transform>(cube.visual.entity)?;
        let placed = world_of(root_pose, local);
        let from = placed.rotation.inverse() * (origin - placed.translation);
        let ray = placed.rotation.inverse() * direction;
        if let Some(t) = ray_box(from, ray * reach, CUBE_SIDE * 0.5, 0.0) {
            let distance = t * reach;
            if nearest.map(|(_, at, _)| distance < at).unwrap_or(true) {
                nearest = Some((Target::Item(cube.item), distance, placed));
            }
        }
    }
    for block in title_blocks {
        let local = Transform {
            translation: block.base,
            ..Default::default()
        };
        let placed = world_of(root_pose, local);
        let from = placed.rotation.inverse() * (origin - placed.translation);
        let ray = placed.rotation.inverse() * direction;
        if let Some(t) = ray_box(from, ray * reach, TITLE_BLOCK * 0.5, 0.0) {
            let distance = t * reach;
            if nearest.map(|(_, at, _)| distance < at).unwrap_or(true) {
                nearest = Some((Target::Title(block.entity), distance, placed));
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
    title_blocks: &[TitleBlock],
    from: Vec3,
    to: Vec3,
) -> Option<(Target, Vec3)> {
    let root_pose = *world.get::<Transform>(root)?;
    let delta = to - from;
    let length = delta.length();
    if length <= f32::EPSILON {
        return None;
    }
    let mut nearest: Option<(Target, f32)> = None;
    for cube in items {
        let local = *world.get::<Transform>(cube.visual.entity)?;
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
                nearest = Some((Target::Item(cube.item), t));
            }
        }
    }
    for block in title_blocks {
        let local = Transform {
            translation: block.base,
            ..Default::default()
        };
        let placed = world_of(root_pose, local);
        let local_from = placed.rotation.inverse() * (from - placed.translation);
        let local_to = placed.rotation.inverse() * (to - placed.translation);
        if let Some(t) = ray_box(
            local_from,
            local_to - local_from,
            TITLE_BLOCK * 0.5,
            crate::game::tuning::MENU_BALL_RADIUS,
        ) {
            if nearest.map(|(_, at)| t < at).unwrap_or(true) {
                nearest = Some((Target::Title(block.entity), t));
            }
        }
    }
    nearest.map(|(item, t)| (item, from + delta * t))
}

/// Where a cube's centre is in the world, for aiming and tests.
#[cfg(test)]
pub(super) fn cube_center(world: &World, root: Entity, cube: &MenuCube) -> Option<Vec3> {
    let root_pose = *world.get::<Transform>(root)?;
    let local = *world.get::<Transform>(cube.visual.entity)?;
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
