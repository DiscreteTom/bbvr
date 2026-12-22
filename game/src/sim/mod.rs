//! The game, as pure logic.
//!
//! Nothing in this module knows about the engine, rendering or input. That is
//! what lets the whole rule set be tested headlessly, and what keeps the view
//! layer a thin projection of this state.
//!
//! Everything here lives in the cube's **own space**: the container is centred on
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
//! The container is two layers. The field grows in the inner one, which is the container
//! the game has always had; the one-cell layer around it stays clear, and it is
//! the ball's own flight space. See [`grid::in_field`].

pub mod ball_types;
pub mod balls;
pub mod catalog;
pub mod devices;
pub mod face;
pub mod generate;
pub mod grid;
pub mod guns;
pub mod options;
pub mod profile;
pub mod rng;
pub mod save;
pub mod trace;
pub mod tuning;
pub mod tutorial;

pub use ball_types::BallType;
pub use balls::{Ball, BallReport, Phase, ScatterLock};
pub use catalog::{GalleryItem, GallerySection};
pub use devices::{Device, DeviceKind, EnabledDevices};
pub use face::Face;
pub use generate::RoundGen;
pub use grid::{Block, Entry, Field};
pub use guns::GunType;
pub use options::Options;
pub use profile::Profile;
pub use rng::Rng;
pub use save::RunSave;
pub use trace::Trace;
pub use tutorial::TutorialStage;

use glam::Vec3;
use tuning::*;

mod round;

#[cfg(test)]
mod tests;

/// How a run is paced and how it ends.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum GameMode {
    /// The original escalating run: the container eventually fills and the score
    /// goes on the leaderboard.
    #[default]
    Arcade,
    /// A run that never reaches a loss state. Its scatter stays at
    /// [`ENDLESS_BLOCKS_PER_ROUND`] and stops when the container is nearly full.
    Endless,
}

impl GameMode {
    pub const ALL: [Self; 2] = [Self::Arcade, Self::Endless];

    pub const fn index(self) -> usize {
        match self {
            Self::Arcade => 0,
            Self::Endless => 1,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Arcade => "arcade",
            Self::Endless => "endless",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.name().eq_ignore_ascii_case(name.trim()))
    }
}

/// Where a run is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// The player can aim and fire.
    Ready,
    /// The volley is out, or still leaving the muzzle.
    Resolving,
    /// The inner container is full: every cell holds a block or a device, and the
    /// field has nowhere left to stand.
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
    /// How this run is paced and whether a full container ends it.
    pub mode: GameMode,
    /// Whether this is a fixed tutorial round rather than a scored run. A
    /// tutorial ends a round but never scatters the next field or writes a run
    /// save; its lesson owns the next layout instead.
    tutorial: bool,
    /// Which optional devices this run is allowed to scatter.
    pub devices: EnabledDevices,
    pub field: Field,
    /// Every ball of the round's volley that is still out.
    pub balls: Vec<Ball>,
    pub state: State,
    /// The round the player is playing now, counting from 1. The rounds they
    /// have finished are [`Sim::rounds_survived`], one less.
    pub round: u32,
    pub score: u64,
    /// The run's score when its current round began. The first container panel uses
    /// it to show the round's gain as a `+` value.
    score_at_round_start: u64,
    /// Blocks whose last hit point has been taken off during this run.
    pub blocks_smashed: u64,
    /// The run's smashed-block count when its current round began.
    smashed_at_round_start: u64,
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
    /// Simulated seconds spent with a volley in flight, since the run started.
    /// Aiming time is not in it, so it is the run's flight time, not its length.
    pub elapsed: f32,
    /// Wall-clock seconds the run has been going, aiming included.
    ///
    /// This is the run's own clock, not [`Sim::elapsed`]: it ticks on every
    /// frame the run is live, whether the player is aiming or a volley is out,
    /// and it stops with the run. The container panel is what shows it.
    pub run_secs: f32,
    /// Simulated seconds the round that just ended took, volley included.
    pub last_round_secs: f32,
    /// Hit points taken off blocks in the round being played.
    pub damage_this_round: u32,
    /// Whether this volley has touched a block or reached a device yet.
    ///
    /// Wall bounces are not a round's payoff: a volley that only rings around
    /// the container leaves it exactly as it found it, so it does not end the round
    /// or scatter the next batch.
    round_contact: bool,
    /// The most damage any single round of this run dealt.
    pub best_round_damage: u32,
    /// Which ball the player is firing.
    pub ball_type: BallType,
    /// The ordinal of the last batch scattered into the container. The seed core is
    /// batch 1, and every round after it scatters one batch tougher.
    batches: u32,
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
        Self::with_mode(seed, ball, GameMode::Arcade)
    }

    /// A run played with a particular ball and game mode.
    pub fn with_mode(seed: u64, ball: BallType, mode: GameMode) -> Self {
        let mut sim = Self {
            mode,
            tutorial: false,
            devices: EnabledDevices::ALL,
            field: Field::new(),
            balls: Vec::new(),
            state: State::Ready,
            round: 1,
            score: 0,
            score_at_round_start: 0,
            blocks_smashed: 0,
            smashed_at_round_start: 0,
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
            run_secs: 0.0,
            last_round_secs: 0.0,
            damage_this_round: 0,
            round_contact: false,
            best_round_damage: 0,
            ball_type: ball,
            batches: 1,
            next_ball_id: 0,
            emit_timer: 0.0,
            round_started_at: 0.0,
            since_impact: 0.0,
            rng: Rng::new(seed),
        };
        sim.field.seed_core();
        sim
    }

    /// Abandon the run and start a fresh one.
    pub fn restart(&mut self, seed: u64) {
        let ball = self.ball_type;
        let mode = self.mode;
        *self = Sim::with_mode(seed, ball, mode);
    }

    /// Equip a ball immediately, including every ball already in flight.
    ///
    /// A selection is not queued for the next run: the gallery writes it into
    /// this run as soon as the player chooses it, and each ball that is out
    /// adopts the new catalogue entry's size and speed.
    pub fn select_ball(&mut self, ball: BallType) {
        self.ball_type = ball;
        for flying in &mut self.balls {
            flying.equip(ball);
        }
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
    /// A trigger pull the container will not take is refused, and nothing is spent
    /// on it: the shot has to be fired from outside the container and go into it, so
    /// a muzzle already inside the cube, or a line that misses it, is no shot
    /// at all. The player shoots into the container or not at all, so no ball is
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
        if let Some(reason) = refusal(muzzle, dir) {
            self.events.push(Event::Refused { reason });
            return false;
        }
        self.muzzle = muzzle;
        self.volley = muzzle;
        self.aim = dir;
        self.window = window_for(muzzle, dir);
        self.pending = self.magazine;
        self.emit_timer = 0.0;
        self.since_impact = 0.0;
        self.round_contact = false;
        self.state = State::Resolving;
        true
    }

    /// The rounds the player has finished. The round they are playing is not
    /// one of them, so this is one less than the round number on screen — and
    /// it is what the loss summary leads with.
    pub fn rounds_survived(&self) -> u32 {
        self.round.saturating_sub(1)
    }

    /// The score the player brought into the current round.
    pub fn score_before_round(&self) -> u64 {
        self.score_at_round_start
    }

    /// The points earned in the current round.
    pub fn score_this_round(&self) -> u64 {
        self.score.saturating_sub(self.score_at_round_start)
    }

    /// The blocks smashed before the current round.
    pub fn smashed_before_round(&self) -> u64 {
        self.smashed_at_round_start
    }

    /// The blocks smashed in the current round.
    pub fn smashed_this_round(&self) -> u64 {
        self.blocks_smashed
            .saturating_sub(self.smashed_at_round_start)
    }

    /// Call the whole volley home, wherever it has got to.
    ///
    /// A ball inside the container is meant to find the window on its own: the container
    /// nudges a shot that has stopped reaching anything, and a ball that is
    /// trapped in the material grinds its way out of it. This is the player's
    /// own answer to the round that does not play itself out anyway — a ball
    /// wedged where none of that reaches it would hold the round open with it.
    ///
    /// Every ball still out is sent home at once, and so are the balls of the
    /// magazine that have not left the muzzle yet: the volley that is called
    /// home is the whole of it, so the round is over once the last ball is
    /// caught, exactly as a round that had been fired and flown is. Each ball
    /// flies the last leg a ball has always flown, because the rules only say
    /// *that* a ball on that leg is home: it leaves the container still flying the
    /// way it was, bent onto the run at the gun (see the game's `rules`).
    ///
    /// Returns whether there was a volley to call home.
    pub fn recall(&mut self) -> bool {
        if self.state != State::Resolving {
            return false;
        }
        for ball in &mut self.balls {
            ball.phase = Phase::Home;
        }
        self.pending = 0;
        self.events.push(Event::Recalled);
        true
    }

    /// End a round whose volley is home and whose field was touched.
    ///
    /// The last ball reaching the muzzle completes the volley but not the
    /// round: each block-hit point is still flying to the run panel. The game
    /// calls this once those score flights have all arrived, so the round's
    /// growth and save begin only after its score has finished landing.
    pub(crate) fn finish_completed_round(&mut self) -> bool {
        if self.state != State::Resolving
            || self.pending != 0
            || !self.balls.is_empty()
            || !self.round_contact
        {
            return false;
        }
        let mut events = std::mem::take(&mut self.events);
        self.end_round(&mut events);
        self.events = events;
        true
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

/// Whether a line from `from` along `dir` is on its way into the container.
///
/// The container is entered from outside it: a point already inside the cube has no
/// face to enter by, and from outside the line has to reach the cube. Everything
/// that says a ball out there has no business being there stands on this one
/// answer: the trigger is refused — a muzzle already inside the container is no more
/// a shot than a line that misses it — the view draws the aim line as refused
/// before the pull, and a ball that a bounce has sent off across the play space
/// is called home.
pub fn enters_the_container(from: Vec3, dir: Vec3) -> bool {
    refusal(from, dir).is_none()
}

/// Why the container would refuse a shot from `from` along `dir`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    /// The muzzle is already inside the container, so there is no face to enter by.
    Inside,
    /// The line does not reach the container at all: the shot would miss the cube.
    Outside,
}

/// Why the container would refuse a shot from `from` along `dir`, or `None` when it
/// would take it.
///
/// This is [`enters_the_container`] with a reason attached: the trigger is refused
/// for exactly these two things, and the view names the one that happened.
pub fn refusal(from: Vec3, dir: Vec3) -> Option<Refusal> {
    if Face::contains_point(from) {
        Some(Refusal::Inside)
    } else if Face::entered_by(from, dir).is_some() {
        None
    } else {
        Some(Refusal::Outside)
    }
}

/// Something the simulation did, for the view to show.
#[derive(Clone, Debug)]
pub enum Event {
    /// A ball left the muzzle. The position and direction are in the cube's
    /// own space, where the volley was locked when the trigger was pulled.
    BallFired { at: Vec3, dir: Vec3 },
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
    /// The golden mystery ball was reached. It has no reward yet.
    GoldenFound { at: (i32, i32, i32) },
    /// A ball was sent off in a new direction.
    Scrambled {
        pos: Vec3,
        spawned_at: Option<(i32, i32, i32)>,
    },
    /// A ball came home to the gun, at the muzzle's current position in the
    /// cube's own space.
    Collected { at: Vec3 },
    /// The player called the volley home: every ball still out — and every ball
    /// the magazine had not fired yet — is on its way to the gun, and the round
    /// is over as soon as the last of them is caught.
    Recalled,
    /// The trigger was refused: the shot would not have gone into the container — a
    /// line that misses the cube, or a muzzle already inside it — so no round
    /// started and nothing was spent. The reason is carried so the view can say
    /// which one it was.
    Refused { reason: Refusal },
    /// The round ended and the field grew: this round's blocks and devices
    /// landed at random positions in the container. `new_blocks` names the cells
    /// whose block arrived with this scatter, for the growth animation.
    Grown {
        gen: generate::RoundGen,
        new_blocks: Vec<(i32, i32, i32)>,
    },
    /// The round ended with the container full: the field has nowhere left to stand.
    RoundEnded { round: u32, dealt_damage: bool },
}
