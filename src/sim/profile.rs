//! What the player keeps between runs: their settings, their best run, and the
//! leaderboard of the best runs they have finished.
//!
//! The save format is a few `key=value` lines rather than a serialisation
//! crate, so a corrupt or partial file degrades to defaults instead of failing
//! to load, and a human can read and edit it.

use super::options::Options;

/// The key the profile is stored under in the user data directory.
pub const PROFILE_KEY: &str = "profile.txt";

/// How many scores the leaderboard keeps. The best runs the player has finished,
/// high to low, at most this many of them: one board, kept on the machine.
pub const LEADERBOARD_ENTRIES: usize = 10;

/// Everything that outlives a run.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Profile {
    /// The best score any run has finished with.
    pub best_score: u64,
    /// The most damage any single round has dealt.
    pub best_round_damage: u32,
    /// The best runs the player has finished, high to low, at most
    /// [`LEADERBOARD_ENTRIES`] of them. It is the machine's own board — there is
    /// no network — and it is what the end-of-run summary and the leaderboard
    /// panel both read.
    pub leaderboard: Vec<u64>,
    /// How the player has asked the game to present itself.
    pub options: Options,
}

impl Profile {
    /// A fresh profile: no records, and the design's default presentation.
    pub fn new() -> Self {
        Self::default()
    }

    /// Bank a finished run: update the records and put it on the leaderboard.
    pub fn bank(&mut self, score: u64, best_round_damage: u32) {
        self.best_score = self.best_score.max(score);
        self.best_round_damage = self.best_round_damage.max(best_round_damage);
        self.record(score);
    }

    /// Put one finished run's score on the leaderboard, keeping only the best
    /// [`LEADERBOARD_ENTRIES`]. The order is settled every time, so a board read
    /// back from a hand-edited file lands sorted too (see [`Self::from_text`]).
    fn record(&mut self, score: u64) {
        self.leaderboard.push(score);
        self.settle();
    }

    /// Sort the board high to low and trim it to [`LEADERBOARD_ENTRIES`].
    fn settle(&mut self) {
        self.leaderboard.sort_unstable_by(|a, b| b.cmp(a));
        self.leaderboard.truncate(LEADERBOARD_ENTRIES);
    }

    pub fn to_text(&self) -> String {
        let mut text = format!(
            "best_score={}\nbest_round_damage={}\n",
            self.best_score, self.best_round_damage
        );
        for score in &self.leaderboard {
            text.push_str(&format!("leaderboard={score}\n"));
        }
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
                "best_round_damage" => profile.best_round_damage = value.parse().unwrap_or(0),
                // One line per score, in the order they were written: settle the
                // whole board below, so a file a human reordered or grew still
                // reads as a sorted, capped list.
                "leaderboard" => {
                    if let Ok(score) = value.parse() {
                        profile.leaderboard.push(score);
                    }
                }
                other => profile.options.read(other, value),
            }
        }
        profile.settle();
        // A hand-edit can leave the best-run line under the board's own top: the
        // records never read lower than the leaderboard's first entry.
        profile.best_score = profile
            .best_score
            .max(profile.leaderboard.first().copied().unwrap_or(0));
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
    fn the_leaderboard_keeps_the_best_runs_sorted() {
        let mut profile = Profile::new();
        for score in [900, 1400, 200, 3300, 1100] {
            profile.bank(score, 1);
        }
        assert_eq!(profile.leaderboard, vec![3300, 1400, 1100, 900, 200]);
    }

    #[test]
    fn the_leaderboard_keeps_only_the_best_entries() {
        let mut profile = Profile::new();
        // Ten runs that all make the board, then one that pushes the worst out.
        for score in 1..=LEADERBOARD_ENTRIES as u64 {
            profile.bank(score, 1);
        }
        profile.bank(999, 1);
        assert_eq!(profile.leaderboard.len(), LEADERBOARD_ENTRIES);
        assert_eq!(profile.leaderboard.first(), Some(&999));
        assert!(
            !profile.leaderboard.contains(&1),
            "the worst run fell off the bottom"
        );
    }

    #[test]
    fn a_profile_survives_a_round_trip_through_text() {
        let mut profile = Profile::new();
        profile.bank(40_000, 31);
        profile.bank(12_000, 4);
        profile.options.laser_sweep = super::super::options::LaserSweep::Quick;
        profile.options.haptics = 0.25;
        profile.options.music = 0.5;
        let restored = Profile::from_text(&profile.to_text());
        assert_eq!(restored, profile);
    }

    #[test]
    fn a_corrupt_save_degrades_to_defaults() {
        let restored =
            Profile::from_text("best_score=banana\nleaderboard=banana\nwhat even is this\n");
        assert_eq!(restored.best_score, 0);
        assert_eq!(restored.best_round_damage, 0);
        assert!(restored.leaderboard.is_empty());
    }

    /// A hand-edited board can arrive out of order or longer than the game
    /// keeps: it is settled on the way in, exactly as `record` settles it.
    #[test]
    fn a_hand_edited_board_is_settled_on_load() {
        let mut text = String::from("leaderboard=100\nleaderboard=900\nleaderboard=400\n");
        for score in 0..(LEADERBOARD_ENTRIES + 3) {
            text.push_str(&format!("leaderboard={}\n", score * 10 + 1));
        }
        let profile = Profile::from_text(&text);
        assert_eq!(profile.leaderboard.len(), LEADERBOARD_ENTRIES);
        assert!(
            profile
                .leaderboard
                .windows(2)
                .all(|pair| pair[0] >= pair[1]),
            "the board is sorted high to low: {:?}",
            profile.leaderboard
        );
        assert_eq!(
            profile.best_score, 900,
            "the record follows the board's top"
        );
    }
}
