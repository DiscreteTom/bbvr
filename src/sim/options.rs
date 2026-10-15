//! The adjustments the player can make to how the game presents itself.
//!
//! None of these touch the rules: they change how long a laser's beam takes to
//! sweep, how hard the controllers buzz, and how loud the music and the effects
//! are. They live here, as plain data, so the profile can save them and so the
//! view reads them in exactly one place.

/// How fast a laser's beam sweeps the lines it cleared.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LaserSweep {
    #[default]
    Standard,
    /// Shorter and less movement across the view, for a player who is sensitive
    /// to it.
    Quick,
}

impl LaserSweep {
    pub const ALL: [LaserSweep; 2] = [LaserSweep::Standard, LaserSweep::Quick];

    /// Multiplier on the beam's sweep time.
    pub fn scale(self) -> f32 {
        match self {
            LaserSweep::Standard => 1.0,
            LaserSweep::Quick => 0.4,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            LaserSweep::Standard => "standard",
            LaserSweep::Quick => "quick",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        LaserSweep::ALL
            .into_iter()
            .find(|value| value.name() == text)
    }
}

/// The languages the game speaks.
///
/// This is the game's locale type: the view's translation keys resolve against
/// it, and the compiler will not let a key exist without text in every variant
/// here.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Language {
    #[default]
    En,
    Zh,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::En, Language::Zh];

    /// The name the profile saves this language under.
    pub fn name(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Zh => "zh",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Language::ALL.into_iter().find(|value| value.name() == text)
    }
}

/// Everything the player can adjust about the presentation.
///
/// The three levels — the controllers' buzz, the music and the effects — are
/// `0.0`..=`1.0`, and they are the panel's sliders (see [`super::super::game::settings`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Options {
    pub laser_sweep: LaserSweep,
    /// How hard the controllers buzz. The one level that is felt rather than
    /// heard: every pulse is scaled by it, so zero is a silent hand rather than
    /// a second code path.
    pub haptics: f32,
    /// How loud the background music plays.
    pub music: f32,
    /// How loud the sound effects play.
    pub effects: f32,
    /// The language the game speaks. It is the one option that changes the
    /// interface rather than the room, and it is saved with the rest so a player
    /// only ever picks it once.
    pub language: Language,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            laser_sweep: LaserSweep::default(),
            haptics: 1.0,
            music: 1.0,
            effects: 1.0,
            language: Language::default(),
        }
    }
}

impl Options {
    /// The profile lines for these options.
    pub fn to_text(&self) -> String {
        format!(
            "laser_sweep={}\nhaptics={:.2}\nmusic={:.2}\neffects={:.2}\nlanguage={}\n",
            self.laser_sweep.name(),
            self.haptics,
            self.music,
            self.effects,
            self.language.name(),
        )
    }

    /// Read one saved line into these options. Unknown values are left alone,
    /// so a save from an older build still loads.
    pub fn read(&mut self, key: &str, value: &str) {
        match key {
            "laser_sweep" => {
                self.laser_sweep = LaserSweep::parse(value).unwrap_or(self.laser_sweep)
            }
            "haptics" => self.haptics = level(value).unwrap_or(self.haptics),
            "music" => self.music = level(value).unwrap_or(self.music),
            "effects" => self.effects = level(value).unwrap_or(self.effects),
            "language" => self.language = Language::parse(value).unwrap_or(self.language),
            _ => {}
        }
    }
}

/// One saved level, clamped to `0.0`..=`1.0`.
///
/// A save from before the levels were sliders has `on` / `off` here: those are
/// read as full and silent, so a player who turned a thing off keeps it off.
/// Anything else that is not a number leaves the option where it was.
fn level(text: &str) -> Option<f32> {
    match text {
        "on" => Some(1.0),
        "off" => Some(0.0),
        _ => text.parse::<f32>().ok().map(|value| value.clamp(0.0, 1.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_the_designs_defaults() {
        let options = Options::default();
        assert_eq!(options.laser_sweep, LaserSweep::Standard);
        assert_eq!(options.haptics, 1.0);
        assert_eq!(options.music, 1.0);
        assert_eq!(options.effects, 1.0);
        assert_eq!(options.language, Language::En);
    }

    #[test]
    fn every_setting_survives_a_round_trip_through_text() {
        let options = Options {
            laser_sweep: LaserSweep::Quick,
            haptics: 0.35,
            music: 0.0,
            effects: 0.6,
            language: Language::Zh,
        };
        let mut restored = Options::default();
        for line in options.to_text().lines() {
            let (key, value) = line.split_once('=').expect("key=value");
            restored.read(key, value);
        }
        assert_eq!(restored, options);
    }

    #[test]
    fn an_unknown_value_leaves_the_option_where_it_was() {
        let mut options = Options::default();
        options.read("laser_sweep", "teleport");
        options.read("music", "loud");
        options.read("nonsense", "1");
        assert_eq!(options, Options::default());
    }

    /// The levels were switches before they were sliders, and a player who
    /// turned one off should not have it come back on when the game updates.
    #[test]
    fn an_old_switch_reads_as_a_level() {
        let mut options = Options::default();
        options.read("haptics", "off");
        options.read("music", "on");
        assert_eq!(options.haptics, 0.0);
        assert_eq!(options.music, 1.0);
    }

    #[test]
    fn a_level_out_of_range_is_clamped() {
        let mut options = Options::default();
        options.read("effects", "9");
        options.read("music", "-3");
        assert_eq!(options.effects, 1.0);
        assert_eq!(options.music, 0.0);
    }
}
