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
    Ru,
    Es,
    Pt,
    Ja,
    Ko,
    De,
    It,
}

impl Language {
    pub const ALL: [Language; 9] = [
        Language::En,
        Language::Zh,
        Language::Ru,
        Language::Es,
        Language::Pt,
        Language::Ja,
        Language::Ko,
        Language::De,
        Language::It,
    ];

    /// The name the profile saves this language under.
    pub fn name(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Zh => "zh",
            Language::Ru => "ru",
            Language::Es => "es",
            Language::Pt => "pt",
            Language::Ja => "ja",
            Language::Ko => "ko",
            Language::De => "de",
            Language::It => "it",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Language::ALL.into_iter().find(|value| value.name() == text)
    }
}

/// The per-eye rendering scale, as a percentage of the OpenXR runtime's
/// recommendation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RenderScale {
    Pct100,
    Pct110,
    Pct120,
    Pct130,
    Pct140,
    Pct150,
}

impl Default for RenderScale {
    fn default() -> Self {
        #[cfg(feature = "steam-frame")]
        {
            return Self::Pct130;
        }
        #[cfg(all(feature = "pico-defaults", not(feature = "steam-frame")))]
        {
            return Self::Pct150;
        }
        #[cfg(not(any(feature = "pico-defaults", feature = "steam-frame")))]
        {
            Self::Pct120
        }
    }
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

/// Steam Frame's runtime foveation strength.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Foveation {
    #[default]
    Disabled,
    Low,
    Medium,
    High,
}

impl Foveation {
    pub const ALL: [Foveation; 4] = [
        Foveation::Disabled,
        Foveation::Low,
        Foveation::Medium,
        Foveation::High,
    ];

    pub const fn enabled(self) -> bool {
        !matches!(self, Foveation::Disabled)
    }

    /// The name the profile saves this choice under.
    pub const fn name(self) -> &'static str {
        match self {
            Foveation::Disabled => "off",
            Foveation::Low => "low",
            Foveation::Medium => "medium",
            Foveation::High => "high",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "off" | "disabled" => Some(Foveation::Disabled),
            "low" => Some(Foveation::Low),
            // `on` is the value written by the first runtime-toggle build.
            "on" | "medium" => Some(Foveation::Medium),
            "high" => Some(Foveation::High),
            _ => None,
        }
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
    pub xr_render_scale: RenderScale,
    /// The Steam Frame eye-tracked foveation level.
    /// Other targets keep the setting hidden and leave foveation disabled.
    pub foveation: Foveation,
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
            xr_render_scale: RenderScale::default(),
            foveation: Foveation::default(),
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
            "haptics={:.2}\nxr_render_scale={}\nfoveation={}\nmusic={:.2}\neffects={:.2}\nlanguage={}\n",
            self.haptics,
            self.xr_render_scale.percent(),
            self.foveation.name(),
            self.music,
            self.effects,
            self.language.name(),
        )
    }

    /// Read one saved line into these options. Unknown values are left alone.
    pub fn read(&mut self, key: &str, value: &str) {
        match key {
            "haptics" => self.haptics = level(value).unwrap_or(self.haptics),
            "xr_render_scale" => {
                self.xr_render_scale = RenderScale::parse(value).unwrap_or(self.xr_render_scale)
            }
            "foveation" => {
                self.foveation = Foveation::parse(value).unwrap_or(self.foveation);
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
        assert_eq!(options.xr_render_scale, RenderScale::default());
        assert_eq!(options.foveation, Foveation::Disabled);
        assert_eq!(options.music, 1.0);
        assert_eq!(options.effects, 1.0);
        assert_eq!(options.language, Language::En);
    }

    #[cfg(feature = "steam-frame")]
    #[test]
    fn steam_frame_defaults_to_130_percent() {
        assert_eq!(RenderScale::default(), RenderScale::Pct130);
    }

    #[cfg(all(feature = "pico-defaults", not(feature = "steam-frame")))]
    #[test]
    fn pico_defaults_to_150_percent() {
        assert_eq!(RenderScale::default(), RenderScale::Pct150);
    }

    #[cfg(not(any(feature = "pico-defaults", feature = "steam-frame")))]
    #[test]
    fn desktop_and_web_default_to_120_percent() {
        assert_eq!(RenderScale::default(), RenderScale::Pct120);
    }

    #[test]
    fn every_setting_survives_a_round_trip_through_text() {
        let options = Options {
            haptics: 0.35,
            xr_render_scale: RenderScale::Pct140,
            foveation: Foveation::High,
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
    fn every_language_survives_a_profile_round_trip() {
        for language in Language::ALL {
            let options = Options {
                language,
                ..Options::default()
            };
            let mut restored = Options::default();
            for line in options.to_text().lines() {
                let (key, value) = line.split_once('=').expect("key=value");
                restored.read(key, value);
            }
            assert_eq!(restored.language, language);
        }
    }

    /// A key the game does not have is left alone rather than read into
    /// something else.
    #[test]
    fn an_unknown_value_leaves_the_option_where_it_was() {
        let mut options = Options::default();
        options.read("laser_sweep", "quick");
        options.read("music", "loud");
        options.read("xr_render_scale", "123");
        options.read("foveation", "sometimes");
        options.read("nonsense", "1");
        assert_eq!(options, Options::default());
    }

    #[test]
    fn xr_render_scale_only_accepts_the_offered_tiers() {
        let mut options = Options::default();
        options.read("xr_render_scale", "140");
        assert_eq!(options.xr_render_scale, RenderScale::Pct140);
        options.read("xr_render_scale", "150");
        assert_eq!(options.xr_render_scale, RenderScale::Pct150);
        options.read("xr_render_scale", "151");
        assert_eq!(
            options.xr_render_scale,
            RenderScale::Pct150,
            "an unknown tier leaves the last valid choice alone"
        );
    }

    #[test]
    fn removed_legacy_encodings_are_not_interpreted() {
        let mut options = Options::default();
        options.read("render_scale", "150");
        options.read("haptics", "off");
        options.read("music", "on");
        assert_eq!(options.xr_render_scale, RenderScale::default());
        assert_eq!(options.haptics, 1.0);
        assert_eq!(options.music, 1.0);
    }

    #[test]
    fn an_old_profile_without_foveation_stays_disabled() {
        let mut options = Options::default();
        options.read("xr_render_scale", "130");
        assert_eq!(options.foveation, Foveation::Disabled);
    }

    #[test]
    fn the_previous_on_switch_migrates_to_medium() {
        let mut options = Options::default();
        options.read("foveation", "on");
        assert_eq!(options.foveation, Foveation::Medium);
    }

    #[test]
    fn every_foveation_level_round_trips() {
        for level in Foveation::ALL {
            let mut options = Options::default();
            options.read("foveation", level.name());
            assert_eq!(options.foveation, level);
        }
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
            xr_render_scale: RenderScale::Pct150,
            foveation: Foveation::High,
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
