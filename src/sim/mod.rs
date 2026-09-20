//! The game, as pure logic.
//!
//! Nothing in this module knows about the engine, rendering or input. That is
//! what lets the whole rule set be tested headlessly, and what keeps the view
//! layer a thin projection of this state.
//!
//! Everything here lives in the cube's **own space**: the room is centred on
//! the origin and its grid is axis-aligned, whatever the player is doing with
//! it in their hands. The view is what turns that into a world pose.

pub mod ball_types;
pub mod balls;
pub mod beat;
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
pub use beat::{Beat, Element};
pub use balls::{Ball, Event, Phase};
pub use devices::Device;
pub use face::Face;
pub use grid::{Block, Bounds, Entry, Field};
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
    /// The volley is out, or still leaving the muzzle.
    Resolving,
    /// The cube is full: there is nowhere left to grow.
    Lost,
}

/// One run of the game.
pub struct Sim {
    pub field: Field,
    /// Every ball of the round's volley that is still out.
    pub balls: Vec<Ball>,
    pub state: State,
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
    /// The entrance currently playing, if any.
    pub beat: Option<Beat>,
    /// Which types the run has already introduced.
    seen: Vec<Element>,
    /// The plane ordinal of the last plane generated. The seed core is 1.
    planes: u32,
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
            beat: None,
            seen: Vec::new(),
            planes: 1,
            emit_timer: 0.0,
            step_accumulator: 0.0,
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
        if matches!(self.state, State::Ready | State::Beat) {
            self.window = window_for(muzzle, dir);
        }
    }

    /// Fire the whole magazine along `dir`, from `muzzle`, in the cube's own
    /// space. Returns whether the volley started.
    ///
    /// The muzzle and the direction are locked here and never re-read, which is
    /// the whole shooting mechanic: one trigger pull, and the volley pours out
    /// of the same point along the same line, like a machine gun.
    pub fn fire(&mut self, muzzle: Vec3, dir: Vec3) -> bool {
        if self.state != State::Ready || self.magazine == 0 {
            return false;
        }
        let dir = dir.normalize_or_zero();
        if dir == Vec3::ZERO {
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

    pub fn update(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.25);
        match self.state {
            State::Beat => {
                self.elapsed += dt;
                if let Some(beat) = self.beat.as_mut() {
                    beat.elapsed += dt;
                }
                if self.beat.as_ref().is_some_and(Beat::finished) {
                    self.finish_beat();
                }
            }
            State::Resolving => {
                self.elapsed += dt;
                self.step_accumulator += dt;
                while self.step_accumulator >= STEP && self.state == State::Resolving {
                    self.step_accumulator -= STEP;
                    self.step(STEP);
                }
            }
            _ => {}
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

    /// Let the next ball of the volley out of the muzzle.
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
            .push(Ball::with_ball_type(self.volley, self.aim, self.ball_type));
        self.pending -= 1;
        self.emit_timer = STREAM_INTERVAL;
    }

    fn integrate(&mut self, dt: f32) {
        let mut collected: Vec<usize> = Vec::new();
        let mut events = std::mem::take(&mut self.events);
        for (slot, ball) in self.balls.iter_mut().enumerate() {
            let dist = ball.speed * dt;
            ball.age += dt;
            if ball.age >= BALL_LIFETIME && ball.phase == Phase::Inside {
                // Out of time: the ball gives up looking for the window and
                // takes the short way home.
                ball.phase = Phase::Home;
            }
            let before = events.len();
            if let balls::StepResult::Collected = balls::step_ball(
                &mut self.field,
                ball,
                dist,
                self.window,
                self.muzzle,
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
                    Event::BallPickup { .. } => self.bonus += BALL_PICKUP_BONUS,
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
    /// a ball somewhere new. Done again on every further stall.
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
                .set(cell.0, cell.1, cell.2, Entry::Device(Device::triggered_scrambler()));
            self.field_dirty = true;
            spawned_at = Some(cell);
        }
        let pos = self.balls[0].pos;
        self.balls[0].dir = devices::scrambled_direction(&mut self.rng);
        self.balls[0].scrambled = true;
        self.events.push(Event::Scrambled { pos, spawned_at });
    }

    /// Rounds left before the cube is full and the run ends.
    pub fn rounds_left(&self) -> u32 {
        RUN_ROUNDS.saturating_sub(self.round.saturating_sub(1))
    }

    /// The rounds the player has finished. The round they are aiming is not one
    /// of them, so this is one less than the round number on screen — and it is
    /// what the loss summary leads with.
    pub fn rounds_survived(&self) -> u32 {
        self.round.saturating_sub(1)
    }

    /// The face the field will grow onto at the end of this round: any face
    /// that still has room, picked at random.
    ///
    /// Nothing ties the growth to the way the player shot. The field spreads
    /// where it can, which is what makes every face of the cube worth shooting
    /// from at some point in a run.
    pub fn growth_face(&mut self) -> Option<Face> {
        let open: Vec<Face> = Face::ALL
            .into_iter()
            .filter(|face| self.field.can_extend(*face))
            .collect();
        if open.is_empty() {
            return None;
        }
        let pick = self.rng.range(0, open.len() as i32 - 1) as usize;
        Some(open[pick])
    }

    fn end_round(&mut self) {
        self.last_round_secs = self.elapsed - self.round_started_at;
        self.round_started_at = self.elapsed;
        self.best_round_damage = self.best_round_damage.max(self.damage_this_round);
        let dealt_damage = self.damage_this_round > 0;
        self.damage_this_round = 0;
        self.score += SCORE_PER_ROUND;
        self.round += 1;
        self.since_impact = 0.0;
        self.step_accumulator = 0.0;
        self.emit_timer = 0.0;
        // A device that was reached this round does not carry into the next
        // one: the laser that fired and the scrambler that scrambled leave with
        // the round that used them, and the anti-loop's own scrambler goes with
        // them too. A device nobody reached stays where it is.
        if devices::sweep_triggered(&mut self.field) > 0 {
            self.field_dirty = true;
        }
        // What the round won is live from the next one.
        self.magazine += self.bonus;
        self.bonus = 0;

        let Some(face) = self.growth_face() else {
            // Every face of the field has reached the cube: there is nowhere
            // left for the field to go, and the run is over.
            self.state = State::Lost;
            self.events.push(Event::RoundEnded {
                round: self.round.saturating_sub(1),
                dealt_damage,
            });
            return;
        };

        let cells = self.field.plane_cells(face);
        self.planes += 1;
        let ordinal = self.planes;
        let grown = self.field.extend(face, ordinal, &mut self.rng);
        self.field_dirty = true;
        self.events.push(Event::Grown { face, layer: grown });
        self.events.push(Event::RoundEnded {
            round: self.round,
            dealt_damage,
        });
        if self.field.is_full() {
            // That plane was the last one there was room for: every face of the
            // field has reached the cube, so the run is over.
            self.state = State::Lost;
            return;
        }
        self.state = State::Ready;
        // What the new plane contains may need an entrance of its own, and that
        // comes before the next shot.
        self.begin_beat(ordinal, face, &cells);
    }

    /// Give the first unseen thing in a freshly generated plane its solo
    /// entrance: it steps out in front of the field, stops, and then joins it.
    fn begin_beat(&mut self, ordinal: u32, face: Face, cells: &[(i32, i32, i32)]) {
        let Some((element, home)) = beat::first_unseen(&self.field, cells, ordinal, &self.seen)
        else {
            return;
        };
        let Some(lead) = beat::lead_cell(&self.field, home, face) else {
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
