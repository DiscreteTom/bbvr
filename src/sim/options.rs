//! The adjustments the player can make to how the game presents itself.
//!
//! None of these touch the rules: they change how hard the controllers buzz and
//! how loud the music and the effects are. They live here, as plain data, so the
//! profile can save them and so the view reads them in exactly one place.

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

/// The per-eye rendering scale, as a percentage of the OpenXR runtime's
/// recommendation.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RenderScale {
    Pct100,
    Pct110,
    #[default]
    Pct120,
    Pct130,
    Pct140,
    Pct150,
}

impl RenderScale {
    pub const ALL: [RenderScale; 6] = [
        RenderScale::Pct100,
        RenderScale::Pct110,
        RenderScale::Pct120,
        RenderScale::Pct130,
        RenderScale::Pct140,
        RenderScale::Pct150,
    ];

    pub const fn percent(self) -> u16 {
        match self {
            RenderScale::Pct100 => 100,
            RenderScale::Pct110 => 110,
            RenderScale::Pct120 => 120,
            RenderScale::Pct130 => 130,
            RenderScale::Pct140 => 140,
            RenderScale::Pct150 => 150,
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        let percent = text.parse::<u16>().ok()?;
        Self::ALL
            .into_iter()
            .find(|scale| scale.percent() == percent)
    }
}

/// Draclyn's scene anti-aliasing modes, exposed in the Pico and Steam Frame
/// builds so the player can compare their quality and cost in the game itself.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AntiAliasingMode {
    #[default]
    Off,
    Msaa2,
    Msaa4,
    Msaa8,
    Fxaa,
    Smaa,
    Taa,
}

impl AntiAliasingMode {
    pub const ALL: [AntiAliasingMode; 7] = [
        AntiAliasingMode::Off,
        AntiAliasingMode::Msaa2,
        AntiAliasingMode::Msaa4,
        AntiAliasingMode::Msaa8,
        AntiAliasingMode::Fxaa,
        AntiAliasingMode::Smaa,
        AntiAliasingMode::Taa,
    ];

    /// The profile value saved for this mode.
    pub fn name(self) -> &'static str {
        match self {
            AntiAliasingMode::Off => "off",
            AntiAliasingMode::Msaa2 => "msaa2",
            AntiAliasingMode::Msaa4 => "msaa4",
            AntiAliasingMode::Msaa8 => "msaa8",
            AntiAliasingMode::Fxaa => "fxaa",
            AntiAliasingMode::Smaa => "smaa",
            AntiAliasingMode::Taa => "taa",
        }
    }

    /// The compact label under the settings cube.
    pub fn label(self) -> &'static str {
        match self {
            AntiAliasingMode::Off => "OFF",
            AntiAliasingMode::Msaa2 => "2X",
            AntiAliasingMode::Msaa4 => "4X",
            AntiAliasingMode::Msaa8 => "8X",
            AntiAliasingMode::Fxaa => "FXAA",
            AntiAliasingMode::Smaa => "SMAA",
            AntiAliasingMode::Taa => "TAA",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.name() == text)
    }
}

/// Everything the player can adjust about the presentation.
///
/// The three levels — the controllers' buzz, the music and the effects — are
/// `0.0`..=`1.0`, and they are the panel's sliders (see [`super::super::game::settings`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Options {
    /// How hard the controllers buzz. The one level that is felt rather than
    /// heard: every pulse is scaled by it, so zero is a silent hand rather than
    /// a second code path.
    pub haptics: f32,
    /// The eye-buffer scale the player wants the headset renderer to use.
    pub render_scale: RenderScale,
    /// The Draclyn scene anti-aliasing mode. The Pico and Steam Frame panels
    /// expose it; the other builds still keep it in the shared profile.
    pub anti_aliasing: AntiAliasingMode,
    /// How loud the background music plays.
    pub music: f32,
    /// How loud the sound effects play.
    pub effects: f32,
    /// The language the game speaks. It is the one option that changes the
    /// interface rather than the container, and it is saved with the rest so a player
    /// only ever picks it once.
    pub language: Language,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            haptics: 1.0,
            render_scale: RenderScale::default(),
            anti_aliasing: AntiAliasingMode::default(),
            music: 1.0,
            effects: 1.0,
            language: Language::default(),
        }
    }
}

impl Options {
    /// Restore every presentation control to its design default while keeping
    /// the language the player is already reading.
    pub fn reset_presentation(self) -> Self {
        Self {
            language: self.language,
            ..Self::default()
        }
    }

    /// The profile lines for these options.
    pub fn to_text(&self) -> String {
        format!(
            "haptics={:.2}\nrender_scale={}\nanti_aliasing={}\nmusic={:.2}\neffects={:.2}\nlanguage={}\n",
            self.haptics,
            self.render_scale.percent(),
            self.anti_aliasing.name(),
            self.music,
            self.effects,
            self.language.name(),
        )
    }

    /// Read one saved line into these options. Unknown values are left alone.
    pub fn read(&mut self, key: &str, value: &str) {
        match key {
            "haptics" => self.haptics = level(value).unwrap_or(self.haptics),
            "render_scale" => {
                self.render_scale = RenderScale::parse(value).unwrap_or(self.render_scale)
            }
            "anti_aliasing" => {
                self.anti_aliasing = AntiAliasingMode::parse(value).unwrap_or(self.anti_aliasing)
            }
            "music" => self.music = level(value).unwrap_or(self.music),
            "effects" => self.effects = level(value).unwrap_or(self.effects),
            "language" => self.language = Language::parse(value).unwrap_or(self.language),
            _ => {}
        }
    }
}

/// One saved level, clamped to `0.0`..=`1.0`.
///
/// A value that is not a number leaves the option where it was.
fn level(text: &str) -> Option<f32> {
    text.parse::<f32>().ok().map(|value| value.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_the_designs_defaults() {
        let options = Options::default();
        assert_eq!(options.haptics, 1.0);
        assert_eq!(options.render_scale, RenderScale::Pct120);
        assert_eq!(options.anti_aliasing, AntiAliasingMode::Off);
        assert_eq!(options.music, 1.0);
        assert_eq!(options.effects, 1.0);
        assert_eq!(options.language, Language::En);
    }

    #[test]
    fn every_setting_survives_a_round_trip_through_text() {
        let options = Options {
            haptics: 0.35,
            render_scale: RenderScale::Pct140,
            anti_aliasing: AntiAliasingMode::Smaa,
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

    /// A key the game does not have is left alone rather than read into
    /// something else.
    #[test]
    fn an_unknown_value_leaves_the_option_where_it_was() {
        let mut options = Options::default();
        options.read("laser_sweep", "quick");
        options.read("music", "loud");
        options.read("render_scale", "123");
        options.read("anti_aliasing", "dlss");
        options.read("nonsense", "1");
        assert_eq!(options, Options::default());
    }

    #[test]
    fn render_scale_only_accepts_the_offered_tiers() {
        let mut options = Options::default();
        options.read("render_scale", "140");
        assert_eq!(options.render_scale, RenderScale::Pct140);
        options.read("render_scale", "150");
        assert_eq!(options.render_scale, RenderScale::Pct150);
        options.read("render_scale", "151");
        assert_eq!(
            options.render_scale,
            RenderScale::Pct150,
            "an unknown tier leaves the last valid choice alone"
        );
    }

    #[test]
    fn removed_legacy_encodings_are_not_interpreted() {
        let mut options = Options::default();
        options.read("render_scale", "125");
        options.read("haptics", "off");
        options.read("music", "on");
        assert_eq!(options.render_scale, RenderScale::Pct120);
        assert_eq!(options.haptics, 1.0);
        assert_eq!(options.music, 1.0);
    }

    #[test]
    fn anti_aliasing_only_accepts_the_offered_engine_modes() {
        let mut options = Options::default();
        options.read("anti_aliasing", "taa");
        assert_eq!(options.anti_aliasing, AntiAliasingMode::Taa);
        options.read("anti_aliasing", "msaa16");
        assert_eq!(
            options.anti_aliasing,
            AntiAliasingMode::Taa,
            "an unknown mode leaves the last valid choice alone"
        );
    }

    #[test]
    fn a_level_out_of_range_is_clamped() {
        let mut options = Options::default();
        options.read("effects", "9");
        options.read("music", "-3");
        assert_eq!(options.effects, 1.0);
        assert_eq!(options.music, 0.0);
    }

    #[test]
    fn resetting_presentation_keeps_the_chosen_language() {
        let options = Options {
            haptics: 0.2,
            render_scale: RenderScale::Pct150,
            anti_aliasing: AntiAliasingMode::Taa,
            music: 0.3,
            effects: 0.4,
            language: Language::Zh,
        };

        let reset = options.reset_presentation();

        assert_eq!(
            reset,
            Options {
                language: Language::Zh,
                ..Options::default()
            }
        );
    }
}
