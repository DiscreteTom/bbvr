//! What the player keeps between runs: coins, the balls they own, and their
//! best run.
//!
//! The save format is a few `key=value` lines rather than a serialisation
//! crate, so a corrupt or partial file degrades to defaults instead of failing
//! to load, and a human can read and edit it.

use super::ball_types::BallType;
use super::options::Options;

/// The key the profile is stored under in the user data directory.
pub const PROFILE_KEY: &str = "profile.txt";

/// Everything that outlives a run.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Profile {
    pub coins: u32,
    pub owned: Vec<BallType>,
    pub equipped: BallType,
    pub best_round: u32,
    pub best_score: u64,
    /// How the player has asked the game to present itself.
    pub options: Options,
}

impl Default for Profile {
    fn default() -> Self {
        Self::new()
    }
}

impl Profile {
    /// A fresh profile: no coins, and the standard ball equipped.
    pub fn new() -> Self {
        Self {
            coins: 0,
            owned: vec![BallType::Standard],
            equipped: BallType::Standard,
            best_round: 0,
            best_score: 0,
            options: Options::default(),
        }
    }

    pub fn owns(&self, ball: BallType) -> bool {
        self.owned.contains(&ball)
    }

    /// What the shop button for `ball` should offer.
    pub fn standing(&self, ball: BallType) -> Standing {
        if self.equipped == ball {
            Standing::Equipped
        } else if self.owns(ball) {
            Standing::Owned
        } else if self.coins >= ball.price() {
            Standing::Affordable
        } else {
            Standing::TooExpensive
        }
    }

    /// Buy `ball` if it is affordable and not already owned.
    pub fn buy(&mut self, ball: BallType) -> bool {
        if self.owns(ball) || self.coins < ball.price() {
            return false;
        }
        self.coins -= ball.price();
        self.owned.push(ball);
        self.equipped = ball;
        true
    }

    /// Equip a ball the player owns.
    pub fn equip(&mut self, ball: BallType) -> bool {
        if !self.owns(ball) {
            return false;
        }
        self.equipped = ball;
        true
    }

    /// Bank a finished run and update the records.
    pub fn bank(&mut self, coins: u32, round: u32, score: u64) {
        self.coins = self.coins.saturating_add(coins);
        self.best_round = self.best_round.max(round);
        self.best_score = self.best_score.max(score);
    }

    pub fn to_text(&self) -> String {
        let owned: Vec<&str> = self
            .owned
            .iter()
            .map(|ball| short_name(*ball))
            .collect();
        let mut text = format!(
            "coins={}\nbest_round={}\nbest_score={}\nequipped={}\nowned={}\n",
            self.coins,
            self.best_round,
            self.best_score,
            short_name(self.equipped),
            owned.join(",")
        );
        text.push_str(&self.options.to_text());
        text
    }

    /// Parse a saved profile. Unknown lines and unknown ball names are ignored,
    /// so an old save still loads after the catalogue changes.
    pub fn from_text(text: &str) -> Self {
        let mut profile = Profile::new();
        let mut owned: Option<Vec<BallType>> = None;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "coins" => profile.coins = value.parse().unwrap_or(0),
                "best_round" => profile.best_round = value.parse().unwrap_or(0),
                "best_score" => profile.best_score = value.parse().unwrap_or(0),
                "equipped" => {
                    if let Some(ball) = parse_ball(value) {
                        profile.equipped = ball;
                    }
                }
                "owned" => {
                    owned = Some(value.split(',').filter_map(|name| parse_ball(name.trim())).collect());
                }
                other => profile.options.read(other, value),
            }
        }
        if let Some(mut list) = owned {
            // The standard ball can never be lost, and a save that owns nothing
            // would leave the player with nothing to fire.
            if !list.contains(&BallType::Standard) {
                list.push(BallType::Standard);
            }
            list.sort();
            list.dedup();
            profile.owned = list;
        }
        if !profile.owns(profile.equipped) {
            profile.equipped = BallType::Standard;
        }
        profile
    }
}

/// How the shop should present one ball.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    Equipped,
    Owned,
    Affordable,
    TooExpensive,
}

fn short_name(ball: BallType) -> &'static str {
    match ball {
        BallType::Standard => "standard",
        BallType::Pebble => "pebble",
        BallType::Cannon => "cannon",
        BallType::Dart => "dart",
        BallType::Drift => "drift",
    }
}

fn parse_ball(name: &str) -> Option<BallType> {
    BallType::ALL.into_iter().find(|ball| short_name(*ball) == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_profile_owns_only_the_standard_ball() {
        let profile = Profile::new();
        assert_eq!(profile.coins, 0);
        assert!(profile.owns(BallType::Standard));
        assert_eq!(profile.equipped, BallType::Standard);
        assert!(!profile.owns(BallType::Cannon));
    }

    #[test]
    fn buying_costs_coins_and_equips() {
        let mut profile = Profile::new();
        profile.coins = BallType::Drift.price() + 5;
        assert!(profile.buy(BallType::Drift));
        assert_eq!(profile.coins, 5);
        assert!(profile.owns(BallType::Drift));
        assert_eq!(profile.equipped, BallType::Drift);
        assert!(!profile.buy(BallType::Drift), "already owned");
    }

    #[test]
    fn buying_without_enough_coins_does_nothing() {
        let mut profile = Profile::new();
        profile.coins = BallType::Cannon.price() - 1;
        assert!(!profile.buy(BallType::Cannon));
        assert_eq!(profile.coins, BallType::Cannon.price() - 1);
        assert!(!profile.owns(BallType::Cannon));
    }

    #[test]
    fn equipping_a_ball_that_is_not_owned_fails() {
        let mut profile = Profile::new();
        assert!(!profile.equip(BallType::Dart));
        assert_eq!(profile.equipped, BallType::Standard);
    }

    #[test]
    fn banking_adds_coins_and_keeps_the_best_run() {
        let mut profile = Profile::new();
        profile.bank(10, 7, 900);
        profile.bank(4, 5, 1400);
        assert_eq!(profile.coins, 14);
        assert_eq!(profile.best_round, 7);
        assert_eq!(profile.best_score, 1400);
    }

    #[test]
    fn a_profile_survives_a_round_trip_through_text() {
        let mut profile = Profile::new();
        profile.coins = 250;
        profile.buy(BallType::Pebble);
        profile.equip(BallType::Standard);
        profile.bank(0, 22, 40_000);
        profile.options.aim_line = super::super::options::AimLine::Short;
        profile.options.room_light = super::super::options::RoomLight::Calm;
        let restored = Profile::from_text(&profile.to_text());
        assert_eq!(restored, profile);
    }

    #[test]
    fn a_corrupt_save_degrades_to_defaults() {
        let restored = Profile::from_text("coins=banana\nwhat even is this\nowned=\n");
        assert_eq!(restored.coins, 0);
        assert!(restored.owns(BallType::Standard));
        assert_eq!(restored.equipped, BallType::Standard);
    }

    #[test]
    fn an_unknown_ball_name_is_ignored_rather_than_fatal() {
        let restored = Profile::from_text("owned=standard,rocket,pebble\nequipped=rocket\n");
        assert!(restored.owns(BallType::Standard));
        assert!(restored.owns(BallType::Pebble));
        assert_eq!(restored.owned.len(), 2);
        assert_eq!(restored.equipped, BallType::Standard);
    }

    #[test]
    fn standing_reports_what_the_shop_button_should_say() {
        let mut profile = Profile::new();
        assert_eq!(profile.standing(BallType::Standard), Standing::Equipped);
        assert_eq!(profile.standing(BallType::Drift), Standing::TooExpensive);
        profile.coins = BallType::Drift.price();
        assert_eq!(profile.standing(BallType::Drift), Standing::Affordable);
        profile.buy(BallType::Drift);
        assert_eq!(profile.standing(BallType::Drift), Standing::Equipped);
        profile.equip(BallType::Standard);
        assert_eq!(profile.standing(BallType::Drift), Standing::Owned);
    }
}
