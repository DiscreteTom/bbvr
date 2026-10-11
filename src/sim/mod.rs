//! The game, as pure logic.
//!
//! Nothing in this module knows about the engine, rendering or input. That is
//! what lets the whole rule set be tested headlessly, and what keeps the view
//! layer a thin projection of this state.
//!
//! Everything here lives in the cube's **own space**: the room is centred on
//! the origin and its grid is axis-aligned, whatever the player is doing with
//! it in their hands. That space is also the physics world's space, held at the
//! identity: it is the player's own rig that wears the inverse of the cube's
//! pose, so nothing inside the world is ever re-posed and the rules neither
//! convert coordinates nor know that a physics engine exists.
//!
//! A ball's *motion* is the physics engine's: this module asks for a ball, the
//! game puts one into the world, and every frame the world reports back where
//! the ball is and what it touched. Everything a ball's flight *means* — which
//! leg it is on, what a hit takes off a block, what reaching a device does,
//! when it is home — is decided here.
//!
//! The room is two layers. The field grows in the inner one, which is the room
//! the game has always had; the one-cell layer around it stays clear, and it is
//! the ball's own flight space. See [`grid::in_field`].

pub mod ball_types;
pub mod balls;
pub mod devices;
pub mod face;
pub mod grid;
pub mod layer;
pub mod options;
pub mod profile;
pub mod rng;
pub mod trace;
pub mod tuning;

pub use ball_types::BallType;
pub use balls::{Ball, BallReport, Phase};
pub use devices::Device;
pub use face::Face;
pub use grid::{Block, Bounds, Entry, Field, Growth};
pub use layer::LayerGen;
pub use options::Options;
pub use profile::Profile;
pub use rng::Rng;
pub use trace::Trace;

use glam::Vec3;
use tuning::*;

mod round;

#[cfg(test)]
mod tests;

/// Where a run is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// The player can aim and fire.
    Ready,
    /// The volley is out, or still leaving the muzzle.
    Resolving,
    /// Every face of the field's box is against the inner room's wall with
    /// material still standing in it: there is nowhere left to grow.
    Lost,
}

/// What the rules want the physics world to do, this frame.
#[derive(Clone, Debug, PartialEq)]
pub enum BallCommand {
    /// Put a ball of the volley into the world, at the muzzle it was fired from.
    Spawn {
        id: u32,
        muzzle: Vec3,
        aim: Vec3,
        ball_type: BallType,
    },
    /// Fly this ball along `dir` at `speed`, because a scrambler turned it.
    Steer { id: u32, dir: Vec3, speed: f32 },
    /// The ball is home: take it out of the world.
    Despawn { id: u32 },
}

/// One run of the game.
pub struct Sim {
    pub field: Field,
    /// Every ball of the round's volley that is still out.
    pub balls: Vec<Ball>,
    pub state: State,
    /// The round the player is playing now, counting from 1. The rounds they
    /// have finished are [`Sim::rounds_survived`], one less.
    pub round: u32,
    pub score: u64,
    /// The balls the player has. Every collected ball pickup adds one, and the
    /// extra ball is live from the next round.
    pub magazine: u32,
    /// Balls won during this round. They join the magazine when it ends, so a
    /// pickup struck by the third ball of a volley does not extend that volley.
    pub bonus: u32,
    /// Balls still to leave the muzzle this round.
    pub pending: u32,
    /// The one face of the cube balls can pass through, in the cube's own
    /// space. It is the face the gun was in front of when the round was fired.
    pub window: Face,
    /// Where the muzzle is, in the cube's own space. It follows the player's
    /// hand, and is where a ball flies home to.
    pub muzzle: Vec3,
    /// Where the volley left from, in the cube's own space. Locked when the
    /// trigger is pulled: the balls that are still to be emitted come out of
    /// the point the player fired from, not out of wherever the gun has moved
    /// to since.
    pub volley: Vec3,
    /// The direction the volley was fired along, in the cube's own space.
    pub aim: Vec3,
    pub events: Vec<Event>,
    /// Set when the field changed, so the view knows to re-read it.
    pub field_dirty: bool,
    /// Total simulated seconds since the run started.
    pub elapsed: f32,
    /// Simulated seconds the round that just ended took, volley included.
    pub last_round_secs: f32,
    /// Hit points taken off blocks in the round being played.
    pub damage_this_round: u32,
    /// The most damage any single round of this run dealt.
    pub best_round_damage: u32,
    /// Which ball the player is firing.
    pub ball_type: BallType,
    /// The plane ordinal of the last plane generated. The seed core is 1.
    planes: u32,
    /// The next id to hand a ball. Ids are never reused within a run, so the
    /// game can keep one physics entity per id however the list reorders.
    next_ball_id: u32,
    emit_timer: f32,
    round_started_at: f32,
    /// Seconds since the last block or device was touched by any ball.
    pub since_impact: f32,
    rng: Rng,
}

impl Sim {
    pub fn new(seed: u64) -> Self {
        Self::with_ball(seed, BallType::Standard)
    }

    /// A run played with a particular ball.
    pub fn with_ball(seed: u64, ball: BallType) -> Self {
        let mut sim = Self {
            field: Field::new(),
            balls: Vec::new(),
            state: State::Ready,
            round: 1,
            score: 0,
            magazine: MAGAZINE_START,
            bonus: 0,
            pending: 0,
            window: Face::PosZ,
            muzzle: Vec3::new(0.0, 0.0, -CUBE_HALF - 0.5),
            volley: Vec3::new(0.0, 0.0, -CUBE_HALF - 0.5),
            aim: Vec3::Z,
            events: Vec::new(),
            field_dirty: true,
            elapsed: 0.0,
            last_round_secs: 0.0,
            damage_this_round: 0,
            best_round_damage: 0,
            ball_type: ball,
            planes: 1,
            next_ball_id: 0,
            emit_timer: 0.0,
            round_started_at: 0.0,
            since_impact: 0.0,
            rng: Rng::new(seed),
        };
        sim.field.seed_core(&mut sim.rng);
        sim
    }

    /// Abandon the run and start a fresh one.
    pub fn restart(&mut self, seed: u64) {
        let ball = self.ball_type;
        *self = Sim::with_ball(seed, ball);
    }

    /// Follow the gun, in the cube's own space.
    ///
    /// The muzzle is remembered every frame, because a ball on its way home
    /// flies to wherever the player is holding the gun now. While the player is
    /// still aiming, the face the gun is in front of becomes the window: that
    /// is how turning the cube chooses the volley's entrance, and it locks in
    /// when the round is fired.
    pub fn track(&mut self, muzzle: Vec3, dir: Vec3) {
        self.muzzle = muzzle;
        if self.state == State::Ready {
            self.window = window_for(muzzle, dir);
        }
    }

    /// Fire the whole magazine along `dir`, from `muzzle`, in the cube's own
    /// space. Returns whether the volley started.
    ///
    /// The muzzle and the direction are locked here and never re-read, which is
    /// the whole shooting mechanic: one trigger pull, and the volley pours out
    /// of the same point along the same line, like a machine gun.
    ///
    /// A trigger pull the room will not take is refused, and nothing is spent
    /// on it: the shot has to be fired from outside the room and go into it, so
    /// a muzzle already inside the cube, or a line that misses it, is no shot
    /// at all. The player shoots into the room or not at all, so no ball is
    /// ever fired into the play space around them. The refusal is reported as
    /// [`Event::Refused`], which is what the view answers with.
    pub fn fire(&mut self, muzzle: Vec3, dir: Vec3) -> bool {
        if self.state != State::Ready || self.magazine == 0 {
            return false;
        }
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO {
            return false;
        }
        if !enters_the_room(muzzle, dir) {
            self.events.push(Event::Refused);
            return false;
        }
        self.muzzle = muzzle;
        self.volley = muzzle;
        self.aim = dir;
        self.window = window_for(muzzle, dir);
        self.pending = self.magazine;
        self.emit_timer = 0.0;
        self.since_impact = 0.0;
        self.state = State::Resolving;
        true
    }

    /// The rounds the player has finished. The round they are playing is not
    /// one of them, so this is one less than the round number on screen — and
    /// it is what the loss summary leads with.
    pub fn rounds_survived(&self) -> u32 {
        self.round.saturating_sub(1)
    }

    /// Where the field grows at the end of this round.
    ///
    /// A gap inside the box comes first: the box is the tight hull of the
    /// material still standing, so its middle can be hollow, and a hollow
    /// middle is room the field grows back into before it spreads any further.
    /// The gap is looked for along all three axes, so a slice the player drilled
    /// in any direction is found. Only when the box holds no empty plane does
    /// the field grow onto a face, picked at random among the faces that still
    /// have room — nothing ties the growth to the way the player shot, which is
    /// what makes every face worth shooting from at some point in a run.
    ///
    /// `None` means there is nowhere left to grow and the run is over.
    pub fn growth_target(&mut self) -> Option<Growth> {
        let gaps = self.field.empty_planes();
        if !gaps.is_empty() {
            let pick = self.rng.range(0, gaps.len() as i32 - 1) as usize;
            let (axis, at) = gaps[pick];
            return Some(Growth::Inside { axis, at });
        }
        let open: Vec<Face> = Face::ALL
            .into_iter()
            .filter(|face| self.field.can_extend(*face))
            .collect();
        if open.is_empty() {
            return None;
        }
        let pick = self.rng.range(0, open.len() as i32 - 1) as usize;
        Some(Growth::Outside(open[pick]))
    }
}

/// Which face of the cube a shot from `muzzle` along `dir` would go in through.
///
/// The face the ray actually crosses is what counts, so a shot at an angle
/// enters the face it is pointed at rather than the one the gun happens to be
/// nearest; a shot that misses the cube altogether falls back on the face the
/// gun is standing in front of, which is the face the player is looking at.
fn window_for(muzzle: Vec3, dir: Vec3) -> Face {
    Face::entered_by(muzzle, dir)
        .map(|(face, _)| face)
        .unwrap_or_else(|| Face::facing(muzzle))
}

/// Whether a line from `from` along `dir` is on its way into the room.
///
/// The room is entered from outside it: a point already inside the cube has no
/// face to enter by, and from outside the line has to reach the cube. Everything
/// that says a ball out there has no business being there stands on this one
/// answer: the trigger is refused — a muzzle already inside the room is no more
/// a shot than a line that misses it — the view draws the aim line as refused
/// before the pull, and a ball that a bounce has sent off across the play space
/// is called home.
pub fn enters_the_room(from: Vec3, dir: Vec3) -> bool {
    !Face::contains_point(from) && Face::entered_by(from, dir).is_some()
}

/// Something the simulation did, for the view to show.
#[derive(Clone, Debug)]
pub enum Event {
    /// A ball took a hit point off a block.
    Hit {
        cell: (i32, i32, i32),
        destroyed: bool,
    },
    /// A laser fired.
    Laser {
        at: (i32, i32, i32),
        shot: devices::LaserShot,
    },
    /// A ball pickup was collected: one more ball next round.
    BallPickup { at: (i32, i32, i32) },
    /// A ball was sent off in a new direction.
    Scrambled {
        pos: Vec3,
        spawned_at: Option<(i32, i32, i32)>,
    },
    /// A ball came home to the gun.
    Collected,
    /// The trigger was refused: the shot would not have gone into the room — a
    /// line that misses the cube, or a muzzle already inside it — so no round
    /// started and nothing was spent.
    Refused,
    /// The round ended and the field grew: a gap inside the box filled, or a
    /// plane added onto one of its faces.
    Grown {
        target: Growth,
        layer: layer::LayerGen,
    },
    /// The round ended with nowhere left to grow: the field has filled its own
    /// room.
    RoundEnded { round: u32, dealt_damage: bool },
}
