//! The ball catalogue.
//!
//! A ball differs from another in exactly two ways that matter: how big it is,
//! which decides the openings it fits through, and how fast it travels, which
//! decides the pace of a round. Damage is the same for all of them, always, so
//! no ball is ever simply better than another.

use super::tuning::CELL;

/// A kind of ball the player can own and fire.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum BallType {
    /// The starting ball.
    Standard,
    /// Tiny, so it threads gaps nothing else can.
    Pebble,
    /// Large enough that a single-cell gap is a wall to it.
    Cannon,
    /// Fast, so rounds pass quickly and the flight is hard to follow.
    Dart,
    /// Slow and readable.
    Drift,
}

impl BallType {
    /// Every ball, in shop order.
    pub const ALL: [BallType; 5] = [
        BallType::Standard,
        BallType::Pebble,
        BallType::Drift,
        BallType::Dart,
        BallType::Cannon,
    ];

    pub fn name(self) -> &'static str {
        match self {
            BallType::Standard => "STANDARD",
            BallType::Pebble => "PEBBLE",
            BallType::Cannon => "CANNON",
            BallType::Dart => "DART",
            BallType::Drift => "DRIFT",
        }
    }

    /// Diameter in meters.
    pub fn diameter(self) -> f32 {
        match self {
            BallType::Pebble => 0.11,
            BallType::Standard => 0.18,
            BallType::Dart => 0.15,
            BallType::Drift => 0.22,
            BallType::Cannon => 0.34,
        }
    }

    /// Flight speed in meters per second.
    pub fn speed(self) -> f32 {
        match self {
            BallType::Drift => 7.0,
            BallType::Standard => 12.0,
            BallType::Pebble => 12.0,
            BallType::Cannon => 11.0,
            BallType::Dart => 20.0,
        }
    }

    /// What it costs in the shop. Zero is owned from the start.
    pub fn price(self) -> u32 {
        match self {
            BallType::Standard => 0,
            BallType::Drift => 30,
            BallType::Pebble => 45,
            BallType::Dart => 70,
            BallType::Cannon => 120,
        }
    }

    /// One line for the shop.
    pub fn blurb(self) -> &'static str {
        match self {
            BallType::Standard => "18 CM - 12 M/S - THE ONE YOU START WITH",
            BallType::Pebble => "11 CM - FITS THROUGH ANY GAP",
            BallType::Drift => "22 CM - 7 M/S - SLOW, AND EASY TO WATCH",
            BallType::Dart => "15 CM - 20 M/S - ROUNDS FLY PAST",
            BallType::Cannon => "34 CM - NEEDS AN OPENING TWO CELLS WIDE",
        }
    }

    /// Whether a ball this size has to care about the width of an opening.
    ///
    /// Anything that fits inside one cell fits through every opening the grid
    /// can present, so the clearance test is skipped entirely for those.
    pub fn needs_wide_openings(self) -> bool {
        self.diameter() > CELL
    }
}

impl Default for BallType {
    fn default() -> Self {
        BallType::Standard
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_cannon_is_wider_than_a_cell() {
        assert!(BallType::Cannon.needs_wide_openings());
        for ball in BallType::ALL {
            if ball == BallType::Cannon {
                continue;
            }
            assert!(
                !ball.needs_wide_openings(),
                "{ball:?} is {} m wide, which does not fit a {CELL} m cell",
                ball.diameter()
            );
        }
    }

    #[test]
    fn the_starting_ball_is_free_and_everything_else_costs() {
        assert_eq!(BallType::Standard.price(), 0);
        for ball in BallType::ALL {
            if ball != BallType::Standard {
                assert!(ball.price() > 0, "{ball:?} is free");
            }
        }
    }

    #[test]
    fn the_catalogue_has_no_duplicates() {
        let mut seen: Vec<BallType> = Vec::new();
        for ball in BallType::ALL {
            assert!(!seen.contains(&ball), "{ball:?} appears twice");
            seen.push(ball);
        }
        assert_eq!(seen.len(), BallType::ALL.len());
    }
}
