//! The cubes, their labels, and the geometry used to shoot them.

mod version;

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{
    Color, ComputedRect, LabelBuilder, Mesh3D, Modulate, TextAlign, Transform, Translated, UiNode,
    UiPresenter, Vec2, Vec3,
};

use super::Item;
use crate::game::components::{Aim, CubePose, PanelRoot};
use crate::game::i18n::{self, Key};
use crate::game::menu_cube::{self, CubeVisual, LabelStyle};
use crate::game::tuning::{
    block_size, MENU_HINT_BRIGHT_SECS, MENU_HINT_DIM_SECS, MENU_HINT_FADE_SECS, MENU_TEXT_OUTLINE,
    TEXT_OUTLINE_COLOR, UI_TITLE_BLOCK_COLOR,
};

pub(super) const LASER_REACH: f32 = 6.0;
pub(super) const CUBE_SIDE: f32 = crate::sim::tuning::CELL * crate::game::tuning::BLOCK_FILL;
const CUBE_GAP_X: f32 = 0.48;
pub(super) const CUBE_GAP_Y: f32 = 0.22;
pub(super) const ACTION_BACK_DROP: f32 = 0.12;
const GRID_DEPTH: f32 = -0.45;
const LABEL_LIFT: f32 = 0.006;
const LABEL_PANEL_HEIGHT: f32 = 0.0805;
/// The radius of the sphere through every corner of a menu cube.
pub(super) const CUBE_RADIUS: f32 = CUBE_SIDE * 0.866_025_4;
pub(super) const LABEL_DROP: f32 = CUBE_RADIUS + LABEL_LIFT + LABEL_PANEL_HEIGHT * 0.5;
pub(super) const TITLE_BLOCK: f32 = crate::sim::tuning::CELL * crate::game::tuning::BLOCK_FILL;
pub(super) const TITLE_GAP: f32 = 0.006;
const TITLE_LETTERS: usize = 4;
const LABEL_CANVAS: Vec2 = Vec2::new(640.0, 112.0);
const LABEL_METERS: Vec2 = Vec2::new(0.46, LABEL_PANEL_HEIGHT);
const HINT_CANVAS: Vec2 = Vec2::new(900.0, 100.0);
const HINT_METERS: Vec2 = Vec2::new(0.64, 0.071);
const HINT_FONT: f32 = 44.0;
#[cfg(test)]
pub(super) use version::version_tag;
pub(super) use version::Version;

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
    pub hint: Hint,
    pub version: Option<Version>,
}

/// The one instruction under the title blocks, held in the menu's own frame so
/// it turns with the interface and keeps facing the player.
#[derive(Clone, Copy)]
pub(super) struct Hint {
    pub presenter: Entity,
    #[cfg(test)]
    pub text: Entity,
    pub base: Vec3,
}

/// Spawn the world-space menu. The root carries the interface's place so the
/// existing recentre and fade machinery keeps working.
///
/// The block-built `BBVR` title belongs to the mode-selection level only. The
/// mode action levels keep the trigger instruction but use the space above
/// their smaller cube grid rather than leaving a title-sized gap.
pub(super) fn spawn(world: &mut World, labels: &[(Item, String)], show_title: bool) -> Built {
    // UI layout starts at controls with no parent. The menu root is a scene
    // node, but it is also the common root of every world-panel label below it,
    // so it has to participate in the UI hierarchy or those panels are
    // unreachable during layout.
    let root = world
        .spawn((
            PanelRoot,
            UiNode::full_rect(),
            ComputedRect::default(),
            Transform::default(),
        ))
        .id();
    let number_tile = crate::game::digits::menu_tile();
    let columns = 3usize;
    // A mode's actions read as one group, with back as the way out below
    // them. Reserving its own row also covers the shortest endless menu,
    // where back would otherwise share the only row with start.
    let back_on_its_own_row =
        !show_title && labels.last().is_some_and(|(item, _)| *item == Item::Back);
    let grid_labels = labels.len() - usize::from(back_on_its_own_row);
    let grid_rows = grid_labels.div_ceil(columns).max(1);
    let rows = grid_rows + usize::from(back_on_its_own_row);
    let top = (rows.saturating_sub(1)) as f32 * CUBE_GAP_Y * 0.5;
    // Without the title, lift the smaller action grid into the space the title
    // occupied on the mode-selection screen.
    let action_lift = if show_title { 0.0 } else { 0.10 };

    let title_at = Vec3::new(0.0, top + 0.38, GRID_DEPTH);
    let title_blocks = if show_title {
        spawn_title(world, root, title_at)
    } else {
        Vec::new()
    };
    let version = show_title.then(|| version::spawn(world, root, title_at));
    let hint_y = if show_title {
        title_at.y - 3.5 * (TITLE_BLOCK + TITLE_GAP) - 0.064
    } else {
        top + action_lift + CUBE_SIDE * 0.5 + 0.11
    };
    let hint = spawn_hint(world, root, Vec3::new(0.0, hint_y, GRID_DEPTH + 0.002));

    let mut items = Vec::with_capacity(labels.len());
    for (slot, (item, text)) in labels.iter().enumerate() {
        let is_back_row = back_on_its_own_row && slot == labels.len() - 1;
        let row = if is_back_row {
            grid_rows
        } else {
            slot / columns
        };
        let column = if is_back_row { 0 } else { slot % columns };
        let in_last_row = rows - 1 - row;
        let columns_here = if is_back_row {
            1
        } else if row + 1 == grid_rows {
            grid_labels - row * columns
        } else {
            columns
        };
        let x = (column as f32 - (columns_here.saturating_sub(1)) as f32 * 0.5) * CUBE_GAP_X;
        let back_drop = if is_back_row { ACTION_BACK_DROP } else { 0.0 };
        let y = in_last_row as f32 * CUBE_GAP_Y - top - 0.08 + action_lift - back_drop;
        let base = Vec3::new(x, y, GRID_DEPTH);
        let visual = menu_cube::spawn(
            world,
            root,
            base,
            text,
            block_size(),
            LabelStyle {
                color: crate::game::block_ui::action_color(super::navigation::entry_key(*item)),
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
        hint,
        version,
    }
}

fn spawn_hint(world: &mut World, root: Entity, at: Vec3) -> Hint {
    let presenter = world
        .spawn((
            UiPresenter::panel(HINT_CANVAS, HINT_METERS),
            Transform {
                translation: at,
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();
    let text = i18n::tr(world, Key::MenuHint);
    let label = LabelBuilder::new(text)
        .font_size(HINT_FONT)
        .colored(Color::WHITE)
        .outlined(MENU_TEXT_OUTLINE)
        .outline_color(TEXT_OUTLINE_COLOR)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(presenter));
    world.entity_mut(label).insert(Translated(Key::MenuHint));
    Hint {
        presenter,
        #[cfg(test)]
        text: label,
        base: at,
    }
}

fn spawn_title(world: &mut World, root: Entity, center: Vec3) -> Vec<TitleBlock> {
    const LETTERS: [[&str; 7]; TITLE_LETTERS] = [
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
    let total_width = title_width();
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
                        Mesh3D::cube(TITLE_BLOCK, UI_TITLE_BLOCK_COLOR).single_sided(),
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

pub(super) fn title_width() -> f32 {
    let step = TITLE_BLOCK + TITLE_GAP;
    let letter_width = 5.0 * step;
    let gap = step * 0.75;
    letter_width * TITLE_LETTERS as f32 + gap * (TITLE_LETTERS - 1) as f32
}

/// Float and gently turn every cube, keep three `1`s on the sides visible to the
/// player, and stand the entry name below the cube. The text and numbers keep
/// their own rotations, so neither reads backward while the cube spins.
pub(super) fn animate(world: &mut World, root: Entity, items: &[MenuCube], hint: Hint) {
    let Some(root_pose) = world.get::<Transform>(root).copied() else {
        return;
    };
    let eye = eye_in_world(world).unwrap_or(root_pose.translation + root_pose.rotation * Vec3::Z);

    for cube in items {
        menu_cube::animate(world, cube.visual, root_pose, eye);
    }
    face_hint(world, hint, root_pose, eye);
}

fn face_hint(world: &mut World, hint: Hint, root: Transform, eye: Vec3) {
    let eye = camera_in_world(world).unwrap_or(eye);
    let eye_local = root.rotation.inverse() * (eye - root.translation);
    let out = (eye_local - hint.base).normalize_or(Vec3::Z);
    if let Some(mut transform) = world.get_mut::<Transform>(hint.presenter) {
        transform.translation = hint.base;
        transform.rotation = crate::game::hp_text::face_rotation(Vec3::Y, out);
    }
    let time = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.elapsed_secs)
        .unwrap_or(0.0);
    let alpha = hint_alpha(time);
    world
        .entity_mut(hint.presenter)
        .insert(Modulate::alpha(alpha));
}

/// The hint's opacity through one relaxed pulse.
///
/// It starts dark, eases up, rests fully bright, eases down and starts over.
/// Unlike a sine wave, the bright phase has real dwell time rather than only
/// touching 100% for an instant.
pub(super) fn hint_alpha(elapsed: f32) -> f32 {
    let period = MENU_HINT_DIM_SECS + MENU_HINT_BRIGHT_SECS + 2.0 * MENU_HINT_FADE_SECS;
    let phase = elapsed.rem_euclid(period);
    let fade_in_end = MENU_HINT_DIM_SECS + MENU_HINT_FADE_SECS;
    let bright_end = fade_in_end + MENU_HINT_BRIGHT_SECS;
    let fade_out_end = bright_end + MENU_HINT_FADE_SECS;

    if phase < MENU_HINT_DIM_SECS {
        0.0
    } else if phase < fade_in_end {
        smoothstep((phase - MENU_HINT_DIM_SECS) / MENU_HINT_FADE_SECS)
    } else if phase < bright_end {
        1.0
    } else if phase < fade_out_end {
        smoothstep((fade_out_end - phase) / MENU_HINT_FADE_SECS)
    } else {
        0.0
    }
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn camera_in_world(world: &World) -> Option<Vec3> {
    let refs = world.get_resource::<crate::game::components::RigRefs>()?;
    let camera = world.get::<Transform>(refs.camera)?.translation;
    let pose = world.get_resource::<CubePose>()?;
    let (translation, rotation) = pose.rig();
    Some(translation + rotation * camera)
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
    let ball = crate::game::balls::current_type(world);
    let radius = ball.diameter() * 0.5;
    let mut nearest: Option<(Target, f32)> = None;
    for cube in items {
        let local = *world.get::<Transform>(cube.visual.entity)?;
        let placed = world_of(root_pose, local);
        let local_from = placed.rotation.inverse() * (from - placed.translation);
        let local_to = placed.rotation.inverse() * (to - placed.translation);
        if let Some(t) = ray_box(local_from, local_to - local_from, CUBE_SIDE * 0.5, radius) {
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
        if let Some(t) = ray_box(local_from, local_to - local_from, TITLE_BLOCK * 0.5, radius) {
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
