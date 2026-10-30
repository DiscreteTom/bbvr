//! The run score that floats above the room.
//!
//! It is part of the room rather than the player's hand, but it is a readout
//! rather than a block: it stays on the world-space vertical above the room
//! centre while turning square-on to the camera, so rotating the room never
//! carries the numbers around to its side or lays them on their side.

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{
    LabelBuilder, PanelBuilder, TextAlign, Transform, UiNode, UiPresenter, UiText, Vec3,
};

use crate::game::components::{Aim, CubePose, Game, RigRefs};
use crate::game::hp_text::face_rotation;
use crate::game::tuning::{
    ROOM_SCORE_BACKDROP, ROOM_SCORE_BORDER, ROOM_SCORE_CANVAS, ROOM_SCORE_FONT, ROOM_SCORE_METERS,
    ROOM_SCORE_PULSE_PEAK, ROOM_SCORE_PULSE_SECS, ROOM_SCORE_RADIUS, ROOM_SCORE_TEXT_COLOR,
};

/// The world panel above the room and the label it writes each frame.
#[derive(Resource, Clone, Copy, Debug)]
pub struct RoomScore {
    pub root: Entity,
    pub text: Entity,
    pending_damage: u32,
    pulse_elapsed: Option<f32>,
}

/// Attach the scoreboard to the room's draw subtree so it moves and fades with
/// the run. Its local offset is the world-up direction expressed in that frame.
pub fn spawn(world: &mut World, room: Entity) -> RoomScore {
    let rotation = world
        .get_resource::<CubePose>()
        .map(|pose| pose.rotation)
        .unwrap_or_default();
    let base = panel_base_in_room(rotation);
    let at = base + Vec3::Y * (ROOM_SCORE_METERS.y * 0.5);
    let root = world
        .spawn((
            UiPresenter::panel(ROOM_SCORE_CANVAS, ROOM_SCORE_METERS),
            Transform {
                translation: at,
                ..Default::default()
            },
            ChildOf(room),
        ))
        .id();
    PanelBuilder::new()
        .fill(ROOM_SCORE_BACKDROP)
        .corner_radius(18.0)
        .border(ROOM_SCORE_BORDER)
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    let text = LabelBuilder::new("")
        .font_size(ROOM_SCORE_FONT)
        .colored(ROOM_SCORE_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(root));
    RoomScore {
        root,
        text,
        pending_damage: 0,
        pulse_elapsed: None,
    }
}

/// Write this frame's score and turn the panel toward the camera.
pub fn update(world: &mut World, dt: f32) {
    let Some(score) = world.get_resource::<RoomScore>().copied() else {
        return;
    };
    let Some(game) = world.get_resource::<Game>() else {
        return;
    };
    let shown = game.0.score.saturating_sub(u64::from(score.pending_damage));
    let content = game.0.room_score_text_for(shown);
    if let Some(mut text) = world.get_mut::<UiText>(score.text) {
        if text.content != content {
            text.content = content;
        }
    }
    let pulse = advance_pulse(world, dt);

    let Some(eye) = camera_in_room(world) else {
        return;
    };
    let Some(rotation) = world.get_resource::<CubePose>().map(|pose| pose.rotation) else {
        return;
    };
    let up = up_in_room(rotation);
    let base = panel_base_in_room(rotation);
    let (at, panel_rotation) = score_panel_pose(base, up, eye);
    let Some(mut transform) = world.get_mut::<Transform>(score.root) else {
        return;
    };
    transform.translation = at;
    transform.rotation = panel_rotation;
    transform.scale = Vec3::splat(pulse);
}

/// The middle of the score panel's bottom edge, in the room's own frame.
fn panel_base_in_room(rotation: draclyn::Quat) -> Vec3 {
    up_in_room(rotation) * ROOM_SCORE_RADIUS
}

/// Place a panel with its bottom-centre on `base`, upright toward the world-up
/// direction, and facing `eye`. The panel transform is its centre, so the
/// centre moves by half its local height as the facing direction settles.
fn score_panel_pose(base: Vec3, up: Vec3, eye: Vec3) -> (Vec3, draclyn::Quat) {
    let half_height = ROOM_SCORE_METERS.y * 0.5;
    let mut normal = (eye - base).normalize_or(Vec3::Z);
    let mut rotation = face_rotation(up, normal);
    let mut center = base + rotation * Vec3::Y * half_height;
    // Facing is defined from the centre, while the bottom stays on `base`.
    // Two or three refinements settle the tilted centre for every useful
    // viewing angle without an awkward closed-form special case.
    for _ in 0..3 {
        normal = (eye - center).normalize_or(Vec3::Z);
        rotation = face_rotation(up, normal);
        center = base + rotation * Vec3::Y * half_height;
    }
    (center, rotation)
}

/// World up in the room's own frame.
fn up_in_room(rotation: draclyn::Quat) -> Vec3 {
    rotation.inverse() * Vec3::Y
}

/// Where the score panel stands in the room's own space.
pub(crate) fn anchor(world: &World) -> Option<Vec3> {
    let rotation = world.get_resource::<CubePose>()?.rotation;
    Some(panel_base_in_room(rotation))
}

/// Hold one damage point back from the displayed score while its `+1` flies.
pub(crate) fn begin_damage(world: &mut World) {
    if let Some(mut score) = world.get_resource_mut::<RoomScore>() {
        score.pending_damage = score.pending_damage.saturating_add(1);
    }
}

/// Let one arrived `+1` reach the displayed score.
pub(crate) fn credit_damage(world: &mut World) {
    if let Some(mut score) = world.get_resource_mut::<RoomScore>() {
        score.pending_damage = score.pending_damage.saturating_sub(1);
        score.pulse_elapsed = Some(0.0);
    }
}

/// Forget held-back damage when a new run replaces the room.
pub(crate) fn reset_pending(world: &mut World) {
    if let Some(mut score) = world.get_resource_mut::<RoomScore>() {
        score.pending_damage = 0;
        score.pulse_elapsed = None;
    }
}

fn advance_pulse(world: &mut World, dt: f32) -> f32 {
    let Some(mut score) = world.get_resource_mut::<RoomScore>() else {
        return 1.0;
    };
    let Some(elapsed) = score.pulse_elapsed.as_mut() else {
        return 1.0;
    };
    *elapsed += dt;
    let progress = (*elapsed / ROOM_SCORE_PULSE_SECS).clamp(0.0, 1.0);
    if progress >= 1.0 {
        score.pulse_elapsed = None;
        return 1.0;
    }
    let peak_at = 0.3;
    if progress < peak_at {
        1.0 + (ROOM_SCORE_PULSE_PEAK - 1.0) * smooth(progress / peak_at)
    } else {
        ROOM_SCORE_PULSE_PEAK
            + (1.0 - ROOM_SCORE_PULSE_PEAK) * smooth((progress - peak_at) / (1.0 - peak_at))
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The camera in the room's own coordinates: the scoreboard can then face it
/// without inheriting the room's turn.
fn camera_in_room(world: &World) -> Option<Vec3> {
    let pose = world.get_resource::<CubePose>()?;
    let camera = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<Transform>(refs.camera))
        .map(|camera| camera.translation)
        .or_else(|| world.get_resource::<Aim>().map(|aim| aim.head))?;
    Some(pose.to_local(camera))
}

#[cfg(test)]
mod tests;
