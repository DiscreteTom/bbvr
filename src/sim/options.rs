//! The adjustments the player can make to how the game presents itself.
//!
//! None of these touch the rules: they change what the aim line shows, how
//! thick and bright it is, how long a laser's beam takes to sweep, and how much
//! the room's lighting moves. They live here, as plain data, so the profile can
//! save them and so the view reads them in exactly one place.

/// How much of the shot the aim line predicts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AimLine {
    /// The default: the line reflects off the cube, inside and out, up to its
    /// reflection budget, and stops at the first block it touches.
    #[default]
    Reflected,
    /// A short fixed-length ray with no reflections, for a player who wants the
    /// line to be a pointer rather than a prediction.
    Short,
}

impl AimLine {
    pub const ALL: [AimLine; 2] = [AimLine::Reflected, AimLine::Short];

    /// How far the line is drawn, and how many surfaces it may bounce off.
    pub fn reach(self, reflected_length: f32, short_length: f32, reflections: u32) -> (f32, u32) {
        match self {
            AimLine::Reflected => (reflected_length, reflections),
            AimLine::Short => (short_length, 0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            AimLine::Reflected => "reflected",
            AimLine::Short => "short",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        AimLine::ALL.into_iter().find(|value| value.name() == text)
    }
}

/// How thick the aim line is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AimWidth {
    Thin,
    #[default]
    Standard,
    Thick,
}

impl AimWidth {
    pub const ALL: [AimWidth; 3] = [AimWidth::Thin, AimWidth::Standard, AimWidth::Thick];

    /// Radius of the drawn line, in meters.
    pub fn radius(self) -> f32 {
        match self {
            AimWidth::Thin => 0.004,
            AimWidth::Standard => 0.007,
            AimWidth::Thick => 0.013,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            AimWidth::Thin => "thin",
            AimWidth::Standard => "standard",
            AimWidth::Thick => "thick",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        AimWidth::ALL.into_iter().find(|value| value.name() == text)
    }
}

/// How bright the aim line is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum AimBrightness {
    Dim,
    #[default]
    Standard,
    Bright,
}

impl AimBrightness {
    pub const ALL: [AimBrightness; 3] = [
        AimBrightness::Dim,
        AimBrightness::Standard,
        AimBrightness::Bright,
    ];

    /// Multiplier on the line's colour, so a dim line stops competing with the
    /// field and a bright one survives a washed-out display.
    pub fn scale(self) -> f32 {
        match self {
            AimBrightness::Dim => 0.45,
            AimBrightness::Standard => 1.0,
            AimBrightness::Bright => 1.7,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            AimBrightness::Dim => "dim",
            AimBrightness::Standard => "standard",
            AimBrightness::Bright => "bright",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        AimBrightness::ALL
            .into_iter()
            .find(|value| value.name() == text)
    }
}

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

/// How much the lighting moves when a laser fires or a block is struck.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RoomLight {
    #[default]
    Full,
    /// The peaks are kept, but small: the cube still reports the hit without
    /// flaring.
    Calm,
}

impl RoomLight {
    pub const ALL: [RoomLight; 2] = [RoomLight::Full, RoomLight::Calm];

    /// Multiplier on every flash of light the game adds to the scene.
    pub fn scale(self) -> f32 {
        match self {
            RoomLight::Full => 1.0,
            RoomLight::Calm => 0.2,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RoomLight::Full => "full",
            RoomLight::Calm => "calm",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        RoomLight::ALL
            .into_iter()
            .find(|value| value.name() == text)
    }
}

/// Whether the controllers buzz.
///
/// The one option that is felt rather than seen: every impact, the shot itself
/// and the ball's return can be read with the hands instead of the eyes. Some
/// players want that and some very much do not, so it is a switch of its own.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Haptics {
    /// The controllers buzz with the game.
    #[default]
    On,
    /// Silent hands: every buzz is dropped before it reaches a controller.
    Off,
}

impl Haptics {
    pub const ALL: [Haptics; 2] = [Haptics::On, Haptics::Off];

    /// The strength every pulse is scaled by: full when the buzz is on, and
    /// nothing when it is off.
    pub fn scale(self) -> f32 {
        match self {
            Haptics::On => 1.0,
            Haptics::Off => 0.0,
        }
    }

    /// Whether a pulse can be felt at all.
    pub fn on(self) -> bool {
        self.scale() > 0.0
    }

    pub fn name(self) -> &'static str {
        match self {
            Haptics::On => "on",
            Haptics::Off => "off",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Haptics::ALL.into_iter().find(|value| value.name() == text)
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
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Options {
    pub aim_line: AimLine,
    pub aim_width: AimWidth,
    pub aim_brightness: AimBrightness,
    pub laser_sweep: LaserSweep,
    pub room_light: RoomLight,
    /// Whether the controllers buzz (see [`Haptics`]). It is felt rather than
    /// seen, and it is saved with the rest so a player only ever picks it once.
    pub haptics: Haptics,
    /// The language the game speaks. It is the one option that changes the
    /// interface rather than the room, and it is saved with the rest so a player
    /// only ever picks it once.
    pub language: Language,
}

impl Options {
    /// The profile lines for these options.
    pub fn to_text(&self) -> String {
        format!(
            "aim_line={}\naim_width={}\naim_brightness={}\nlaser_sweep={}\nroom_light={}\nhaptics={}\nlanguage={}\n",
            self.aim_line.name(),
            self.aim_width.name(),
            self.aim_brightness.name(),
            self.laser_sweep.name(),
            self.room_light.name(),
            self.haptics.name(),
            self.language.name(),
        )
    }

    /// Read one saved line into these options. Unknown values are left alone,
    /// so a save from an older build still loads.
    pub fn read(&mut self, key: &str, value: &str) {
        match key {
            "aim_line" => self.aim_line = AimLine::parse(value).unwrap_or(self.aim_line),
            "aim_width" => self.aim_width = AimWidth::parse(value).unwrap_or(self.aim_width),
            "aim_brightness" => {
                self.aim_brightness = AimBrightness::parse(value).unwrap_or(self.aim_brightness)
            }
            "laser_sweep" => {
                self.laser_sweep = LaserSweep::parse(value).unwrap_or(self.laser_sweep)
            }
            "room_light" => self.room_light = RoomLight::parse(value).unwrap_or(self.room_light),
            "haptics" => self.haptics = Haptics::parse(value).unwrap_or(self.haptics),
            "language" => self.language = Language::parse(value).unwrap_or(self.language),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_the_designs_defaults() {
        let options = Options::default();
        assert_eq!(options.aim_line, AimLine::Reflected);
        assert_eq!(options.aim_width, AimWidth::Standard);
        assert_eq!(options.aim_brightness, AimBrightness::Standard);
        assert_eq!(options.laser_sweep, LaserSweep::Standard);
        assert_eq!(options.room_light, RoomLight::Full);
        assert_eq!(options.haptics, Haptics::On);
        assert_eq!(options.language, Language::En);
    }

    #[test]
    fn the_short_ray_shows_no_reflections() {
        let (reach, reflections) = AimLine::Short.reach(40.0, 3.0, 4);
        assert_eq!(reflections, 0, "the hardcore ray predicts nothing");
        assert_eq!(reach, 3.0);
    }

    #[test]
    fn every_setting_survives_a_round_trip_through_text() {
        let options = Options {
            aim_line: AimLine::Short,
            aim_width: AimWidth::Thick,
            aim_brightness: AimBrightness::Dim,
            laser_sweep: LaserSweep::Quick,
            room_light: RoomLight::Calm,
            haptics: Haptics::Off,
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
        options.read("aim_line", "teleport");
        options.read("nonsense", "1");
        assert_eq!(options, Options::default());
    }

    #[test]
    fn haptics_off_turns_every_pulse_down_to_nothing() {
        assert_eq!(Haptics::On.scale(), 1.0);
        assert!(Haptics::On.on());
        assert_eq!(Haptics::Off.scale(), 0.0);
        assert!(!Haptics::Off.on(), "a silent hand is not a buzzing one");
    }
}
