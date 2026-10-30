//! The run's panel above the room.
//!
//! It carries the round, the room score, the run timer, how full the room is and
//! the controls. It is part of the room rather than the player's hand: it stays
//! on the world-space vertical above the room centre while turning square-on to
//! the camera, so rotating the room never carries the panel around to its side
//! or lays the text on its side.

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{
    I18nKey, LabelBuilder, PanelBuilder, ProgressBar, ProgressBarBuilder, TextAlign, Transform,
    Translated, UiNode, UiPresenter, UiText, Vec2, Vec3,
};

use crate::game::components::{Aim, CubePose, Game, RigRefs};
use crate::game::hp_text::face_rotation;
use crate::game::i18n::{self, Key};
use crate::game::tuning::{
    ROOM_SCORE_BACKDROP, ROOM_SCORE_BORDER, ROOM_SCORE_CANVAS, ROOM_SCORE_FONT,
    ROOM_SCORE_HINT_COLOR, ROOM_SCORE_HINT_FONT, ROOM_SCORE_HINT_HEIGHT, ROOM_SCORE_HINT_Y,
    ROOM_SCORE_LINE_HEIGHT, ROOM_SCORE_LINE_Y, ROOM_SCORE_METERS, ROOM_SCORE_NOTICE_COLOR,
    ROOM_SCORE_NOTICE_SECS, ROOM_SCORE_PROGRESS_CORNER, ROOM_SCORE_PROGRESS_FILL,
    ROOM_SCORE_PROGRESS_FONT, ROOM_SCORE_PROGRESS_HEIGHT, ROOM_SCORE_PROGRESS_LABEL_WIDTH,
    ROOM_SCORE_PROGRESS_LABEL_X, ROOM_SCORE_PROGRESS_TRACK, ROOM_SCORE_PROGRESS_X,
    ROOM_SCORE_PROGRESS_Y, ROOM_SCORE_PULSE_PEAK, ROOM_SCORE_PULSE_SECS, ROOM_SCORE_RADIUS,
    ROOM_SCORE_TEXT_COLOR,
};
use crate::sim::options::Language;
use crate::sim::tuning::ROOM_CAPACITY;
use crate::sim::{Event, Refusal, Sim};

/// The world panel above the room and the labels it writes.
#[derive(Resource, Clone, Copy, Debug)]
pub struct RoomScore {
    pub root: Entity,
    /// The run's numbers, or the reason a refused trigger did nothing.
    pub text: Entity,
    /// The controls under the numbers.
    pub controls: Entity,
    /// The room-fill bar.
    pub progress: Entity,
    /// The percentage over the room-fill bar.
    pub progress_text: Entity,
    pending_score: u32,
    pulse_elapsed: Option<f32>,
    notice: Option<Notice>,
}

/// A refusal warning and how long it has left.
#[derive(Clone, Copy, Debug)]
struct Notice {
    key: Key,
    left: f32,
}

/// The run's numbers as the room panel writes them.
///
/// The score uses the room scoreboard's `standing +gain` form. The gain is left
/// off at zero, and a displayed total may lag the simulation while damage gains
/// are flying to the panel.
pub fn text(sim: &Sim, shown: u64, language: Language) -> String {
    let (standing_score, score_gain) = sim.score_parts_for(shown);
    Key::Readout {
        round: sim.round,
        standing_score,
        score_gain,
        secs: sim.run_secs.max(0.0) as u32,
    }
    .tr(language)
    .into_owned()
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
        .spawn(
            world,
            UiNode::bar(
                draclyn::Vec2::new(ROOM_SCORE_CANVAS.x, ROOM_SCORE_LINE_HEIGHT),
                ROOM_SCORE_LINE_Y,
            ),
            Some(root),
        );
    let controls = LabelBuilder::new(i18n::tr(world, Key::Controls))
        .font_size(ROOM_SCORE_HINT_FONT)
        .colored(ROOM_SCORE_HINT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                draclyn::Vec2::new(ROOM_SCORE_CANVAS.x, ROOM_SCORE_HINT_HEIGHT),
                ROOM_SCORE_HINT_Y,
            ),
            Some(root),
        );
    world.entity_mut(controls).insert(Translated(Key::Controls));
    let progress_label = LabelBuilder::new(i18n::tr(world, Key::RoomFill))
        .font_size(ROOM_SCORE_PROGRESS_FONT)
        .colored(ROOM_SCORE_HINT_COLOR)
        .aligned(TextAlign::Left)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_SCORE_PROGRESS_LABEL_X, ROOM_SCORE_PROGRESS_Y),
                Vec2::new(ROOM_SCORE_PROGRESS_LABEL_WIDTH, ROOM_SCORE_PROGRESS_HEIGHT),
            ),
            Some(root),
        );
    world
        .entity_mut(progress_label)
        .insert(Translated(Key::RoomFill));
    let progress = ProgressBarBuilder::new(0.0, ROOM_CAPACITY as f32)
        .background(ROOM_SCORE_PROGRESS_TRACK)
        .fill(ROOM_SCORE_PROGRESS_FILL)
        .corner_radius(ROOM_SCORE_PROGRESS_CORNER)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_SCORE_PROGRESS_X, ROOM_SCORE_PROGRESS_Y),
                Vec2::new(
                    ROOM_SCORE_CANVAS.x - ROOM_SCORE_PROGRESS_X - ROOM_SCORE_PROGRESS_LABEL_X,
                    ROOM_SCORE_PROGRESS_HEIGHT,
                ),
            ),
            Some(root),
        );
    let progress_text = LabelBuilder::new("0%")
        .font_size(ROOM_SCORE_PROGRESS_FONT)
        .colored(ROOM_SCORE_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::at(
                Vec2::new(ROOM_SCORE_PROGRESS_X, ROOM_SCORE_PROGRESS_Y),
                Vec2::new(
                    ROOM_SCORE_CANVAS.x - ROOM_SCORE_PROGRESS_X - ROOM_SCORE_PROGRESS_LABEL_X,
                    ROOM_SCORE_PROGRESS_HEIGHT,
                ),
            ),
            Some(root),
        );
    RoomScore {
        root,
        text,
        controls,
        progress,
        progress_text,
        pending_score: 0,
        pulse_elapsed: None,
        notice: None,
    }
}

/// Write this frame's numbers, or a refusal in their place, and turn the panel
/// toward the camera.
pub fn update(world: &mut World, dt: f32) {
    let Some(score) = world.get_resource::<RoomScore>().copied() else {
        return;
    };
    let Some((shown, filled)) = world.get_resource::<Game>().map(|game| {
        (
            game.0.score.saturating_sub(u64::from(score.pending_score)),
            game.0.field.count_filled(),
        )
    }) else {
        return;
    };
    if let Some(mut progress) = world.get_mut::<ProgressBar>(score.progress) {
        let value = filled as f32;
        if progress.value != value {
            progress.value = value;
        }
    }
    let percent = (filled.saturating_mul(100) / ROOM_CAPACITY).min(100);
    let progress_content = format!("{percent}%");
    if let Some(mut progress_text) = world.get_mut::<UiText>(score.progress_text) {
        if progress_text.content != progress_content {
            progress_text.content = progress_content;
        }
    }
    let notice = tick_notice(world, dt);
    let language = i18n::language_of(world);
    let content = match notice {
        Some(key) => key.tr(language).into_owned(),
        None => text(&world.resource::<Game>().0, shown, language),
    };
    let colour = if notice.is_some() {
        ROOM_SCORE_NOTICE_COLOR
    } else {
        ROOM_SCORE_TEXT_COLOR
    };
    if let Some(mut text) = world.get_mut::<UiText>(score.text) {
        if text.content != content {
            text.content = content;
        }
        if text.color != Some(colour) {
            text.color = Some(colour);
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

/// Take a refused trigger as a warning on the room panel.
pub fn refuse(world: &mut World, reason: Refusal) {
    let key = match reason {
        Refusal::Inside => Key::RefusedInside,
        Refusal::Outside => Key::RefusedOutside,
    };
    let Some(mut score) = world.get_resource_mut::<RoomScore>() else {
        return;
    };
    score.notice = Some(Notice {
        key,
        left: ROOM_SCORE_NOTICE_SECS,
    });
}

/// Answer the frame's last refused trigger on the room panel.
pub fn on_events(world: &mut World, events: &[Event]) {
    let mut refusal = None;
    for event in events {
        if let Event::Refused { reason } = event {
            refusal = Some(*reason);
        }
    }
    if let Some(reason) = refusal {
        refuse(world, reason);
    }
}

fn tick_notice(world: &mut World, dt: f32) -> Option<Key> {
    let mut score = world.resource_mut::<RoomScore>();
    let Some(mut notice) = score.notice else {
        return None;
    };
    notice.left -= dt;
    if notice.left > 0.0 {
        score.notice = Some(notice);
        return Some(notice.key);
    }
    score.notice = None;
    None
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

/// Hold one block-hit point back from the displayed score while its `+1` flies.
pub(crate) fn begin_score(world: &mut World) {
    if let Some(mut score) = world.get_resource_mut::<RoomScore>() {
        score.pending_score = score.pending_score.saturating_add(1);
    }
}

/// Let one arrived block-hit `+1` reach the displayed score.
pub(crate) fn credit_score(world: &mut World) {
    if let Some(mut score) = world.get_resource_mut::<RoomScore>() {
        score.pending_score = score.pending_score.saturating_sub(1);
        score.pulse_elapsed = Some(0.0);
    }
}

/// Forget held-back score when a new run replaces the room.
pub(crate) fn reset_pending(world: &mut World) {
    if let Some(mut score) = world.get_resource_mut::<RoomScore>() {
        score.pending_score = 0;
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
