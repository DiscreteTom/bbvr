//! Drawing and placing the room's information and operation panels.
//!
//! This module owns the physical layout: the merged run panel above the room
//! and the controls panel below it. Both sit on the sphere circumscribing the
//! cube. The state and animation policy stay in the parent module.

use draclyn::ecs::prelude::{ChildOf, Entity, World};
use draclyn::{
    LabelBuilder, PanelBuilder, ProgressBarBuilder, TextAlign, Transform, Translated, UiNode,
    UiPresenter, UiText, Vec2, Vec3,
};

use crate::game::components::{Aim, CubePose, RigRefs};
use crate::game::hp_text::face_rotation;
use crate::game::i18n::{self, Key};
use crate::game::tuning::*;
use crate::sim::tuning::ROOM_CAPACITY;

use super::RoomScore;

pub(super) struct Panels {
    pub hud_root: Entity,
    pub hud_panel: Entity,
    pub prompt_root: Entity,
    pub prompt_panel: Entity,
    pub score_text: Entity,
    pub score_gain_text: Entity,
    pub smashed_text: Entity,
    pub smashed_gain_text: Entity,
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
    let up = up_in_room(rotation);
    let hud_at = hud_center(up);
    let prompt_at = prompt_center(up);
    let (hud_root, hud_panel) = spawn_panel(world, room, ROOM_HUD_CANVAS, ROOM_HUD_METERS, hud_at);
    let (prompt_root, prompt_panel) = spawn_panel(
        world,
        room,
        ROOM_PROMPT_CANVAS,
        ROOM_PROMPT_METERS,
        prompt_at,
    );

    let readout = LabelBuilder::new("")
        .font_size(ROOM_HUD_READOUT_FONT)
        .colored(ROOM_PANEL_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                Vec2::new(ROOM_HUD_CANVAS.x, ROOM_HUD_READOUT_HEIGHT),
                ROOM_HUD_READOUT_Y,
            ),
            Some(hud_root),
        );
    let score_text = stat_label(
        world,
        hud_root,
        ROOM_HUD_SCORE_X,
        ROOM_HUD_TOTAL_WIDTH,
        TextAlign::Right,
    );
    let score_gain_text = stat_label(
        world,
        hud_root,
        ROOM_HUD_SCORE_GAIN_X,
        ROOM_HUD_GAIN_WIDTH,
        TextAlign::Left,
    );
    let smashed_text = stat_label(
        world,
        hud_root,
        ROOM_HUD_SMASHED_X,
        ROOM_HUD_TOTAL_WIDTH,
        TextAlign::Right,
    );
    let smashed_gain_text = stat_label(
        world,
        hud_root,
        ROOM_HUD_SMASHED_GAIN_X,
        ROOM_HUD_GAIN_WIDTH,
        TextAlign::Left,
    );
    let progress_label = LabelBuilder::new(i18n::tr(world, Key::RoomFill))
        .font_size(ROOM_HUD_PROGRESS_FONT)
        .colored(ROOM_PROMPT_COLOR)
        .aligned(TextAlign::Left)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_HUD_PROGRESS_LABEL_X, ROOM_HUD_PROGRESS_Y),
                Vec2::new(ROOM_HUD_PROGRESS_LABEL_WIDTH, ROOM_HUD_PROGRESS_HEIGHT),
            ),
            Some(hud_root),
        );
    world
        .entity_mut(progress_label)
        .insert(Translated(Key::RoomFill));
    let progress_width = ROOM_HUD_CANVAS.x - ROOM_HUD_PROGRESS_X - ROOM_HUD_PROGRESS_LABEL_X;
    let progress = ProgressBarBuilder::new(0.0, ROOM_CAPACITY as f32)
        .background(ROOM_HUD_PROGRESS_TRACK)
        .fill(ROOM_HUD_PROGRESS_FILL)
        .corner_radius(ROOM_HUD_PROGRESS_CORNER)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_HUD_PROGRESS_X, ROOM_HUD_PROGRESS_Y),
                Vec2::new(progress_width, ROOM_HUD_PROGRESS_HEIGHT),
            ),
            Some(hud_root),
        );
    let progress_text = LabelBuilder::new("0%")
        .font_size(ROOM_HUD_PROGRESS_FONT)
        .colored(ROOM_PANEL_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_HUD_PROGRESS_X, ROOM_HUD_PROGRESS_Y),
                Vec2::new(progress_width, ROOM_HUD_PROGRESS_HEIGHT),
            ),
            Some(hud_root),
        );

    let controls = LabelBuilder::new(i18n::tr(world, Key::Controls))
        .font_size(ROOM_PROMPT_FONT)
        .colored(ROOM_PROMPT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                Vec2::new(ROOM_PROMPT_CANVAS.x, ROOM_PROMPT_LINE_HEIGHT),
                ROOM_PROMPT_LINE_Y,
            ),
            Some(prompt_root),
        );
    world.entity_mut(controls).insert(Translated(Key::Controls));

    Panels {
        hud_root,
        hud_panel,
        prompt_root,
        prompt_panel,
        score_text,
        score_gain_text,
        smashed_text,
        smashed_gain_text,
        readout,
        controls,
        progress,
        progress_text,
    }
}

fn stat_label(world: &mut World, parent: Entity, x: f32, width: f32, align: TextAlign) -> Entity {
    LabelBuilder::new("")
        .font_size(ROOM_HUD_STAT_FONT)
        .colored(ROOM_PANEL_TEXT_COLOR)
        .aligned(align)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(x, ROOM_HUD_STAT_Y),
                Vec2::new(width, ROOM_HUD_STAT_HEIGHT),
            ),
            Some(parent),
        )
}

fn spawn_panel(
    world: &mut World,
    room: Entity,
    canvas: Vec2,
    meters: Vec2,
    at: Vec3,
) -> (Entity, Entity) {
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
    let background = PanelBuilder::new()
        .fill(ROOM_PANEL_BACKDROP)
        .corner_radius(18.0)
        .border(ROOM_PANEL_BORDER)
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    (root, background)
}

/// Face both panels at the camera. The merged run panel grows by an equal
/// margin on every side while each round-gain label follows its own pulse.
pub(super) fn place(world: &mut World, panel: RoomScore, score_pulse: f32, smashed_pulse: f32) {
    let Some(eye) = camera_in_room(world) else {
        return;
    };
    let Some(rotation) = world.get_resource::<CubePose>().map(|pose| pose.rotation) else {
        return;
    };
    let up = up_in_room(rotation);
    let (hud_at, hud_rotation) = hud_pose(up, eye);
    if let Some(mut transform) = world.get_mut::<Transform>(panel.hud_root) {
        transform.translation = hud_at;
        transform.rotation = hud_rotation;
        transform.scale = Vec3::ONE;
    }
    if let Some(mut node) = world.get_mut::<UiNode>(panel.hud_panel) {
        let pulse = score_pulse.max(smashed_pulse);
        let strength = (pulse - 1.0) / (ROOM_STAT_PULSE_PEAK - 1.0);
        let margin = ROOM_HUD_PULSE_MARGIN * strength;
        *node = UiNode::centered(ROOM_HUD_CANVAS + Vec2::splat(margin * 2.0));
    }
    for (entity, pulse) in [
        (panel.score_gain_text, score_pulse),
        (panel.smashed_gain_text, smashed_pulse),
    ] {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            text.font_size = Some(ROOM_HUD_STAT_FONT * pulse);
        }
    }
    let (prompt_at, prompt_rotation) = prompt_pose(up, eye);
    if let Some(mut transform) = world.get_mut::<Transform>(panel.prompt_root) {
        transform.translation = prompt_at;
        transform.rotation = prompt_rotation;
        transform.scale = Vec3::ONE;
    }
}

/// The bottom-centre of the merged run panel, where flying blocks land.
pub(super) fn anchor(world: &World) -> Option<Vec3> {
    let rotation = world.get_resource::<CubePose>()?.rotation;
    let eye = camera_in_room(world)?;
    let (hud_at, hud_rotation) = hud_pose(up_in_room(rotation), eye);
    Some(hud_at - hud_rotation * Vec3::Y * (ROOM_HUD_METERS.y * 0.5))
}

fn hud_center(up: Vec3) -> Vec3 {
    up * (ROOM_PANEL_RADIUS + ROOM_HUD_METERS.y * 0.5)
}

fn prompt_center(up: Vec3) -> Vec3 {
    -up * (ROOM_PANEL_RADIUS + ROOM_PROMPT_METERS.y * 0.5)
}

fn hud_pose(up: Vec3, eye: Vec3) -> (Vec3, draclyn::Quat) {
    let center = hud_center(up);
    let normal = (eye - center).normalize_or(Vec3::Z);
    (center, face_rotation(up, normal))
}

fn prompt_pose(up: Vec3, eye: Vec3) -> (Vec3, draclyn::Quat) {
    let center = prompt_center(up);
    let normal = (eye - center).normalize_or(Vec3::Z);
    (center, face_rotation(up, normal))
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
