//! The run information above the room and operation prompt below it.
//!
//! One panel carries the round number, run timer, room fill, score and
//! smashed-block count. A second, smaller panel below the room carries the
//! controls and the refusal message that briefly replaces them. Both sit on the
//! sphere circumscribing the room and turn square-on to the camera. Only the
//! two `+M` labels grow when a flying block arrives; the merged panel wears a
//! matching background pulse while its total labels stay fixed.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{I18nKey, ProgressBar, UiText, Vec3};

use crate::game::components::Game;
use crate::game::i18n::{self, Key};
use crate::game::tuning::{
    ROOM_PANEL_TEXT_COLOR, ROOM_PROMPT_NOTICE_COLOR, ROOM_PROMPT_NOTICE_SECS,
    ROOM_STAT_PULSE_MIN_GAP_SECS, ROOM_STAT_PULSE_PEAK, ROOM_STAT_PULSE_SECS,
};
use crate::sim::options::Language;
use crate::sim::tuning::ROOM_CAPACITY;
use crate::sim::{Event, Refusal, Sim};

mod layout;

/// The merged run panel, the operation prompt, and the labels they write.
#[derive(Resource, Clone, Copy, Debug)]
pub struct RoomScore {
    /// The room the panels belong to.
    pub room: Entity,
    /// The merged run panel above the room.
    pub hud_root: Entity,
    /// The merged panel's background.
    pub hud_panel: Entity,
    /// The controls and refusal panel below the room.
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
    pending_score: u64,
    pending_smashed: u64,
    score_pulse: Option<f32>,
    smashed_pulse: Option<f32>,
    notice: Option<Notice>,
}

/// A refusal warning and how long it has left.
#[derive(Clone, Copy, Debug)]
struct Notice {
    key: Key,
    left: f32,
}

/// The merged panel's round line.
pub fn readout(sim: &Sim, language: Language) -> String {
    Key::Readout {
        round: sim.round,
        secs: sim.run_secs.max(0.0) as u32,
    }
    .tr(language)
    .into_owned()
}

/// One frame of the score strip's four labels.
#[derive(Debug, PartialEq, Eq)]
pub struct Stats {
    pub score: String,
    pub score_gain: String,
    pub smashed: String,
    pub smashed_gain: String,
}

/// The score strip's two totals and their round gains.
///
/// Once the current round has earned anything, both values are the standing
/// total and a separate `+M` gain. Between rounds the gain labels are empty.
/// A displayed gain can lag the simulation while its flying block is still on
/// the way.
pub fn stats(sim: &Sim, shown_score: u64, shown_smashed: u64, language: Language) -> Stats {
    let round = sim.score_this_round() > 0 || sim.smashed_this_round() > 0;
    let (score_standing, score_gain, smashed_standing, smashed_gain) = if round {
        (
            sim.score_before_round(),
            shown_score.saturating_sub(sim.score_before_round()),
            sim.smashed_before_round(),
            shown_smashed.saturating_sub(sim.smashed_before_round()),
        )
    } else {
        (shown_score, 0, shown_smashed, 0)
    };
    let gain = |value| {
        if round && value > 0 {
            format!("+{value}")
        } else {
            String::new()
        }
    };
    Stats {
        score: Key::ScoreStat {
            standing: score_standing,
            gain: 0,
            round: false,
        }
        .tr(language)
        .into_owned(),
        score_gain: gain(score_gain),
        smashed: Key::SmashedStat {
            standing: smashed_standing,
            gain: 0,
            round: false,
        }
        .tr(language)
        .into_owned(),
        smashed_gain: gain(smashed_gain),
    }
}

/// Attach both panels to the room's draw subtree so they move and fade with the
/// run.
pub fn spawn(world: &mut World, room: Entity) -> RoomScore {
    let panels = layout::spawn(world, room);
    RoomScore {
        room,
        hud_root: panels.hud_root,
        hud_panel: panels.hud_panel,
        prompt_root: panels.prompt_root,
        prompt_panel: panels.prompt_panel,
        score_text: panels.score_text,
        score_gain_text: panels.score_gain_text,
        smashed_text: panels.smashed_text,
        smashed_gain_text: panels.smashed_gain_text,
        readout: panels.readout,
        controls: panels.controls,
        progress: panels.progress,
        progress_text: panels.progress_text,
        pending_score: 0,
        pending_smashed: 0,
        score_pulse: None,
        smashed_pulse: None,
        notice: None,
    }
}

/// Write this frame's values, the prompt, and both panel poses.
pub fn update(world: &mut World, dt: f32) {
    let Some(panel) = world.get_resource::<RoomScore>().copied() else {
        return;
    };
    let language = i18n::language_of(world);
    let Some((filled, stats)) = world.get_resource::<Game>().map(|game| {
        let shown_score = game.0.score.saturating_sub(panel.pending_score);
        let shown_smashed = game.0.blocks_smashed.saturating_sub(panel.pending_smashed);
        (
            game.0.field.count_filled(),
            stats(&game.0, shown_score, shown_smashed, language),
        )
    }) else {
        return;
    };
    if let Some(mut progress) = world.get_mut::<ProgressBar>(panel.progress) {
        let value = filled as f32;
        if progress.value != value {
            progress.value = value;
        }
    }
    let percent = (filled.saturating_mul(100) / ROOM_CAPACITY).min(100);
    let progress_content = format!("{percent}%");
    if let Some(mut progress_text) = world.get_mut::<UiText>(panel.progress_text) {
        if progress_text.content != progress_content {
            progress_text.content = progress_content;
        }
    }
    let readout_content = readout(&world.resource::<Game>().0, language);
    if let Some(mut text) = world.get_mut::<UiText>(panel.readout) {
        if text.content != readout_content {
            text.content = readout_content;
        }
        if text.color != Some(ROOM_PANEL_TEXT_COLOR) {
            text.color = Some(ROOM_PANEL_TEXT_COLOR);
        }
    }
    let notice = tick_notice(world, dt);
    let content = notice
        .map(|key| key.tr(language).into_owned())
        .unwrap_or_else(|| Key::Controls.tr(language).into_owned());
    let colour = if notice.is_some() {
        ROOM_PROMPT_NOTICE_COLOR
    } else {
        crate::game::tuning::ROOM_PROMPT_COLOR
    };
    if let Some(mut text) = world.get_mut::<UiText>(panel.controls) {
        if text.content != content {
            text.content = content;
        }
        if text.color != Some(colour) {
            text.color = Some(colour);
        }
    }
    for (entity, content) in [
        (panel.score_text, stats.score),
        (panel.smashed_text, stats.smashed),
        (panel.score_gain_text, stats.score_gain),
        (panel.smashed_gain_text, stats.smashed_gain),
    ] {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            if text.content != content {
                text.content = content;
            }
        }
    }
    let (score_pulse, smashed_pulse) = advance_pulses(world, dt);
    layout::place(world, panel, score_pulse, smashed_pulse);
}

/// Take a refused trigger as a warning on the operation prompt.
pub fn refuse(world: &mut World, reason: Refusal) {
    let key = match reason {
        Refusal::Inside => Key::RefusedInside,
        Refusal::Outside => Key::RefusedOutside,
    };
    let Some(mut panel) = world.get_resource_mut::<RoomScore>() else {
        return;
    };
    panel.notice = Some(Notice {
        key,
        left: ROOM_PROMPT_NOTICE_SECS,
    });
}

/// Answer the frame's last refused trigger on the operation prompt.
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
    let mut panel = world.resource_mut::<RoomScore>();
    let Some(mut notice) = panel.notice else {
        return None;
    };
    notice.left -= dt;
    if notice.left > 0.0 {
        panel.notice = Some(notice);
        return Some(notice.key);
    }
    panel.notice = None;
    None
}

/// Where a flying block lands: the bottom-centre of the merged run panel.
pub(crate) fn anchor(world: &World) -> Option<Vec3> {
    layout::anchor(world)
}

/// Hold one block-hit point and, for a destroying hit, its smashed block back
/// until the flying block reaches the merged run panel.
pub(crate) fn begin_score(world: &mut World, destroyed: bool) {
    if let Some(mut panel) = world.get_resource_mut::<RoomScore>() {
        panel.pending_score = panel.pending_score.saturating_add(1);
        if destroyed {
            panel.pending_smashed = panel.pending_smashed.saturating_add(1);
        }
    }
}

/// Let one arrived block-hit reach the first panel's displayed values.
pub(crate) fn credit_score(world: &mut World, destroyed: bool) {
    if let Some(mut panel) = world.get_resource_mut::<RoomScore>() {
        panel.pending_score = panel.pending_score.saturating_sub(1);
        if destroyed {
            panel.pending_smashed = panel.pending_smashed.saturating_sub(1);
            request_pulse(&mut panel.smashed_pulse);
        }
        request_pulse(&mut panel.score_pulse);
    }
}

/// Forget held-back values when a new run replaces the room.
pub(crate) fn reset_pending(world: &mut World) {
    if let Some(mut panel) = world.get_resource_mut::<RoomScore>() {
        panel.pending_score = 0;
        panel.pending_smashed = 0;
        panel.score_pulse = None;
        panel.smashed_pulse = None;
    }
}

fn request_pulse(elapsed: &mut Option<f32>) {
    if elapsed.is_none_or(|elapsed| elapsed >= ROOM_STAT_PULSE_MIN_GAP_SECS) {
        *elapsed = Some(0.0);
    }
}

fn advance_pulses(world: &mut World, dt: f32) -> (f32, f32) {
    let Some(mut panel) = world.get_resource_mut::<RoomScore>() else {
        return (1.0, 1.0);
    };
    (
        advance_pulse(&mut panel.score_pulse, dt),
        advance_pulse(&mut panel.smashed_pulse, dt),
    )
}

fn advance_pulse(slot: &mut Option<f32>, dt: f32) -> f32 {
    let Some(elapsed) = slot.as_mut() else {
        return 1.0;
    };
    *elapsed += dt;
    let elapsed = *elapsed;
    let progress = (elapsed / ROOM_STAT_PULSE_SECS).clamp(0.0, 1.0);
    if progress >= 1.0 {
        *slot = None;
        return 1.0;
    }
    let peak_at = 0.3;
    if progress < peak_at {
        1.0 + (ROOM_STAT_PULSE_PEAK - 1.0) * smooth(progress / peak_at)
    } else {
        ROOM_STAT_PULSE_PEAK
            + (1.0 - ROOM_STAT_PULSE_PEAK) * smooth((progress - peak_at) / (1.0 - peak_at))
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests;
