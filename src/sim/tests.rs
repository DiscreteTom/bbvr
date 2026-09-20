//! Headless tests for the rule set, split by what they exercise.
//!
//! The rules live in `src/sim`, so the whole game can be played thousands of
//! times a second without a renderer. These tests are how the design's numbers
//! are checked: the cube and the planes it grows in [`field`], ball flight and
//! the faces a ball bounces off in [`flight`], the devices it meets in
//! [`devices`], the aim line in [`aim`], and whole runs in [`run`].

use super::face::Face;
use super::grid::{Block, Corner, Entry, Field, Shape};
use super::tuning::*;
use super::{balls, BallType, Event, Phase, Rng, Sim, State};
use glam::Vec3;

mod aim;
mod devices;
mod field;
mod flight;
mod run;

fn block(hp: i32) -> Entry {
    Entry::Block(Block {
        hp,
        max_hp: hp,
        shape: Shape::Full,
        spike: false,
    })
}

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

/// A block with one corner sliced off.
fn cut_block(hp: i32, corner: Corner) -> Entry {
    Entry::Block(Block {
        hp,
        max_hp: hp,
        shape: Shape::Cut { corner },
        spike: false,
    })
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

/// The centre of the occupied cell nearest the middle of the cube: what a
/// player trying to hit something would aim at.
fn nearest_material(sim: &Sim) -> Vec3 {
    let mut best: Option<(f32, Vec3)> = None;
    for i in 0..GRID_N {
        for j in 0..GRID_N {
            for k in 0..GRID_N {
                if sim.field.get(i, j, k).is_empty() {
                    continue;
                }
                let at = super::grid::cell_center(i, j, k);
                let d = at.length_squared();
                if best.map(|(known, _)| d < known).unwrap_or(true) {
                    best = Some((d, at));
                }
            }
        }
    }
    best.map(|(_, at)| at).unwrap_or(Vec3::ZERO)
}

/// A firing position outside `face`, aimed at `target` through the cube.
fn shot_at_point(face: Face, target: Vec3, lean: f32) -> (Vec3, Vec3) {
    let lateral = match face.axis() {
        0 => Vec3::Y,
        1 => Vec3::Z,
        _ => Vec3::X,
    } * lean;
    let muzzle = face.normal() * (CUBE_HALF + 0.4) + lateral;
    (muzzle, (target - muzzle).normalize())
}

/// Step a simulation until the round is over, or fail.
///
/// A round is one ball: it flies, bounces, and comes home. Every ball is on a
/// clock, so this can never spin forever.
fn play_round(sim: &mut Sim) {
    let mut guard = 0;
    while matches!(sim.state, State::Resolving | State::Beat) {
        sim.update(STEP);
        guard += 1;
        assert!(guard < 40_000, "the round never finished");
    }
}

/// A ball in flight, placed directly, for tests that are about one bounce
/// rather than about a whole round.
fn ball_at(pos: Vec3, dir: Vec3, ball: BallType) -> balls::Ball {
    balls::Ball::with_ball_type(pos, dir, ball)
}

fn step_ball_once(
    field: &mut Field,
    ball: &mut balls::Ball,
    window: Face,
    muzzle: Vec3,
    rng: &mut Rng,
    events: &mut Vec<Event>,
) -> balls::StepResult {
    balls::step_ball(field, ball, ball.speed * STEP, window, muzzle, rng, events)
}

/// A field holding one full wall across the cube at layer `k`, with a single
/// hole punched in it.
fn wall_with_hole(field: &mut Field, k: i32, hole: (i32, i32)) {
    field.clear();
    for j in 0..crate::sim::tuning::GRID_N {
        for i in 0..crate::sim::tuning::GRID_N {
            if (i, j) == hole {
                continue;
            }
            field.set(i, j, k, block(50));
        }
    }
}
