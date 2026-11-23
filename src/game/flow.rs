//! Where the game is between one thing and the next.
//!
//! The game used to start playing the moment it launched: there was nothing
//! between opening the app and aiming the gun. This module is the small state
//! machine that stands in front of that — the title screen, a run, the pause the
//! menu button puts over it, and the summary that waits when the container is full —
//! and it owns the one rule every one of those shares: **a run only advances
//! while it is being played.**
//!
//! The rule is kept in two places, because a run is two things: the rules'
//! clock, which stops when [`super::sync`] leaves [`super::rules::advance`]
//! uncalled, and the physical world, which [`enforce`] holds still. An inactive
//! physics world does not step at all — every body keeps its pose and its
//! velocity and no contacts are made or broken — so a run paused with a volley
//! in the air resumes with the volley exactly where it was, mid-bounce.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{despawn_recursive, PhysicsWorld3D};

use crate::sim::{GameMode, Sim, TutorialStage};

use super::components::{Game, Views};

/// Which of the game's phases is current.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Run {
    /// The title screen: the main menu is up and no run has started.
    #[default]
    Title,
    /// A run is in progress and the player is playing it.
    Playing,
    /// A new arcade run is about to start. The container and run panels are
    /// hidden while the objective panel explains the loss condition.
    Briefing,
    /// A run is in progress and the pause menu is up in its place (see
    /// [`super::pause`]). The run and its clock wait unchanged, while the
    /// container, balls, and container panels step aside.
    Paused,
    /// The arcade container has filled. The run is frozen with its final state
    /// still visible while the failure sound plays, before the summary opens.
    Failing,
    /// The failed board has faded out. The container waits to be reset before
    /// the summary is built against the player's interface frame.
    AwaitingSummary,
    /// A panel is fading out before the game returns to the title. The
    /// container stays in its gameplay pose until the interface seam.
    ReturningToTitle,
    /// The container is full and the run is done: the summary is up.
    Over,
}

impl Run {
    /// Whether the run is being played: a live run with no menu over it.
    pub fn playing(self) -> bool {
        matches!(self, Run::Playing)
    }

    /// Whether there is a run that can be resumed: the player is in the middle
    /// of one, playing it or paused. This is the run the pause menu's
    /// *continue* hands back, exactly where the pause caught it. The main menu's
    /// own *continue* is a different thing: at the title there is no run in
    /// memory to answer for, so it picks up the run as it was written down
    /// instead, and a run left for the title from the pause menu is one of those.
    pub fn live(self) -> bool {
        matches!(self, Run::Playing | Run::Paused)
    }
}

/// The current phase, or the title screen before the resource is set up.
pub fn get(world: &World) -> Run {
    world.get_resource::<Run>().copied().unwrap_or_default()
}

/// Whether the run is being played this frame.
pub fn playing(world: &World) -> bool {
    get(world).playing()
}

/// Whether there is a run to resume.
pub fn live(world: &World) -> bool {
    get(world).live()
}

/// Move to `phase`, if that is not where the game already is.
///
/// A phase change alone does not reset the container. Transitions that leave
/// gameplay go through [`begin_return_to_title`] or [`begin_summary`], then
/// [`finish_handover`] performs the reset at the fully transparent interface
/// seam so no visible layer snaps with the play-space rig.
pub fn set(world: &mut World, phase: Run) {
    let before = get(world);
    if before == phase {
        return;
    }
    *world.resource_mut::<Run>() = phase;
    // A run that is being played has no panel over it, so the interface's place
    // goes with the last panel the player closed: the next one to be summoned —
    // the pause, or the summary at the end of the run — is put in front of the
    // player rather than standing where the last one was left.
    if phase == Run::Playing {
        super::panel::forget(world);
    }
    log::debug!("phase -> {phase:?}");
}

/// Start leaving a paused or finished run for the title.
///
/// The current panel fades out first. [`finish_handover`] resets the container
/// only once that panel has reached the transparent seam, and only then moves
/// to [`Run::Title`] so the main menu is summoned in the new interface frame.
pub(crate) fn begin_return_to_title(world: &mut World) {
    if super::tutorial::is_active(world) {
        super::music::keep_playing_to_title(world);
    }
    set(world, Run::ReturningToTitle);
}

/// Start clearing the failed board before its summary is built.
pub(crate) fn begin_summary(world: &mut World) {
    set(world, Run::AwaitingSummary);
}

/// Finish a handover once both visible layers have reached the transparent seam.
///
/// The fade owns the timing and calls this at the seam. Resetting here keeps the
/// old container and its panels in place for their whole fade, then gives the
/// title or summary a clean interface frame to be built in.
pub(crate) fn finish_handover(world: &mut World) {
    match get(world) {
        Run::ReturningToTitle => {
            // The title is a fresh interface, not the failed run's final frame.
            // The failure beat drops the key light; restore its authored energy
            // and colour before the play-space reset rebuilds the title against
            // the player.
            super::sync::restore_the_container(world);
            super::tutorial::stop(world);
            reset_for_interface(world);
            set(world, Run::Title);
        }
        Run::AwaitingSummary => super::summary::on_run_lost(world),
        _ => {}
    }
}

/// Reset the play-space pose and let the old panel frame go.
///
/// This is deliberately separate from [`set`]: the caller chooses the seam at
/// which the visible interface has finished fading.
pub(crate) fn reset_for_interface(world: &mut World) {
    super::cube::reset_container(world);
    super::panel::forget(world);
}

/// Start a fresh run and play it.
pub fn start_run(world: &mut World) {
    start_run_in(world, GameMode::Arcade);
}

/// Start a fresh run in `mode` and play it.
pub fn start_run_in(world: &mut World, mode: GameMode) {
    let (ball, devices) = {
        let profile = &world.resource::<super::meta::Meta>().profile;
        (profile.selected_ball, profile.enabled_devices())
    };
    super::tutorial::stop(world);
    forget_views(world);
    super::growth::clear(world);
    super::magazine::reset_round_bonus(world);
    super::sync::restore_the_container(world);
    let mut sim = Sim::with_mode(super::input::fresh_seed(), ball, mode);
    sim.devices = devices;
    world.resource_mut::<Game>().0 = sim;
    super::score_popup::clear(world);
    // The player has been reading the menu and looking about, and the container has
    // held its place in the world while they did. A fresh run opens with the
    // container in front of them rather than wherever the last one left it — or in a
    // hand still carrying it, so the run never starts on a container behind them.
    super::cube::reset_container(world);
    set(
        world,
        if mode == GameMode::Arcade {
            Run::Briefing
        } else {
            Run::Playing
        },
    );
    // A run is written down the moment it starts, so *continue* always has the
    // run that is really in progress to offer — a run not a round old yet
    // included — and every round it plays writes it again (see [`save_the_run`]).
    save_the_run(world);
    log::info!("a new {} run starts", mode.name());
}

/// Start the fixed first-run tutorial.
///
/// A tutorial is not one of the saved game modes: it owns a sequence of fixed
/// fields, never writes an arcade or endless slot, and ends by returning to the
/// title. The menu fades its instruction panel in through the same interface
/// seam as the arcade objective.
pub fn start_tutorial(world: &mut World) {
    let ball = world
        .get_resource::<Game>()
        .map(|game| game.0.ball_type)
        .unwrap_or(crate::sim::BallType::Standard);
    super::tutorial::stop(world);
    forget_views(world);
    super::growth::clear(world);
    super::magazine::reset_round_bonus(world);
    super::sync::restore_the_container(world);
    world.resource_mut::<Game>().0 =
        Sim::tutorial_stage(super::input::fresh_seed(), ball, TutorialStage::BreakBlock);
    super::score_popup::clear(world);
    super::container_score::reset_pending(world);
    super::cube::reset_container(world);
    super::tutorial::begin(world, TutorialStage::BreakBlock);
    set(world, Run::Briefing);
    log::info!("the tutorial starts");
}

/// Continue: pick a run back up. This is both *continue* buttons — the pause
/// menu's, which hands back the run the player stopped, and the title menu's,
/// which has only the save to go on.
///
/// Two runs can be picked up, and the one in memory comes first. A run the
/// player has paused resumes exactly where it stopped — balls in the air and
/// all — because that is what makes the pause a pause. With no run in memory —
/// the game has just opened, or the player is at the title after a session that
/// ended mid-run — the saved run is rebuilt instead: the run as the end of its
/// last round left it, which is a round about to start.
///
/// Returns whether there was a run to continue.
pub fn resume(world: &mut World) -> bool {
    resume_in(world, GameMode::Arcade)
}

/// Continue the run saved for `mode`.
pub fn resume_in(world: &mut World, mode: GameMode) -> bool {
    if live(world) {
        set(world, Run::Playing);
        log::info!("the run resumes");
        return true;
    }
    let Some(save) = world
        .get_resource::<super::meta::Meta>()
        .and_then(|meta| meta.run(mode).cloned())
    else {
        return false;
    };
    // The run is played with the ball the game is played with, exactly as a
    // fresh one is: the save does not carry a ball type.
    let (ball, devices) = {
        let profile = &world.resource::<super::meta::Meta>().profile;
        (profile.selected_ball, profile.enabled_devices())
    };
    let mut restored = Sim::restore(&save, ball);
    restored.devices = devices;
    // A save whose container comes back full is a run that was already over when it
    // was written — a file from some other build, or one a hand has edited —
    // and a full container has no move left in it. It is let go of rather than
    // opened on a run that can never be fired, which is the one thing worse
    // than having no run at all.
    if restored.state == crate::sim::State::Lost {
        log::warn!("the saved run has nowhere left to grow; it is dropped");
        super::meta::discard_run(world, mode);
        return false;
    }
    super::tutorial::stop(world);
    forget_views(world);
    super::growth::clear(world);
    super::magazine::reset_round_bonus(world);
    super::sync::restore_the_container(world);
    world.resource_mut::<Game>().0 = restored;
    super::score_popup::clear(world);
    // The saved container has never been in this player's hands, and a run opens
    // with the container in front of the player, so it is put there rather than left
    // wherever this session's own container happens to be.
    super::cube::reset_container(world);
    set(world, Run::Playing);
    log::info!(
        "the saved run is picked back up: round {}, score {}, {} balls in the gun",
        save.round,
        save.score,
        save.magazine
    );
    true
}

/// Write the run in progress down: its numbers and every block and device
/// standing in its container, so a session that ends here has one to continue.
///
/// This is called the moment a round ends — every ball is back in the gun, every
/// block-hit score has landed, and the next batch has just arrived in the
/// container — which is the one moment in a run when the container stands still.
pub(crate) fn save_the_run(world: &mut World) {
    let save = world.resource::<Game>().0.save();
    super::meta::store_run(world, save);
}

/// Play the run already set up rather than replacing it.
///
/// The development autoplay uses this: the app opens on the run's own fresh
/// seed instead of the title screen, so a whole run can be watched without a
/// headset and without a click.
pub fn begin(world: &mut World) {
    set(world, Run::Playing);
}

/// Hold the physical world still whenever a run is not being played.
///
/// This is what keeps the title screen from spending a solver step on a container
/// nobody is in yet, and what makes the pause honest: a volley in flight is held
/// exactly where it was — no integration, no contacts — rather than grinding on
/// under a menu.
pub fn enforce(world: &mut World) {
    let playing = playing(world);
    let Some(mut physics) = world.get_resource_mut::<PhysicsWorld3D>() else {
        return;
    };
    if physics.is_active() != playing {
        physics.set_active(playing);
    }
}

/// Drop every mesh the view is tracking, so the next run rebuilds the cube.
fn forget_views(world: &mut World) {
    let cells = world.resource::<Views>().cells.clone();
    for entity in cells.into_iter().flatten() {
        despawn_recursive(world, entity);
    }
    super::balls::forget(world);
    world.resource_mut::<Views>().forget();
}

#[cfg(test)]
mod tests;
