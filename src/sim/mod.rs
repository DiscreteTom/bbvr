//! The game, as pure logic.
//!
//! Nothing in this module knows about the engine, rendering or input. That is
//! what lets the whole rule set be tested headlessly, and what keeps the view
//! layer a thin projection of this state.

pub mod beat;
pub mod balls;
pub mod ball_types;
pub mod devices;
pub mod grid;
pub mod layer;
pub mod options;
pub mod profile;
pub mod rng;
pub mod trace;
pub mod tuning;

pub use ball_types::BallType;
pub use beat::{Beat, Element};
pub use balls::{Ball, Event};
pub use devices::Device;
pub use grid::{Block, Entry, Field};
pub use layer::LayerGen;
pub use options::Options;
pub use profile::Profile;
pub use rng::Rng;
pub use trace::Trace;

use glam::Vec3;
use tuning::*;

#[cfg(test)]
mod tests;

/// Where a run is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// A new type is making its solo entrance before the round arms.
    Beat,
    /// The player can aim and fire.
    Ready,
    /// The stream is out, or still leaving the muzzle.
    Resolving,
    /// Content reached the launch plane.
    Lost,
}

/// One run of the game.
pub struct Sim {
    pub field: Field,
    pub balls: Vec<Ball>,
    pub state: State,
    pub round: u32,
    pub magazine: u32,
    pub score: u64,
    pub coins: u32,
    /// Balls still to leave the muzzle this round.
    pub pending: u32,
    /// Where the muzzle is and which way the stream is locked.
    pub muzzle: Vec3,
    pub aim: Vec3,
    pub events: Vec<Event>,
    /// Set when the field changed, so the view knows to re-read it.
    pub field_dirty: bool,
    /// Total simulated seconds since the run started.
    pub elapsed: f32,
    /// Simulated seconds the round that just ended took, shot included.
    pub last_round_secs: f32,
    /// Hit points taken off blocks in the round being played.
    pub damage_this_round: u32,
    /// The most damage any single round of this run dealt.
    pub best_round_damage: u32,
    /// How many layers have ever been generated in this run.
    /// Which ball the player is firing.
    pub ball: BallType,
    /// The entrance currently playing, if any.
    pub beat: Option<Beat>,
    /// Which types the run has already introduced.
    seen: Vec<Element>,
    layers_spawned: u32,
    emit_timer: f32,
    step_accumulator: f32,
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
            magazine: MAGAZINE_START,
            score: 0,
            coins: 0,
            pending: 0,
            muzzle: Vec3::new(0.0, 1.3, -0.35),
            aim: Vec3::NEG_Z,
            events: Vec::new(),
            field_dirty: true,
            elapsed: 0.0,
            last_round_secs: 0.0,
            damage_this_round: 0,
            best_round_damage: 0,
            round_started_at: 0.0,
            ball,
            beat: None,
            seen: Vec::new(),
            layers_spawned: FIELD_DEPTH,
            emit_timer: 0.0,
            step_accumulator: 0.0,
            since_impact: 0.0,
            rng: Rng::new(seed),
        };
        sim.field.seed_opening_field(&mut sim.rng);
        sim
    }

    /// Abandon the run and start a fresh one.
    pub fn restart(&mut self, seed: u64) {
        let ball = self.ball;
        *self = Sim::with_ball(seed, ball);
    }

    /// Fire the whole magazine along `dir`. Returns whether the shot started.
    ///
    /// The direction is locked here and never re-read, which is the whole
    /// shooting mechanic.
    pub fn fire(&mut self, muzzle: Vec3, dir: Vec3) -> bool {
        if self.state != State::Ready || self.magazine == 0 {
            return false;
        }
        let mut dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO || dir.z >= -0.05 {
            // The gun only points into the room.
            return false;
        }
        dir.z = -dir.z.abs().max(0.05);
        dir = dir.normalize();
        self.muzzle = muzzle;
        self.aim = dir;
        self.pending = self.magazine;
        self.emit_timer = 0.0;
        self.since_impact = 0.0;
        self.state = State::Resolving;
        true
    }

    pub fn update(&mut self, dt: f32) {
        if self.state == State::Beat {
            let dt = dt.clamp(0.0, 0.25);
            self.elapsed += dt;
            if let Some(beat) = self.beat.as_mut() {
                beat.elapsed += dt;
            }
            if self.beat.as_ref().is_some_and(Beat::finished) {
                self.finish_beat();
            }
            return;
        }
        if self.state != State::Resolving {
            return;
        }
        let dt = dt.clamp(0.0, 0.25);
        self.elapsed += dt;
        self.step_accumulator += dt;
        while self.step_accumulator >= STEP && self.state == State::Resolving {
            self.step_accumulator -= STEP;
            self.step(STEP);
        }
    }

    fn step(&mut self, dt: f32) {
        self.emit(dt);
        self.integrate(dt);
        self.watch_for_stall(dt);

        if self.pending == 0 && self.balls.is_empty() {
            self.end_round();
        }
    }

    /// Let the next ball of the stream out of the muzzle.
    fn emit(&mut self, dt: f32) {
        if self.pending == 0 {
            return;
        }
        if self.balls.len() >= MAX_BALLS_IN_FLIGHT {
            return;
        }
        self.emit_timer -= dt;
        if self.emit_timer > 0.0 {
            return;
        }
        self.balls
            .push(Ball::with_ball_type(self.muzzle, self.aim, self.ball));
        self.pending -= 1;
        self.emit_timer = STREAM_INTERVAL;
    }

    fn integrate(&mut self, dt: f32) {
        let dist = self.ball.speed() * dt;
        let mut collected: Vec<usize> = Vec::new();
        let mut events = std::mem::take(&mut self.events);
        for (slot, ball) in self.balls.iter_mut().enumerate() {
            ball.age += dt;
            if ball.age >= BALL_LIFETIME {
                events.push(Event::Collected);
                collected.push(slot);
                continue;
            }
            let before = events.len();
            if let balls::StepResult::Collected = balls::step_ball(
                &mut self.field,
                ball,
                dist,
                &mut self.rng,
                &mut events,
            ) {
                collected.push(slot);
            }
            if events[before..].iter().any(|e| !matches!(e, Event::Collected)) {
                self.since_impact = 0.0;
                self.field_dirty = true;
            }
            for event in &events[before..] {
                match event {
                    Event::Hit { destroyed, .. } => {
                        self.damage_this_round += 1;
                        self.score += SCORE_PER_DAMAGE;
                        if *destroyed {
                            self.score += SCORE_PER_BLOCK_DESTROYED;
                        }
                    }
                    Event::BallPickup { .. } => self.magazine += BALL_PICKUP_BONUS,
                    Event::Coin { .. } => self.coins += 1,
                    Event::Laser { .. } => self.score += SCORE_PER_LASER,
                    _ => {}
                }
            }
        }
        self.events = events;
        for slot in collected.into_iter().rev() {
            self.balls.swap_remove(slot);
        }
    }

    /// If nothing has been hit for a while, put a scrambler in the way and send
    /// the ball somewhere new. Done again on every further stall.
    fn watch_for_stall(&mut self, dt: f32) {
        if self.balls.is_empty() {
            return;
        }
        self.since_impact += dt;
        if self.since_impact < LOOP_TIMEOUT {
            return;
        }
        self.since_impact = 0.0;

        let mut spawned_at = None;
        let probe = self.balls[0].clone();
        if let Some(cell) = balls::free_cell_ahead(&self.field, &probe) {
            self.field
                .set(cell.0, cell.1, cell.2, Entry::Device(Device::Scrambler));
            self.field_dirty = true;
            spawned_at = Some(cell);
        }
        let pos = self.balls[0].pos;
        self.balls[0].dir = devices::scrambled_direction(&mut self.rng);
        self.balls[0].scrambled = true;
        self.events.push(Event::Scrambled { pos, spawned_at });
    }

    /// The layer nearest the player that still holds something, or `None`.
    pub fn nearest_layer(&self) -> Option<i32> {
        self.field.nearest_occupied_layer()
    }

    /// How many advances are left before content reaches the launch plane.
    pub fn advances_left(&self) -> i32 {
        self.nearest_layer().unwrap_or(GRID_D)
    }

    /// The rounds the player has finished. The round they are aiming is not one
    /// of them, so this is one less than the round number on screen — and it is
    /// what the loss summary leads with.
    pub fn rounds_survived(&self) -> u32 {
        self.round.saturating_sub(1)
    }

    fn end_round(&mut self) {
        self.last_round_secs = self.elapsed - self.round_started_at;
        self.round_started_at = self.elapsed;
        self.best_round_damage = self.best_round_damage.max(self.damage_this_round);
        let dealt_damage = self.damage_this_round > 0;
        self.damage_this_round = 0;
        let crossed = self.field.advance();
        self.field.remove_spent_devices();
        self.layers_spawned += 1;
        let ordinal = self.layers_spawned;
        self.field.generate_layer(ordinal, &mut self.rng);
        self.field_dirty = true;
        self.score += SCORE_PER_ROUND;
        self.magazine += MAGAZINE_PER_ROUND;
        self.round += 1;
        self.emit_timer = 0.0;
        self.since_impact = 0.0;
        self.state = if crossed { State::Lost } else { State::Ready };
        self.events.push(Event::RoundEnded {
            round: self.round,
            dealt_damage,
        });
        if !crossed {
            // What the new layer contains may need an entrance of its own, and
            // that comes before the gun arms.
            self.begin_beat(ordinal);
        }
    }

    /// Give the first unseen thing in a freshly generated layer its solo
    /// entrance: it steps out in front of the field, stops, and then joins it.
    fn begin_beat(&mut self, ordinal: u32) {
        let Some((element, home)) = beat::first_unseen(&self.field, ordinal, &self.seen) else {
            return;
        };
        let Some(lead) = beat::lead_cell(&self.field, home) else {
            // No room in front of the field: the run is too far gone for
            // staging, so the element simply joins it.
            self.seen.push(element);
            return;
        };
        let entry = self.field.get(home.0, home.1, home.2);
        self.field.set(lead.0, lead.1, lead.2, entry);
        self.field.set(home.0, home.1, home.2, Entry::Empty);
        self.seen.push(element);
        let secs = element.beat_secs();
        self.beat = Some(Beat {
            element,
            lead,
            home,
            elapsed: 0.0,
            secs,
        });
        self.state = State::Beat;
        self.field_dirty = true;
        self.events.push(Event::Beat { element, at: lead });
    }

    /// The entrance is over: the solo unit joins the field.
    fn finish_beat(&mut self) {
        let Some(beat) = self.beat.take() else {
            return;
        };
        let entry = self.field.get(beat.lead.0, beat.lead.1, beat.lead.2);
        if !entry.is_empty() {
            self.field.set(beat.home.0, beat.home.1, beat.home.2, entry);
            self.field.set(beat.lead.0, beat.lead.1, beat.lead.2, Entry::Empty);
        }
        self.field_dirty = true;
        self.state = State::Ready;
    }
}
