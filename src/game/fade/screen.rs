//! Screen-to-screen changes inside the title interface.
//!
//! The run and panel layers fade through [`super::Fade`]. This module owns the
//! smaller state machine for a change *within* the panel layer: the outgoing
//! screen fades out first, the replacement is built at zero, and the next frame
//! starts bringing it up. Keeping the swap at the fully transparent seam means
//! the player never sees two half-drawn interface screens at once.

use draclyn::ecs::prelude::World;

use crate::game::{credits, gallery, help, leaderboard, menu, settings, tutorial};

/// A screen of the title interface that can replace the one currently standing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Panel {
    /// The main cube menu, optionally changing which menu level it shows.
    Menu(Option<menu::Screen>),
    /// The objective shown before a new arcade run.
    ArcadeBriefing,
    /// One of the tutorial's one-line lessons.
    TutorialBriefing,
    Gallery,
    Help,
    Leaderboard,
    Settings,
    Credits,
}

/// Where a screen replacement is in its two-leg fade.
#[derive(Default)]
pub(super) enum Switching {
    #[default]
    Idle,
    /// The outgoing screen is fading to the transparent seam.
    Leaving(Panel),
    /// The replacement is at the seam and is fading back up.
    Arriving,
}

impl Switching {
    pub(super) fn is_switching(&self) -> bool {
        !matches!(self, Self::Idle)
    }

    pub(super) fn is_leaving(&self) -> bool {
        matches!(self, Self::Leaving(_))
    }

    pub(super) fn begin(&mut self, panel: Panel) {
        if matches!(self, Self::Idle) {
            *self = Self::Leaving(panel);
        }
    }

    pub(super) fn take_pending(&mut self) -> Option<Panel> {
        match std::mem::take(self) {
            Self::Leaving(panel) => {
                *self = Self::Arriving;
                Some(panel)
            }
            other => {
                *self = other;
                None
            }
        }
    }

    pub(super) fn complete(&mut self, panel_alpha: f32) {
        if matches!(self, Self::Arriving) && panel_alpha >= 1.0 {
            *self = Self::Idle;
        }
    }
}

/// Replace the current title screen with `panel`.
///
/// This is called from game code that has already decided the player's action;
/// it is not a general-purpose panel dismiss. A world with no fade (a focused
/// unit test) gets the direct replacement it is written against.
pub(super) fn apply(world: &mut World, panel: Panel) {
    close_current(world);
    match panel {
        Panel::Menu(screen) => {
            // A standalone settings/help test has no title menu to return to;
            // closing its own screen is still the observable result there.
            if world.get_resource::<menu::MainMenu>().is_none() {
                return;
            }
            if let Some(screen) = screen {
                menu::set_screen_now(world, screen);
            }
            menu::open(world);
        }
        Panel::ArcadeBriefing => crate::game::arcade_intro::open(world),
        Panel::TutorialBriefing => tutorial::open_instruction(world),
        Panel::Gallery => gallery::open(world),
        Panel::Help => help::open(world),
        Panel::Leaderboard => leaderboard::open(world),
        Panel::Settings => settings::open(world),
        Panel::Credits => credits::open(world),
    }
}

/// Take down whichever interface screen is currently up.
///
/// Resources that may be absent in focused tests are checked before asking
/// their screens whether they are open.
fn close_current(world: &mut World) {
    if menu::is_open(world) {
        menu::close(world);
    }
    if gallery::is_open(world) {
        gallery::close(world);
    }
    if help::is_open(world) {
        help::close(world);
    }
    if world.get_resource::<leaderboard::Leaderboard>().is_some() && leaderboard::is_open(world) {
        leaderboard::close(world);
    }
    if world.get_resource::<settings::SettingsPanel>().is_some() && settings::is_open(world) {
        settings::close(world);
    }
    if world.get_resource::<credits::Credits>().is_some() && credits::is_open(world) {
        credits::close(world);
    }
    if world
        .get_resource::<crate::game::summary::Summary>()
        .is_some_and(crate::game::summary::Summary::is_open)
    {
        crate::game::summary::close(world);
    }
    if tutorial::is_open(world) {
        tutorial::close(world);
    }
}
