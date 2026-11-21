//! Drawing and placing the two panels above the room.
//!
//! This module owns the physical layout: the first panel's two stat rows, the
//! second panel's run information, and the shared bottom anchor both panels
//! stand on. The state and animation policy stay in the parent module.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{
    LabelBuilder, PanelBuilder, ProgressBarBuilder, TextAlign, Transform, Translated, UiNode,
    UiPresenter, Vec2, Vec3,
};

use crate::game::components::{Aim, CubePose, RigRefs};
use crate::game::hp_text::face_rotation;
use crate::game::i18n::{self, Key};
use crate::game::tuning::*;
use crate::sim::tuning::ROOM_CAPACITY;

use super::RoomScore;

pub(super) struct Panels {
    pub stats_root: Entity,
    pub info_root: Entity,
    pub score_text: Entity,
    pub smashed_text: Entity,
    pub readout: Entity,
    pub controls: Entity,
    pub progress: Entity,
    pub progress_text: Entity,
}

/// Spawn both panels under the room's draw subtree.
pub(super) fn spawn(world: &mut World, room: Entity) -> Panels {
    let rotation = world
        .get_resource::<CubePose>()
        .map(|pose| pose.rotation)
        .unwrap_or_default();
    let base = panel_base_in_room(rotation);
    let (stats_offset, info_offset) = panel_offsets();
    let stats_at = base + Vec3::X * stats_offset + Vec3::Y * (ROOM_STATS_METERS.y * 0.5);
    let info_at = base + Vec3::X * info_offset + Vec3::Y * (ROOM_INFO_METERS.y * 0.5);
    let stats_root = spawn_panel(world, room, ROOM_STATS_CANVAS, ROOM_STATS_METERS, stats_at);
    let info_root = spawn_panel(world, room, ROOM_INFO_CANVAS, ROOM_INFO_METERS, info_at);

    let score_text = stat_label(world, stats_root, ROOM_STATS_SCORE_Y);
    let smashed_text = stat_label(world, stats_root, ROOM_STATS_SMASHED_Y);
    let readout = LabelBuilder::new("")
        .font_size(ROOM_INFO_FONT)
        .colored(ROOM_PANEL_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                Vec2::new(ROOM_INFO_CANVAS.x, ROOM_INFO_LINE_HEIGHT),
                ROOM_INFO_LINE_Y,
            ),
            Some(info_root),
        );
    let controls = LabelBuilder::new(i18n::tr(world, Key::Controls))
        .font_size(ROOM_INFO_HINT_FONT)
        .colored(ROOM_INFO_HINT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                Vec2::new(ROOM_INFO_CANVAS.x, ROOM_INFO_HINT_HEIGHT),
                ROOM_INFO_HINT_Y,
            ),
            Some(info_root),
        );
    world.entity_mut(controls).insert(Translated(Key::Controls));
    let progress_label = LabelBuilder::new(i18n::tr(world, Key::RoomFill))
        .font_size(ROOM_INFO_PROGRESS_FONT)
        .colored(ROOM_INFO_HINT_COLOR)
        .aligned(TextAlign::Left)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_INFO_PROGRESS_LABEL_X, ROOM_INFO_PROGRESS_Y),
                Vec2::new(ROOM_INFO_PROGRESS_LABEL_WIDTH, ROOM_INFO_PROGRESS_HEIGHT),
            ),
            Some(info_root),
        );
    world
        .entity_mut(progress_label)
        .insert(Translated(Key::RoomFill));
    let progress_width = ROOM_INFO_CANVAS.x - ROOM_INFO_PROGRESS_X - ROOM_INFO_PROGRESS_LABEL_X;
    let progress = ProgressBarBuilder::new(0.0, ROOM_CAPACITY as f32)
        .background(ROOM_INFO_PROGRESS_TRACK)
        .fill(ROOM_INFO_PROGRESS_FILL)
        .corner_radius(ROOM_INFO_PROGRESS_CORNER)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_INFO_PROGRESS_X, ROOM_INFO_PROGRESS_Y),
                Vec2::new(progress_width, ROOM_INFO_PROGRESS_HEIGHT),
            ),
            Some(info_root),
        );
    let progress_text = LabelBuilder::new("0%")
        .font_size(ROOM_INFO_PROGRESS_FONT)
        .colored(ROOM_PANEL_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_INFO_PROGRESS_X, ROOM_INFO_PROGRESS_Y),
                Vec2::new(progress_width, ROOM_INFO_PROGRESS_HEIGHT),
            ),
            Some(info_root),
        );
    Panels {
        stats_root,
        info_root,
        score_text,
        smashed_text,
        readout,
        controls,
        progress,
        progress_text,
    }
}

fn stat_label(world: &mut World, parent: Entity, y: f32) -> Entity {
    LabelBuilder::new("")
        .font_size(ROOM_STATS_FONT)
        .colored(ROOM_PANEL_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                Vec2::new(ROOM_STATS_LABEL_WIDTH, ROOM_STATS_LABEL_HEIGHT),
                y,
            ),
            Some(parent),
        )
}

fn spawn_panel(world: &mut World, room: Entity, canvas: Vec2, meters: Vec2, at: Vec3) -> Entity {
    let root = world
        .spawn((
            UiPresenter::panel(canvas, meters),
            Transform {
                translation: at,
                ..Default::default()
            },
            ChildOf(room),
        ))
        .id();
    PanelBuilder::new()
        .fill(ROOM_PANEL_BACKDROP)
        .corner_radius(18.0)
        .border(ROOM_PANEL_BORDER)
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    root
}

/// Face both panels at the camera. Only the first receives the pulse scale.
pub(super) fn place(world: &mut World, panel: RoomScore, pulse: f32) {
    let Some(eye) = camera_in_room(world) else {
        return;
    };
    let Some(rotation) = world.get_resource::<CubePose>().map(|pose| pose.rotation) else {
        return;
    };
    let base = panel_base_in_room(rotation);
    let (stats_at, stats_rotation, info_at, info_rotation) =
        paired_panel_pose(base, up_in_room(rotation), eye);
    if let Some(mut transform) = world.get_mut::<Transform>(panel.stats_root) {
        transform.translation = stats_at;
        transform.rotation = stats_rotation;
        transform.scale = Vec3::splat(pulse);
    }
    if let Some(mut transform) = world.get_mut::<Transform>(panel.info_root) {
        transform.translation = info_at;
        transform.rotation = info_rotation;
        transform.scale = Vec3::ONE;
    }
}

/// The bottom-centre of the first panel, where flying blocks land.
pub(super) fn anchor(world: &World) -> Option<Vec3> {
    let rotation = world.get_resource::<CubePose>()?.rotation;
    let eye = camera_in_room(world)?;
    let base = panel_base_in_room(rotation);
    let (stats_at, stats_rotation, _, _) = paired_panel_pose(base, up_in_room(rotation), eye);
    Some(stats_at - stats_rotation * Vec3::Y * (ROOM_STATS_METERS.y * 0.5))
}

fn panel_base_in_room(rotation: draclyn::Quat) -> Vec3 {
    up_in_room(rotation) * ROOM_PANEL_RADIUS
}

fn panel_offsets() -> (f32, f32) {
    (
        -ROOM_PANEL_WIDTH * 0.5 + ROOM_STATS_METERS.x * 0.5,
        ROOM_PANEL_WIDTH * 0.5 - ROOM_INFO_METERS.x * 0.5,
    )
}

fn paired_panel_pose(
    base: Vec3,
    up: Vec3,
    eye: Vec3,
) -> (Vec3, draclyn::Quat, Vec3, draclyn::Quat) {
    let (stats_offset, info_offset) = panel_offsets();
    let normal = (eye - base).normalize_or(Vec3::Z);
    let rotation = face_rotation(up, normal);
    let stats_center =
        base + rotation * (Vec3::X * stats_offset + Vec3::Y * (ROOM_STATS_METERS.y * 0.5));
    let info_center =
        base + rotation * (Vec3::X * info_offset + Vec3::Y * (ROOM_INFO_METERS.y * 0.5));
    (stats_center, rotation, info_center, rotation)
}

fn up_in_room(rotation: draclyn::Quat) -> Vec3 {
    rotation.inverse() * Vec3::Y
}

fn camera_in_room(world: &World) -> Option<Vec3> {
    let pose = world.get_resource::<CubePose>()?;
    let camera = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<Transform>(refs.camera))
        .map(|camera| camera.translation)
        .or_else(|| world.get_resource::<Aim>().map(|aim| aim.head))?;
    Some(pose.to_local(camera))
}
