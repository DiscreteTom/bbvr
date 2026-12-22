//! Building the field: the seed core it starts from, and the blocks and devices
//! every round scatters into the container.
//!
//! There is no plane and no box. The field is a lattice of cells, and the round
//! drops its own content into empty cells picked at random wherever they are in
//! the inner container. The container fills the longer a run goes on, whatever the player
//! does with it: clearing a cell buys it back only until the next scatter wants
//! it again.

use super::devices::{Device, EnabledDevices};
use super::grid::{batch_hit_points, blocks_per_round, Block, Entry, Field};
use super::rng::Rng;
use super::tuning::*;

/// What one round's scatter put into the container, for the view and for tests.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct RoundGen {
    pub blocks: i32,
    pub pickups: i32,
    pub lasers: i32,
    pub scramblers: i32,
    pub golden: i32,
}

impl Field {
    /// Put the seed core down: a [`SEED_SIDE`]-blocks-on-a-side lattice in the
    /// middle of the inner container, with [`SEED_GAP`] empty cells between its
    /// blocks on every axis. It is the first thing the run has to shoot, and
    /// every block of it is [`batch_hit_points`] for batch 1.
    pub fn seed_core(&mut self) {
        let span = SEED_SIDE + (SEED_SIDE - 1) * SEED_GAP;
        let low = INNER_MIN + (INNER_N - span) / 2;
        let step = SEED_GAP + 1;
        let hp = batch_hit_points(1);
        for k in 0..SEED_SIDE {
            let k = low + k * step;
            for j in 0..SEED_SIDE {
                let j = low + j * step;
                for i in 0..SEED_SIDE {
                    let i = low + i * step;
                    self.set(i, j, k, Entry::Block(Block { hp }));
                }
            }
        }
    }

    /// Scatter one round's content into the container's empty cells: blocks of the
    /// round's own hit points, a ball pickup while the run still has space for
    /// one, and up to [`DEVICES_PER_ROUND_MAX`] lasers and scramblers, every one
    /// of them in a random cell of the inner container.
    ///
    /// If the container has fewer empty cells left than the round wants to use, the
    /// scatter fills what it can: the round that fills the last cell is the
    /// round the run ends on, and the stats say what actually landed.
    pub fn scatter(&mut self, ordinal: u32, rng: &mut Rng, with_pickup: bool) -> RoundGen {
        self.scatter_with(
            blocks_per_round(ordinal),
            ordinal,
            rng,
            with_pickup,
            EnabledDevices::ALL,
        )
    }

    /// Scatter a fixed number of blocks, using the same device and pickup rules
    /// as arcade.
    pub fn scatter_fixed(
        &mut self,
        blocks: i32,
        ordinal: u32,
        rng: &mut Rng,
        with_pickup: bool,
    ) -> RoundGen {
        self.scatter_with(blocks, ordinal, rng, with_pickup, EnabledDevices::ALL)
    }

    pub fn scatter_with(
        &mut self,
        blocks: i32,
        ordinal: u32,
        rng: &mut Rng,
        with_pickup: bool,
        enabled: EnabledDevices,
    ) -> RoundGen {
        let mut stats = RoundGen::default();
        let mut free = self.empty_cells();

        // Devices first: a device occupies a cell, so no block may take it. The
        // ball pickup goes down before the lasers and scramblers, which are only
        // ever a find, while the magazine is still below its maximum.
        if with_pickup {
            let Some(cell) = take_random(&mut free, rng) else {
                return stats;
            };
            self.set(cell.0, cell.1, cell.2, Entry::Device(Device::BallPickup));
            stats.pickups += 1;
        }
        let devices = roll_device_count(rng, enabled);
        for _ in 0..devices {
            let Some(cell) = take_random(&mut free, rng) else {
                break;
            };
            let device = if enabled.laser && (!enabled.scrambler || rng.bool_with(LASER_SHARE)) {
                Device::laser(rng)
            } else {
                Device::scrambler()
            };
            match device {
                Device::Laser { .. } => stats.lasers += 1,
                _ => stats.scramblers += 1,
            }
            self.set(cell.0, cell.1, cell.2, Entry::Device(device));
        }

        // The mystery ball is independent of the optional laser/scrambler
        // filter: it is a future-content placeholder, not a device the player
        // can currently switch on.
        if rng.bool_with(GOLDEN_DEVICE_CHANCE) {
            if let Some(cell) = take_random(&mut free, rng) {
                self.set(cell.0, cell.1, cell.2, Entry::Device(Device::golden()));
                stats.golden += 1;
            }
        }

        // Then the round's blocks, at the round's own hit points.
        let hp = batch_hit_points(ordinal);
        for _ in 0..blocks {
            let Some(cell) = take_random(&mut free, rng) else {
                break;
            };
            self.set(cell.0, cell.1, cell.2, Entry::Block(Block { hp }));
            stats.blocks += 1;
        }
        stats
    }
}

/// Take one cell out of the free list at random, or `None` when the container has
/// nothing left to give.
fn take_random(free: &mut Vec<(i32, i32, i32)>, rng: &mut Rng) -> Option<(i32, i32, i32)> {
    if free.is_empty() {
        return None;
    }
    let pick = rng.range(0, free.len() as i32 - 1) as usize;
    Some(free.swap_remove(pick))
}

/// How many lasers and scramblers one round scatters between them: usually
/// none, and never more than [`DEVICES_PER_ROUND_MAX`].
fn roll_device_count(rng: &mut Rng, enabled: EnabledDevices) -> u32 {
    if !enabled.any() {
        return 0;
    }
    if !rng.bool_with(DEVICE_ROUND_CHANCE) {
        return 0;
    }
    let mut count = 1;
    while count < DEVICES_PER_ROUND_MAX && rng.bool_with(DEVICE_EXTRA_CHANCE) {
        count += 1;
    }
    count
}
