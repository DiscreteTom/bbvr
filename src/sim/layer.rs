//! Building a layer: what stands in the new plane at the far end of the room.
//!
//! A layer is placed with a pattern rather than per-cell randomness, so it
//! reads as a structure and not as noise, and it is never a wall: corridors are
//! carved through it after the blocks are down, because a layer with no line
//! through it is a dead layer.

use super::devices::Device;
use super::grid::{is_spike_layer, layer_hit_points, Block, Corner, Entry, Field, Shape};
use super::rng::Rng;
use super::tuning::*;

/// What one generated layer contained, for the view and for tests.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct LayerGen {
    pub blocks: i32,
    pub pickups: i32,
    pub coins: i32,
    pub lasers: i32,
    pub scramblers: i32,
}

impl Field {
    /// Seed the opening field: `FIELD_DEPTH` layers stacked at the far end.
    pub fn seed_opening_field(&mut self, rng: &mut Rng) {
        let first = Self::spawn_layer_index() - FIELD_DEPTH as i32 + 1;
        for n in 0..FIELD_DEPTH {
            let k = first + n as i32;
            let mut scratch = LayerGen::default();
            self.fill_layer(k, n + 1, rng, &mut scratch);
        }
    }

    /// Generate the layer for `ordinal` at the far end of the room.
    pub fn generate_layer(&mut self, ordinal: u32, rng: &mut Rng) -> LayerGen {
        let k = Self::spawn_layer_index();
        let mut stats = LayerGen::default();
        self.fill_layer(k, ordinal, rng, &mut stats);
        stats
    }

    fn fill_layer(&mut self, k: i32, ordinal: u32, rng: &mut Rng, stats: &mut LayerGen) {
        let hp = layer_hit_points(ordinal);
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                self.set(i, j, k, Entry::Empty);
            }
        }

        // Devices first: a device occupies a cell, so no block may take it.
        if ordinal % LASER_EVERY == 0 {
            let laser = Device::laser(rng);
            if self.place_device(k, rng, laser) {
                stats.lasers += 1;
            }
        }
        if ordinal % SCRAMBLER_EVERY == 0 && self.place_device(k, rng, Device::Scrambler) {
            stats.scramblers += 1;
        }
        if rng.bool_with(COIN_CHANCE) && self.place_device(k, rng, Device::Coin) {
            stats.coins += 1;
        }
        // The ball pickup is guaranteed: it is the player's power curve.
        if self.place_device(k, rng, Device::BallPickup) {
            stats.pickups += 1;
        }

        for j in 0..GRID_H {
            for i in 0..GRID_W {
                if self.get(i, j, k).is_empty() && noise(i, j, ordinal) < LAYER_FILL {
                    let shape = if ordinal >= CUT_CUBE_FROM && rng.unit() < CUT_CUBE_SHARE {
                        Shape::Cut {
                            corner: Corner::roll(rng),
                        }
                    } else {
                        Shape::Full
                    };
                    self.set(
                        i,
                        j,
                        k,
                        Entry::Block(Block {
                            hp,
                            max_hp: hp,
                            shape,
                            spike: is_spike_layer(ordinal),
                        }),
                    );
                    stats.blocks += 1;
                }
            }
        }

        // Carve corridors: a layer with no guaranteed opening is a dead layer.
        let corridors = rng.range(CORRIDORS_MIN, CORRIDORS_MAX);
        for c in 0..corridors {
            if c % 2 == 0 {
                let j = rng.range(0, GRID_H - 1);
                for i in 0..GRID_W {
                    if matches!(self.get(i, j, k), Entry::Block(_)) {
                        self.set(i, j, k, Entry::Empty);
                        stats.blocks -= 1;
                    }
                }
            } else {
                let i = rng.range(0, GRID_W - 1);
                for j in 0..GRID_H {
                    if matches!(self.get(i, j, k), Entry::Block(_)) {
                        self.set(i, j, k, Entry::Empty);
                        stats.blocks -= 1;
                    }
                }
            }
        }
    }

    /// Put a device somewhere free in layer `k`. Returns whether it landed.
    fn place_device(&mut self, k: i32, rng: &mut Rng, device: Device) -> bool {
        for _ in 0..24 {
            let i = rng.range(0, GRID_W - 1);
            let j = rng.range(0, GRID_H - 1);
            if self.get(i, j, k).is_empty() {
                self.set(i, j, k, Entry::Device(device));
                return true;
            }
        }
        false
    }
}

/// Smoothed value noise in `0.0..1.0`: low frequency blobs plus fine detail, so
/// a layer reads as clusters with tunnels rather than as per-cell speckle.
pub fn noise(i: i32, j: i32, seed: u32) -> f32 {
    let coarse = hash01((i >> 1) * 7 + (j >> 1) * 13, seed);
    let fine = hash01(i * 31 + j * 17, seed);
    coarse * 0.62 + fine * 0.38
}

fn hash01(a: i32, seed: u32) -> f32 {
    let mut h = (a as u32)
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(seed.wrapping_mul(0x85EB_CA6B));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2545_F491);
    h ^= h >> 13;
    (h & 0xFFFF) as f32 / 65535.0
}
