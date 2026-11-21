//! A ball in flight, as the rules see it.
//!
//! The ball's motion and every one of its collisions belong to the physics
//! engine: the cube's own space is the physics world's space, and the game reads
//! a pose back out of it each frame. What stays here is everything the rules
//! decide about a ball — which leg of its journey it is on and how fast it
//! flies — plus the mirror of the reported pose that those rules read.
//!
//! A ball's journey has three legs. It leaves the muzzle outside the cube and
//! flies at the window; it bounces around inside, off the blocks and the five
//! closed faces; and then it finds the window again, leaves, and flies home to
//! the gun.

use glam::Vec3;

use super::ball_types::BallType;
use super::face::Face;
use super::grid::{cell_at, Field};
use super::tuning::*;

/// Which leg of its journey a ball is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Out of the gun and on its way to the window. The closed faces bounce it
    /// off the outside just as they bounce it off the inside.
    Approach,
    /// Inside the cube, bouncing off the five closed faces and the blocks.
    Inside,
    /// Through the window and on its way home to the gun.
    Home,
}

/// A ball in flight.
#[derive(Clone, Debug)]
pub struct Ball {
    /// The simulation's own handle for this ball. The game keeps one physics
    /// entity per id, so a list that reorders never loses one.
    pub id: u32,
    /// Where the physics world last reported the ball, in the cube's own space.
    pub pos: Vec3,
    /// The direction it is travelling, in the cube's own space.
    pub dir: Vec3,
    /// The direction this ball was travelling when it entered the cube.
    ///
    /// A scrambler scatters the ball around this line, so a shot that came in
    /// through the +X face keeps a share of that +X-ward travel however the
    /// scramble turns it.
    pub entry: Vec3,
    pub speed: f32,
    /// Diameter in meters. Decides which openings the ball fits through.
    pub diameter: f32,
    /// The catalogue entry this ball is using.
    pub ball_type: BallType,
    /// Which leg of the journey this ball is on.
    pub phase: Phase,
    /// The scrambler this ball last crossed, and the clear run it owes it.
    /// See [`SCATTER_LOCK_CELLS`].
    pub scatter: ScatterLock,
}

/// The clear run a ball is owed by the scrambler that has just sent it
/// somewhere new: where that scrambler stands, and how much of the run is left.
///
/// A scramble is a turn, not a hold: a ball thrown off by a scrambler is thrown
/// off once, and the scrambler leaves it alone until it has flown clear of it.
/// See [`SCATTER_LOCK_CELLS`] for the length of the run and what it is for.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ScatterLock {
    /// The cell of the scrambler that sent the ball somewhere new.
    pub cell: (i32, i32, i32),
    /// Seconds of clear run left. Zero when the ball owes nobody anything.
    pub secs: f32,
}

impl ScatterLock {
    /// Whether the scrambler standing in `cell` has to leave this ball alone.
    pub fn holds_off(&self, cell: (i32, i32, i32)) -> bool {
        self.secs > 0.0 && self.cell == cell
    }
}

impl Ball {
    pub fn with_ball_type(id: u32, pos: Vec3, dir: Vec3, ball: BallType) -> Self {
        let dir = dir.normalize_or_zero();
        Self {
            id,
            pos,
            dir,
            entry: dir,
            speed: ball.speed(),
            diameter: ball.diameter(),
            ball_type: ball,
            phase: if Face::contains_point(pos) {
                Phase::Inside
            } else {
                Phase::Approach
            },
            scatter: ScatterLock::default(),
        }
    }

    /// Change the catalogue entry of a ball already in the run.
    ///
    /// The gallery applies a selection immediately, so a ball that is out when
    /// the player equips another size starts flying at the new ball's speed and
    /// uses its diameter from that moment on.
    pub fn equip(&mut self, ball: BallType) {
        self.ball_type = ball;
        self.speed = ball.speed();
        self.diameter = ball.diameter();
    }

    /// Whether the ball is inside the cube.
    pub fn inside(&self) -> bool {
        self.phase == Phase::Inside
    }
}

/// What one ball did over one frame, as the physics world saw it.
///
/// The pose and the direction are in the cube's own space — which is the
/// physics world's space — so the rules never convert anything. The hits are
/// the blocks the ball *began* touching this frame, once per contact: the view
/// gathers the engine's enter transitions step by step, and one contact is one
/// impact however many physics steps the ball spends in it.
#[derive(Clone, Debug, Default)]
pub struct BallReport {
    pub id: u32,
    pub pos: Vec3,
    pub dir: Vec3,
    /// The blocks this ball began touching this frame, one entry per contact.
    pub hits: Vec<(i32, i32, i32)>,
}

/// The cell of the first device a ball crossed into on its way from `from` to
/// `to`.
///
/// A device has no volume, so it is not a collision: crossing into its cell is
/// the whole trigger. The segment is walked in half-cell samples, so a frame
/// that caught up on several physics steps cannot skip over a device.
pub fn entered_device(field: &Field, from: Vec3, to: Vec3) -> Option<(i32, i32, i32)> {
    let delta = to - from;
    let distance = delta.length();
    if distance <= 0.0 {
        return None;
    }
    let samples = (distance / (CELL * 0.5)).ceil().max(1.0) as u32;
    let mut previous = cell_at(from);
    for n in 1..=samples {
        let at = from + delta * (n as f32 / samples as f32);
        let cell = cell_at(at);
        if cell == previous {
            continue;
        }
        previous = cell;
        if field.get(cell.0, cell.1, cell.2).device().is_some() {
            return Some(cell);
        }
    }
    None
}

/// Find the first free cell ahead of a stalled ball, for the anti-loop
/// intervention. Returns `None` when the whole search runs into solid cells.
///
/// Only the inner container counts: the layer around it is the ball's own flight
/// space, and nothing is ever placed there.
pub fn free_cell_ahead(field: &Field, ball: &Ball) -> Option<(i32, i32, i32)> {
    for n in 0..=LOOP_SEARCH_CELLS {
        let p = ball.pos + ball.dir * (n as f32 * CELL);
        let (i, j, k) = cell_at(p);
        if !super::grid::in_field(i, j, k) {
            return None;
        }
        if field.get(i, j, k).is_empty() {
            return Some((i, j, k));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::grid::{cell_center, Entry};
    use crate::sim::Device;

    #[test]
    fn a_device_is_triggered_by_the_cell_the_ball_crossed_into() {
        let mut field = Field::new();
        field.clear();
        field.set(4, 4, 4, Entry::Device(Device::BallPickup));
        let from = cell_center(4, 4, 3);
        let to = cell_center(4, 4, 4);
        assert_eq!(entered_device(&field, from, to), Some((4, 4, 4)));

        // Staying inside the device's cell is not a second trigger.
        assert_eq!(
            entered_device(&field, cell_center(4, 4, 4), cell_center(4, 4, 4)),
            None
        );
        // Nor is flying past an empty cell.
        assert_eq!(
            entered_device(&field, cell_center(4, 4, 5), cell_center(4, 4, 6)),
            None
        );
    }

    #[test]
    fn a_step_that_skips_over_a_device_cell_still_triggers_it() {
        let mut field = Field::new();
        field.clear();
        field.set(4, 4, 4, Entry::Device(Device::scrambler()));
        // A long frame: the ball crossed the whole device cell in one report.
        let from = cell_center(4, 4, 3);
        let to = cell_center(4, 4, 5);
        assert_eq!(entered_device(&field, from, to), Some((4, 4, 4)));
    }

    #[test]
    fn the_anti_loop_looks_only_inside_the_field() {
        let field = Field::new();
        let mut ball = Ball::with_ball_type(0, Vec3::ZERO, Vec3::Z, BallType::Standard);
        // A ball in the inner container's first cell has empty space ahead of it.
        ball.pos = cell_center(INNER_MIN, INNER_MIN, INNER_MIN);
        assert!(free_cell_ahead(&field, &ball).is_some());

        // A ball out in the container's own layer has nothing legal ahead of it: the
        // intervention never places anything out there.
        ball.pos = cell_center(0, INNER_MIN, INNER_MIN);
        assert_eq!(free_cell_ahead(&field, &ball), None);
    }
}
