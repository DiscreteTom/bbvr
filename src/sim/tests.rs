//! Headless tests for the rule set, split by what they exercise.
//!
//! The rules live in `src/sim`, and they fly nothing themselves: the physics
//! engine flies the balls, and `src/game/tests.rs` holds *that* up against the
//! real solver — bounces, gaps, the window, tunneling. What these tests drive
//! is the rules, against a flight the test performs itself: [`Flight`] walks
//! every ball the rules have out along the line it was fired on, reports it
//! back each frame, and carries out the commands that come back.
//!
//! So the tests here are about what a flight *means*: which face is the window,
//! what a hit takes off a block, what reaching a device does, when a ball is
//! home, and how a round ends and the field grows.

use super::face::Face;
use super::grid::{Block, Entry, Field};
use super::tuning::*;
use super::{Ball, BallCommand, BallReport, BallType, Event, GameMode, Phase, Rng, Sim, State};
use glam::Vec3;

mod aim;
mod devices;
mod field;
mod flight;
mod run;
mod save;

/// The step the rules are advanced with. The engine's fixed step is 60 Hz, and
/// the rules ride the frame, so this is what a test hands them.
const STEP: f32 = 1.0 / 60.0;

fn block(hp: i32) -> Entry {
    Entry::Block(Block { hp })
}

/// The cell a ray down the cube's own middle axis travels in.
///
/// The container has an even number of cells, so its centre is a grid plane rather
/// than a cell: a ray fired straight at the middle runs in the cell just past
/// that plane.
const MID: i32 = GRID_N / 2;

/// A cube with nothing in it, ready for a test to place one thing in it and
/// fire at it.
fn at_rest_sim() -> Sim {
    let mut sim = Sim::new(9);
    sim.field.clear();
    sim.balls.clear();
    sim.state = State::Ready;
    sim.magazine = 1;
    sim
}

/// Hit points left in a cell, or 0 when nothing is there.
fn hp_at(field: &Field, i: i32, j: i32, k: i32) -> i32 {
    field.get(i, j, k).block().map(|b| b.hp).unwrap_or(0)
}

/// A firing position outside `face`, aimed at the cube's centre, in the cube's
/// own space.
fn shot_at(face: Face) -> (Vec3, Vec3) {
    let muzzle = face.normal() * (CUBE_HALF + 0.4);
    (muzzle, -face.normal())
}

/// A ball the test is flying.
#[derive(Clone, Copy, Debug)]
struct Flying {
    id: u32,
    pos: Vec3,
    dir: Vec3,
    speed: f32,
}

/// The tests' stand-in for the physics world.
///
/// It flies every ball the rules have out along the line the rules gave it,
/// reports the ball back each frame, and carries out the commands that come
/// back. It cannot collide: a test that is about a bounce belongs in the game's
/// physics tests. Everything that is not a bounce — the window, the devices,
/// damage, home, the round's end — is exercised here through it.
#[derive(Default)]
struct Flight {
    balls: Vec<Flying>,
    /// Blocks the next report should say a ball hit, as `(ball, cell)`.
    hits: Vec<(u32, (i32, i32, i32))>,
    /// Every muzzle a ball was spawned from, in order.
    spawned: Vec<(u32, Vec3)>,
}

impl Flight {
    /// One frame of flight without settling a completed round.
    fn advance(&mut self, sim: &mut Sim, dt: f32) {
        let hits = std::mem::take(&mut self.hits);
        let reports: Vec<BallReport> = self
            .balls
            .iter()
            .map(|ball| BallReport {
                id: ball.id,
                pos: ball.pos,
                dir: ball.dir,
                hits: hits
                    .iter()
                    .filter(|(id, _)| *id == ball.id)
                    .map(|(_, cell)| *cell)
                    .collect(),
            })
            .collect();

        for command in sim.update(dt, &reports) {
            match command {
                BallCommand::Spawn {
                    id,
                    muzzle,
                    aim,
                    ball_type,
                } => {
                    self.spawned.push((id, muzzle));
                    self.balls.push(Flying {
                        id,
                        pos: muzzle,
                        dir: aim,
                        speed: ball_type.speed(),
                    });
                }
                BallCommand::Steer { id, dir, speed } => {
                    if let Some(ball) = self.balls.iter_mut().find(|ball| ball.id == id) {
                        ball.dir = dir;
                        ball.speed = speed;
                    }
                }
                BallCommand::Despawn { id } => self.balls.retain(|ball| ball.id != id),
            }
        }

        // The rules say when a ball is home; the flight itself belongs to the
        // play space and the world flies it. Here the container never moves, so it
        // is a straight run at the gun.
        let muzzle = sim.muzzle;
        for ball in &mut self.balls {
            if sim
                .balls
                .iter()
                .any(|model| model.id == ball.id && model.phase == Phase::Home)
            {
                ball.dir = (muzzle - ball.pos).normalize_or_zero();
            }
        }

        for ball in &mut self.balls {
            ball.pos += ball.dir * ball.speed * dt;
        }
    }

    /// One frame: report where the balls are, act on what comes back, fly them,
    /// then let the rules finish a volley that is home.
    ///
    /// These tests have no run panel, so there is no score flight to wait for.
    /// The game-level test in `crate::game::rules` covers that boundary.
    fn step(&mut self, sim: &mut Sim, dt: f32) {
        self.advance(sim, dt);
        sim.finish_completed_round();
    }

    /// Fly the round out, or fail.
    fn play_round(&mut self, sim: &mut Sim, dt: f32) {
        let mut guard = 0;
        while sim.state == State::Resolving {
            self.step(sim, dt);
            guard += 1;
            assert!(guard < 40_000, "the round never finished");
        }
    }
}

/// Drive a simulation through one whole round with the test's own flight.
///
/// A round is one volley: it flies, and it comes home. Every ball is on a
/// clock, so this can never spin forever.
fn play_round(sim: &mut Sim) {
    let mut flight = Flight::default();
    flight.play_round(sim, STEP);
}

/// A device's cell, with the muzzle a shot at it comes from.
fn muzzle_for(cell: (i32, i32, i32)) -> Vec3 {
    let center = super::grid::cell_center(cell.0, cell.1, cell.2);
    Vec3::new(center.x, center.y, -CUBE_HALF - 0.3)
}
