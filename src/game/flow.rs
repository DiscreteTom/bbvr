//! Where the game is between one thing and the next.
//!
//! The game used to start playing the moment it launched: there was nothing
//! between opening the app and aiming the gun. This module is the small state
//! machine that stands in front of that — the title screen, a run, the pause the
//! menu puts over it, and the summary that waits when the room is full — and it
//! owns the one rule every one of those shares: **a run only advances while it
//! is being played.**
//!
//! The rule is kept in two places, because a run is two things: the rules'
//! clock, which stops when [`super::sync`] leaves [`super::rules::advance`]
//! uncalled, and the physical world, which [`enforce`] holds still. An inactive
//! physics world does not step at all — every body keeps its pose and its
//! velocity and no contacts are made or broken — so a run paused with a volley
//! in the air resumes with the volley exactly where it was, mid-bounce.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{despawn_recursive, PhysicsWorld3D};

use crate::sim::Sim;

use super::components::{Game, Views};

/// Which of the game's phases is current.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Run {
    /// The title screen: the main menu is up and no run has started.
    #[default]
    Title,
    /// A run is in progress and the player is playing it.
    Playing,
    /// A run is in progress and the main menu — or a screen opened from it — is
    /// up over it. The run, and its clock, wait.
    Paused,
    /// The room is full and the run is done: the summary is up.
    Over,
}

impl Run {
    /// Whether the run is being played: a live run with no menu over it.
    pub fn playing(self) -> bool {
        matches!(self, Run::Playing)
    }

    /// Whether there is a run that can be resumed: the player is in the middle
    /// of one, playing it or paused over it. This is what the menu's *continue*
    /// offers, and there is nothing to offer on the title screen.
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
pub fn set(world: &mut World, phase: Run) {
    if get(world) == phase {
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

/// Start a fresh run and play it.
pub fn start_run(world: &mut World) {
    forget_views(world);
    super::sync::restore_the_room(world);
    world.resource_mut::<Game>().0 = Sim::new(super::input::fresh_seed());
    // The player has been reading the menu and looking about, and the room has
    // held its place in the world while they did. A fresh run opens with the
    // room in front of them rather than wherever the last one left it — or in a
    // hand still carrying it, so the run never starts on a room behind them.
    super::cube::reset_room(world);
    set(world, Run::Playing);
    log::info!("a new run starts");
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
/// This is what keeps the title screen from spending a solver step on a room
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
