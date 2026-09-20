//! What the player keeps between runs: their settings, and their best run.
//!
//! The save format is a few `key=value` lines rather than a serialisation
//! crate, so a corrupt or partial file degrades to defaults instead of failing
//! to load, and a human can read and edit it.

use super::options::Options;

/// The key the profile is stored under in the user data directory.
pub const PROFILE_KEY: &str = "profile.txt";

/// Everything that outlives a run.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Profile {
    /// The best score any run has finished with.
    pub best_score: u64,
    /// The most damage any single round has dealt.
    pub best_round_damage: u32,
    /// How the player has asked the game to present itself.
    pub options: Options,
}

impl Profile {
    /// A fresh profile: no records, and the design's default presentation.
    pub fn new() -> Self {
        Self::default()
    }

    /// Bank a finished run and update the records.
    pub fn bank(&mut self, score: u64, best_round_damage: u32) {
        self.best_score = self.best_score.max(score);
        self.best_round_damage = self.best_round_damage.max(best_round_damage);
    }

    pub fn to_text(&self) -> String {
        let mut text = format!(
            "best_score={}\nbest_round_damage={}\n",
            self.best_score, self.best_round_damage
        );
        text.push_str(&self.options.to_text());
        text
    }

    /// Parse a saved profile. Unknown lines are ignored, so an old save still
    /// loads after the game changes.
    pub fn from_text(text: &str) -> Self {
        let mut profile = Profile::new();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "best_score" => profile.best_score = value.parse().unwrap_or(0),
                "best_round_damage" => {
                    profile.best_round_damage = value.parse().unwrap_or(0)
                }
                other => profile.options.read(other, value),
            }
        }
        profile
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banking_keeps_the_best_run() {
        let mut profile = Profile::new();
        profile.bank(900, 12);
        profile.bank(1400, 9);
        assert_eq!(profile.best_score, 1400);
        assert_eq!(profile.best_round_damage, 12);
    }

    #[test]
    fn a_profile_survives_a_round_trip_through_text() {
        let mut profile = Profile::new();
        profile.bank(40_000, 31);
        profile.options.aim_line = super::super::options::AimLine::Short;
        profile.options.room_light = super::super::options::RoomLight::Calm;
        let restored = Profile::from_text(&profile.to_text());
        assert_eq!(restored, profile);
    }

    #[test]
    fn a_corrupt_save_degrades_to_defaults() {
        let restored = Profile::from_text("best_score=banana\nwhat even is this\n");
        assert_eq!(restored.best_score, 0);
        assert_eq!(restored.best_round_damage, 0);
    }
}
