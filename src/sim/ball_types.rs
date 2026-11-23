//! The ball catalogue.
//!
//! A ball differs in how big it is, which decides the openings it fits through,
//! how fast it travels, which decides the pace of a round, and how heavy it
//! feels in the gun hand. Damage is the same for all of them, always, so no ball
//! is ever simply better than another.

use super::tuning::CELL;

/// A kind of ball the player can own and fire.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum BallType {
    /// The starting ball.
    Standard,
    /// Tiny, so it threads gaps nothing else can.
    Pebble,
    /// A wide, heavy ball marked like one of the title's BBVR blocks.
    Bb,
    /// Fast, so rounds pass quickly and the flight is hard to follow.
    Dart,
    /// Slow and readable.
    Drift,
    /// The engine's own black ball, said to have something sealed inside.
    Draclyn,
}

impl BallType {
    /// Every ball, in gallery order.
    pub const ALL: [BallType; 6] = [
        BallType::Standard,
        BallType::Pebble,
        BallType::Drift,
        BallType::Dart,
        BallType::Bb,
        BallType::Draclyn,
    ];

    pub fn name(self) -> &'static str {
        match self {
            BallType::Standard => "STANDARD",
            BallType::Pebble => "PEBBLE",
            BallType::Bb => "BB",
            BallType::Dart => "DART",
            BallType::Drift => "DRIFT",
            BallType::Draclyn => "DRACLYN",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|ball| ball.name().eq_ignore_ascii_case(name.trim()))
    }

    /// Diameter in meters.
    pub fn diameter(self) -> f32 {
        match self {
            BallType::Pebble => 0.026,
            BallType::Standard => 0.042,
            BallType::Dart => 0.034,
            BallType::Drift => 0.050,
            BallType::Bb => 0.098,
            BallType::Draclyn => 0.046,
        }
    }

    /// Flight speed in meters per second.
    pub fn speed(self) -> f32 {
        match self {
            BallType::Drift => 1.2,
            BallType::Standard => 1.8,
            BallType::Pebble => 2.0,
            BallType::Bb => 1.6,
            BallType::Dart => 3.0,
            BallType::Draclyn => 2.3,
        }
    }

    /// How heavy the ball feels in the gun hand.
    ///
    /// This is the multiplier on the controller's shot and home pulses, and the
    /// value the gallery calls weight. It never changes damage or flight.
    pub fn weight(self) -> f32 {
        match self {
            BallType::Pebble => 0.55,
            BallType::Dart => 0.70,
            BallType::Draclyn => 0.90,
            BallType::Standard => 1.00,
            BallType::Drift => 1.25,
            BallType::Bb => 1.90,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_bb_ball_is_wider_than_a_cell() {
        assert!(BallType::Bb.needs_wide_openings());
        for ball in BallType::ALL {
            if ball == BallType::Bb {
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
    fn the_catalogue_has_no_duplicates() {
        let mut seen: Vec<BallType> = Vec::new();
        for ball in BallType::ALL {
            assert!(!seen.contains(&ball), "{ball:?} appears twice");
            seen.push(ball);
        }
        assert_eq!(seen.len(), BallType::ALL.len());
    }

    #[test]
    fn every_ball_name_reads_back_to_its_ball() {
        for ball in BallType::ALL {
            assert_eq!(BallType::from_name(ball.name()), Some(ball));
        }
    }

    #[test]
    fn every_ball_has_a_distinct_weight() {
        let mut weights: Vec<u32> = Vec::new();
        for ball in BallType::ALL {
            let weight = (ball.weight() * 100.0).round() as u32;
            assert!(!weights.contains(&weight), "{ball:?} repeats a weight");
            weights.push(weight);
        }
        assert!(
            (BallType::Standard.weight() - 1.0).abs() < 1e-6,
            "the white ball is the neutral weight"
        );
    }

    #[test]
    fn every_ball_has_a_distinct_speed() {
        let mut speeds: Vec<u32> = Vec::new();
        for ball in BallType::ALL {
            let speed = (ball.speed() * 10.0).round() as u32;
            assert!(!speeds.contains(&speed), "{ball:?} repeats a speed");
            speeds.push(speed);
        }
    }
}
