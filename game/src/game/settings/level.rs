//! The ten-percent value grid used by the settings levels.

use crate::sim::Options;

/// How far one hit of a level's minus or plus cube moves it.
pub(super) const LEVEL_STEP: f32 = 0.10;

/// One of the panel's levels, and the option it sets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Level {
    Haptics,
    Music,
    Effects,
}

impl Level {
    /// What the options are holding for this level.
    pub(super) fn of(self, options: &Options) -> f32 {
        match self {
            Level::Haptics => options.haptics,
            Level::Music => options.music,
            Level::Effects => options.effects,
        }
    }

    /// Set the level. Returns whether it changed anything.
    pub(super) fn set(self, options: &mut Options, value: f32) -> bool {
        // The controls step in tenths, so keep the stored value on that grid;
        // repeated floating-point additions must not drift the save.
        let value = ((value.clamp(0.0, 1.0) * 10.0).round() / 10.0).clamp(0.0, 1.0);
        let slot = match self {
            Level::Haptics => &mut options.haptics,
            Level::Music => &mut options.music,
            Level::Effects => &mut options.effects,
        };
        let changed = *slot != value;
        *slot = value;
        changed
    }

    /// The level's name in the log.
    pub(super) fn name(self) -> &'static str {
        match self {
            Level::Haptics => "vibration",
            Level::Music => "music",
            Level::Effects => "effects",
        }
    }
}

/// A level as the panel reads it back: a percentage.
pub(super) fn percent(level: f32) -> String {
    format!("{}%", (level.clamp(0.0, 1.0) * 100.0).round() as i32)
}
