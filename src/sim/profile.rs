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

/// The endless-mode round that unlocks the Dart ball.
pub const DART_ENDLESS_ROUNDS: u32 = 50;
/// Before this change Dart unlocked at arcade round 30. Old saves at or past
/// that round keep the ball they already earned.
const LEGACY_DART_ARCADE_ROUNDS: u32 = 30;
/// Arcade finishes required to unlock the laser and scrambler.
pub const LASER_FINISHES: u32 = 1;
pub const SCRAMBLER_FINISHES: u32 = 2;
/// The hidden engine mark opens after this many strikes in the credits.
pub const DRACLYN_CREDITS_CLICKS: u8 = 3;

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
    /// Whether the player has entered an arcade results screen. This is the
    /// Drift ball's unlock moment.
    pub arcade_summary_seen: bool,
    /// The highest round number an arcade run has reached.
    pub best_arcade_round: u32,
    /// The highest round number an endless run has reached.
    pub best_endless_round: u32,
    /// Whether the staged tutorial has been completed.
    pub tutorial_completed: bool,
    /// Whether the player has broken every block in the title's `BBVR`.
    pub title_cleared: bool,
    /// Whether the credits' three-hit engine block has been broken.
    pub draclyn_clicks: u8,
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
            arcade_summary_seen: false,
            best_arcade_round: 0,
            best_endless_round: 0,
            tutorial_completed: false,
            title_cleared: false,
            draclyn_clicks: 0,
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
    ///
    /// Returns every ball whose unlock condition this run completed.
    pub fn bank(&mut self, score: u64, best_round_damage: u32) -> Vec<BallType> {
        let before = self.unlock_state();
        self.best_score = self.best_score.max(score);
        self.best_round_damage = self.best_round_damage.max(best_round_damage);
        self.record(score);
        let finishes_before = self.arcade_finishes;
        self.arcade_finishes = self.arcade_finishes.saturating_add(1);
        if finishes_before < LASER_FINISHES && self.arcade_finishes >= LASER_FINISHES {
            self.laser_enabled = true;
        }
        if finishes_before < SCRAMBLER_FINISHES && self.arcade_finishes >= SCRAMBLER_FINISHES {
            self.scrambler_enabled = true;
        }
        self.newly_unlocked(before)
    }

    pub fn ball_unlocked(&self, ball: BallType) -> bool {
        match ball {
            BallType::Standard => true,
            BallType::Pebble => self.tutorial_completed,
            BallType::Drift => self.arcade_summary_seen,
            BallType::Dart => self.best_endless_round >= DART_ENDLESS_ROUNDS,
            BallType::Bb => self.title_cleared,
            BallType::Draclyn => self.draclyn_clicks >= DRACLYN_CREDITS_CLICKS,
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

    /// Mark the staged tutorial complete and return the ball it unlocked.
    pub fn complete_tutorial(&mut self) -> Vec<BallType> {
        let before = self.unlock_state();
        self.tutorial_completed = true;
        self.newly_unlocked(before)
    }

    /// Record that an arcade run has reached `round`, counting from 1.
    pub fn reach_arcade_round(&mut self, round: u32) -> Vec<BallType> {
        let before = self.unlock_state();
        self.best_arcade_round = self.best_arcade_round.max(round);
        self.newly_unlocked(before)
    }

    /// Record that an endless run has reached `round`, counting from 1.
    pub fn reach_endless_round(&mut self, round: u32) -> Vec<BallType> {
        let before = self.unlock_state();
        self.best_endless_round = self.best_endless_round.max(round);
        self.newly_unlocked(before)
    }

    /// The player has entered an arcade run's results screen. Returns the ball
    /// unlocked by the first visit.
    pub fn enter_arcade_summary(&mut self) -> Vec<BallType> {
        let before = self.unlock_state();
        self.arcade_summary_seen = true;
        self.newly_unlocked(before)
    }

    /// The credits' three-hit engine block fell.
    pub fn unlock_draclyn_credits(&mut self) -> Vec<BallType> {
        let before = self.unlock_state();
        self.draclyn_clicks = DRACLYN_CREDITS_CLICKS;
        self.newly_unlocked(before)
    }

    /// The title's last block fell. Returns the balls this unlocked.
    pub fn unlock_title_content(&mut self) -> Vec<BallType> {
        let before = self.unlock_state();
        self.title_cleared = true;
        self.newly_unlocked(before)
    }

    fn unlock_state(&self) -> [bool; BallType::ALL.len()] {
        BallType::ALL.map(|ball| self.ball_unlocked(ball))
    }

    fn newly_unlocked(&self, before: [bool; BallType::ALL.len()]) -> Vec<BallType> {
        BallType::ALL
            .into_iter()
            .zip(before)
            .filter_map(|(ball, was_unlocked)| {
                (!was_unlocked && self.ball_unlocked(ball)).then_some(ball)
            })
            .collect()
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

    /// Clear every record, unlock and loadout choice while keeping the player's
    /// presentation settings.
    pub fn clear_progress(&mut self) {
        let options = self.options;
        *self = Self::default();
        self.options = options;
    }

    pub fn to_text(&self) -> String {
        let mut text = format!(
            "best_score={}\nbest_round_damage={}\narcade_finishes={}\narcade_summary_seen={}\nbest_arcade_round={}\nbest_endless_round={}\ntutorial_completed={}\ntitle_cleared={}\ndraclyn_clicks={}\nselected_ball={}\nselected_gun={}\nlaser_enabled={}\nscrambler_enabled={}\n",
            self.best_score,
            self.best_round_damage,
            self.arcade_finishes,
            self.arcade_summary_seen as u8,
            self.best_arcade_round,
            self.best_endless_round,
            self.tutorial_completed as u8,
            self.title_cleared as u8,
            self.draclyn_clicks,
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
        let mut arcade_summary_seen = false;
        let mut endless_round_seen = false;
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
                "arcade_summary_seen" => {
                    arcade_summary_seen = true;
                    profile.arcade_summary_seen = value != "0";
                }
                "best_arcade_round" => {
                    profile.best_arcade_round = value.parse().unwrap_or(0);
                }
                "best_endless_round" => {
                    endless_round_seen = true;
                    profile.best_endless_round = value.parse().unwrap_or(0);
                }
                "tutorial_completed" => profile.tutorial_completed = value != "0",
                "title_cleared" => profile.title_cleared = value != "0",
                "draclyn_clicks" => {
                    profile.draclyn_clicks =
                        value.parse::<u8>().unwrap_or(0).min(DRACLYN_CREDITS_CLICKS);
                }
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
        if !arcade_summary_seen && profile.arcade_finishes > 0 {
            // Every arcade finish in older saves reached the results screen.
            profile.arcade_summary_seen = true;
        }
        if !endless_round_seen && profile.best_arcade_round >= LEGACY_DART_ARCADE_ROUNDS {
            // Dart was previously earned at arcade round 30. Keep the unlock for
            // profiles written before endless-round tracking existed.
            profile.best_endless_round = DART_ENDLESS_ROUNDS;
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
mod unlock_tests;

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
        profile.complete_tutorial();
        profile.reach_endless_round(DART_ENDLESS_ROUNDS);
        profile.unlock_title_content();
        profile.unlock_draclyn_credits();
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
    fn clearing_progress_keeps_the_presentation_settings() {
        let mut profile = Profile::new();
        profile.bank(900, 12);
        profile.complete_tutorial();
        profile.options.music = 0.3;
        profile.options.language = super::super::options::Language::Zh;

        profile.clear_progress();

        assert_eq!(profile.best_score, 0);
        assert!(profile.leaderboard.is_empty());
        assert_eq!(profile.arcade_finishes, 0);
        assert!(!profile.ball_unlocked(BallType::Pebble));
        assert_eq!(profile.selected_ball, BallType::Standard);
        assert_eq!(profile.options.music, 0.3);
        assert_eq!(
            profile.options.language,
            super::super::options::Language::Zh
        );
    }

    #[test]
    fn a_profile_from_before_unlocks_uses_its_finished_runs() {
        let profile = Profile::from_text("leaderboard=2400\nleaderboard=1800\nlaser_enabled=0\n");

        assert_eq!(profile.arcade_finishes, 2);
        assert!(
            profile.arcade_summary_seen,
            "an older finished arcade run reached a results screen"
        );
        assert!(profile.ball_unlocked(BallType::Drift));
        assert!(
            !profile.ball_unlocked(BallType::Pebble),
            "an arcade finish is not a tutorial completion"
        );
        assert!(profile.laser_unlocked());
        assert!(profile.scrambler_unlocked());
        assert!(
            !profile.laser_enabled,
            "an explicit switch the player left off remains off"
        );
        assert!(profile.scrambler_enabled);
    }

    #[test]
    fn a_legacy_arcade_dart_unlock_survives_but_new_arcade_progress_does_not() {
        let legacy =
            Profile::from_text("best_arcade_round=30\nselected_ball=DART\nlaser_enabled=0\n");
        assert_eq!(legacy.best_endless_round, DART_ENDLESS_ROUNDS);
        assert!(
            legacy.ball_unlocked(BallType::Dart),
            "a Dart earned at the old arcade milestone stays earned"
        );
        assert_eq!(legacy.selected_ball, BallType::Dart);

        let current =
            Profile::from_text("best_arcade_round=50\nbest_endless_round=0\nselected_ball=DART\n");
        assert!(
            !current.ball_unlocked(BallType::Dart),
            "an explicit endless record means arcade rounds no longer count"
        );
        assert_eq!(current.selected_ball, BallType::Standard);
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
