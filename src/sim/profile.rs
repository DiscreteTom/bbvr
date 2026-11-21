//! What the player keeps between runs: their settings, their best run, and the
//! leaderboard of the best runs they have finished.
//!
//! The save format is a few `key=value` lines rather than a serialisation
//! crate, so a corrupt or partial file degrades to defaults instead of failing
//! to load, and a human can read and edit it.

use super::ball_types::BallType;
use super::devices::EnabledDevices;
use super::guns::GunType;
use super::options::Options;

/// The key the profile is stored under in the user data directory.
pub const PROFILE_KEY: &str = "profile.txt";

/// How many scores the leaderboard keeps. The best runs the player has finished,
/// high to low, at most this many of them: one board, kept on the machine.
pub const LEADERBOARD_ENTRIES: usize = 10;

/// Arcade finishes required to unlock each non-default ball.
pub const PEBBLE_FINISHES: u32 = 1;
pub const DRIFT_FINISHES: u32 = 2;
pub const DART_FINISHES: u32 = 3;
pub const CANNON_FINISHES: u32 = 5;
/// Arcade finishes required to unlock the laser and scrambler.
pub const LASER_FINISHES: u32 = 1;
pub const SCRAMBLER_FINISHES: u32 = 2;

/// Everything that outlives a run.
#[derive(Clone, PartialEq, Debug)]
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
    /// Finished arcade runs. It drives content unlocks.
    pub arcade_finishes: u32,
    /// Whether the player has broken every block in the title's `BBVR`.
    pub title_cleared: bool,
    pub selected_ball: BallType,
    pub selected_gun: GunType,
    /// Device switches are separate from unlocks: once earned, a device can be
    /// turned off again from the gallery.
    pub laser_enabled: bool,
    pub scrambler_enabled: bool,
    /// How the player has asked the game to present itself.
    pub options: Options,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            best_score: 0,
            best_round_damage: 0,
            leaderboard: Vec::new(),
            arcade_finishes: 0,
            title_cleared: false,
            selected_ball: BallType::Standard,
            selected_gun: GunType::Standard,
            laser_enabled: false,
            scrambler_enabled: false,
            options: Options::default(),
        }
    }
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
        let before = self.arcade_finishes;
        self.arcade_finishes = self.arcade_finishes.saturating_add(1);
        if before < LASER_FINISHES && self.arcade_finishes >= LASER_FINISHES {
            self.laser_enabled = true;
        }
        if before < SCRAMBLER_FINISHES && self.arcade_finishes >= SCRAMBLER_FINISHES {
            self.scrambler_enabled = true;
        }
    }

    pub fn ball_unlocked(&self, ball: BallType) -> bool {
        match ball {
            BallType::Standard => true,
            BallType::Pebble => self.arcade_finishes >= PEBBLE_FINISHES,
            BallType::Drift => self.arcade_finishes >= DRIFT_FINISHES,
            BallType::Dart => self.arcade_finishes >= DART_FINISHES,
            BallType::Cannon => self.arcade_finishes >= CANNON_FINISHES,
            BallType::Draclyn => self.title_cleared,
        }
    }

    pub fn gun_unlocked(&self, gun: GunType) -> bool {
        match gun {
            GunType::Standard => true,
            GunType::Draclyn => self.title_cleared,
        }
    }

    pub fn laser_unlocked(&self) -> bool {
        self.arcade_finishes >= LASER_FINISHES
    }

    pub fn scrambler_unlocked(&self) -> bool {
        self.arcade_finishes >= SCRAMBLER_FINISHES
    }

    pub fn enabled_devices(&self) -> EnabledDevices {
        EnabledDevices {
            laser: self.laser_unlocked() && self.laser_enabled,
            scrambler: self.scrambler_unlocked() && self.scrambler_enabled,
        }
    }

    pub fn select_ball(&mut self, ball: BallType) -> bool {
        if !self.ball_unlocked(ball) {
            return false;
        }
        let changed = self.selected_ball != ball;
        self.selected_ball = ball;
        changed
    }

    pub fn select_gun(&mut self, gun: GunType) -> bool {
        if !self.gun_unlocked(gun) {
            return false;
        }
        let changed = self.selected_gun != gun;
        self.selected_gun = gun;
        changed
    }

    /// The title's last block fell. Returns whether this unlocked new content.
    pub fn unlock_title_content(&mut self) -> bool {
        let newly = !self.title_cleared;
        self.title_cleared = true;
        newly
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
            "best_score={}\nbest_round_damage={}\narcade_finishes={}\ntitle_cleared={}\nselected_ball={}\nselected_gun={}\nlaser_enabled={}\nscrambler_enabled={}\n",
            self.best_score,
            self.best_round_damage,
            self.arcade_finishes,
            self.title_cleared as u8,
            self.selected_ball.name(),
            self.selected_gun.name(),
            self.laser_enabled as u8,
            self.scrambler_enabled as u8,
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
        let mut finishes_seen = false;
        let mut laser_switch_seen = false;
        let mut scrambler_switch_seen = false;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "best_score" => profile.best_score = value.parse().unwrap_or(0),
                "best_round_damage" => profile.best_round_damage = value.parse().unwrap_or(0),
                "arcade_finishes" => {
                    finishes_seen = true;
                    profile.arcade_finishes = value.parse().unwrap_or(0);
                }
                "title_cleared" => profile.title_cleared = value != "0",
                "selected_ball" => {
                    profile.selected_ball =
                        BallType::from_name(value).unwrap_or(profile.selected_ball);
                }
                "selected_gun" => {
                    profile.selected_gun =
                        GunType::from_name(value).unwrap_or(profile.selected_gun);
                }
                "laser_enabled" => {
                    laser_switch_seen = true;
                    profile.laser_enabled = value != "0";
                }
                "scrambler_enabled" => {
                    scrambler_switch_seen = true;
                    profile.scrambler_enabled = value != "0";
                }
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
        if !finishes_seen {
            // A profile from before unlock tracking has one recorded finish per
            // board entry.
            profile.arcade_finishes = profile.leaderboard.len() as u32;
        }
        if !laser_switch_seen && profile.laser_unlocked() {
            profile.laser_enabled = true;
        }
        if !scrambler_switch_seen && profile.scrambler_unlocked() {
            profile.scrambler_enabled = true;
        }
        // A hand-edit can leave the best-run line under the board's own top: the
        // records never read lower than the leaderboard's first entry.
        profile.best_score = profile
            .best_score
            .max(profile.leaderboard.first().copied().unwrap_or(0));
        if !profile.ball_unlocked(profile.selected_ball) {
            profile.selected_ball = BallType::Standard;
        }
        if !profile.gun_unlocked(profile.selected_gun) {
            profile.selected_gun = GunType::Standard;
        }
        profile.laser_enabled &= profile.laser_unlocked();
        profile.scrambler_enabled &= profile.scrambler_unlocked();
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
    fn arcade_finishes_unlock_devices_and_balls_in_order() {
        let mut profile = Profile::new();
        assert!(profile.ball_unlocked(BallType::Standard));
        assert!(!profile.ball_unlocked(BallType::Pebble));
        assert!(!profile.laser_unlocked());
        assert!(!profile.scrambler_unlocked());

        profile.bank(100, 1);
        assert_eq!(profile.arcade_finishes, 1);
        assert!(profile.ball_unlocked(BallType::Pebble));
        assert!(profile.laser_unlocked());
        assert!(profile.laser_enabled);
        assert!(!profile.scrambler_unlocked());

        profile.bank(200, 1);
        assert!(profile.ball_unlocked(BallType::Drift));
        assert!(profile.scrambler_unlocked());
        assert!(profile.scrambler_enabled);

        profile.bank(300, 1);
        assert!(profile.ball_unlocked(BallType::Dart));
        profile.bank(400, 1);
        assert!(!profile.ball_unlocked(BallType::Cannon));
        profile.bank(500, 1);
        assert!(profile.ball_unlocked(BallType::Cannon));
        assert!(!profile.ball_unlocked(BallType::Draclyn));
    }

    #[test]
    fn earned_devices_can_be_switched_off_without_re_enabling_later() {
        let mut profile = Profile::new();
        profile.bank(100, 1);
        profile.laser_enabled = false;

        profile.bank(200, 1);

        assert!(!profile.laser_enabled, "the player's choice stays off");
        assert!(
            profile.scrambler_enabled,
            "the newly earned device comes on"
        );
        assert_eq!(
            profile.enabled_devices(),
            EnabledDevices {
                laser: false,
                scrambler: true,
            }
        );
    }

    #[test]
    fn the_title_unlocks_the_draclyn_ball_and_gun() {
        let mut profile = Profile::new();
        assert!(!profile.ball_unlocked(BallType::Draclyn));
        assert!(!profile.gun_unlocked(GunType::Draclyn));

        assert!(profile.unlock_title_content());

        assert!(profile.ball_unlocked(BallType::Draclyn));
        assert!(profile.gun_unlocked(GunType::Draclyn));
        assert!(!profile.unlock_title_content(), "unlocking is one-time");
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
        profile.unlock_title_content();
        profile.selected_ball = BallType::Draclyn;
        profile.selected_gun = GunType::Draclyn;
        profile.laser_enabled = false;
        profile.options.haptics = 0.25;
        profile.options.music = 0.5;
        profile.options.render_scale = super::super::options::RenderScale::Pct140;
        profile.options.language = super::super::options::Language::Zh;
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

    #[test]
    fn a_profile_from_before_unlocks_uses_its_finished_runs() {
        let profile = Profile::from_text("leaderboard=2400\nleaderboard=1800\nlaser_enabled=0\n");

        assert_eq!(profile.arcade_finishes, 2);
        assert!(profile.ball_unlocked(BallType::Drift));
        assert!(profile.laser_unlocked());
        assert!(profile.scrambler_unlocked());
        assert!(
            !profile.laser_enabled,
            "an explicit switch the player left off remains off"
        );
        assert!(profile.scrambler_enabled);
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
