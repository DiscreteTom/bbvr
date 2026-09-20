//! Headless tests for the rule set, split by what they exercise.
//!
//! The rules live in `src/sim`, so the whole game can be played thousands of
//! times a second without a renderer. These tests are how the design's numbers
//! are checked: the grid and its layers in [`field`], ball flight and devices in
//! [`flight`], the aim line in [`aim`], and whole runs in [`run`].

use super::balls::{self, Ball};
use super::devices::{self, Device, AXIS_X, AXIS_Z};
use super::grid::{self, Block, Corner, Entry, Field, Shape};
use super::tuning::*;
use super::{BallType, Element, Event, Sim, State};
use glam::Vec3;

mod aim;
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

/// A full layer with one hole punched in it, at `(i, j, k)`.
fn wall_with_hole(field: &mut Field, k: i32, hole: &[(i32, i32)]) {
    field.clear();
    for j in 0..GRID_H {
        for i in 0..GRID_W {
            if hole.contains(&(i, j)) {
                continue;
            }
            field.set(i, j, k, block(50));
        }
    }
}

/// Put a wall with a one-cell hole at layer `k`, fire along -z from layer
/// `start_k`, and report the layer the ball has reached after `steps`.
fn fly_through(k: i32, i: i32, j: i32, start_k: i32, ball: BallType, steps: i32) -> i32 {
    let mut field = Field::new();
    let mut rng = super::Rng::new(3);
    wall_with_hole(&mut field, k, &[(i, j)]);
    let mut probe = Ball::with_ball_type(grid::cell_center(i, j, start_k), Vec3::NEG_Z, ball);
    let mut events = Vec::new();
    for _ in 0..steps {
        balls::step_ball(
            &mut field,
            &mut probe,
            ball.speed() * STEP,
            &mut rng,
            &mut events,
        );
    }
    grid::cell_at(probe.pos).2
}

/// Let a round finish: the balls resolve, and any solo entrance the new layer
/// brought plays out, leaving the run ready for the next shot.
fn settle(sim: &mut Sim) {
    let mut guard = 0;
    while matches!(sim.state, State::Resolving | State::Beat) {
        sim.update(STEP);
        guard += 1;
        assert!(guard < 400_000, "the round never finished");
    }
}
