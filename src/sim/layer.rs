//! Building the field: the seed core it starts from, and the plane every round
//! adds to one of its faces.
//!
//! A plane is placed with a pattern rather than per-cell randomness, so it
//! reads as a structure and not as noise, and it is never a wall: corridors are
//! carved through it after the blocks are down, because a plane with no line
//! through it is a dead plane.

use super::devices::Device;
use super::face::Face;
use super::grid::{layer_hit_points, Block, Entry, Field};
use super::rng::Rng;
use super::tuning::*;

/// What one generated plane contained, for the view and for tests.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct LayerGen {
    pub blocks: i32,
    pub pickups: i32,
    pub lasers: i32,
    pub scramblers: i32,
}

/// How much of the seed core is solid.
///
/// The core is the first thing the player can see through the window and the
/// first thing a shot can reach, so it starts solid: a first shot that misses
/// everything teaches the wrong lesson.
const SEED_FILL: f32 = 1.0;

impl Field {
    /// Fill the seed core: the small block of material in the middle of the
    /// field's own room that the whole field grows from.
    pub fn seed_core(&mut self, rng: &mut Rng) {
        let bounds = self.bounds();
        let mut placed = 0;
        for k in bounds.min.2..=bounds.max.2 {
            for j in bounds.min.1..=bounds.max.1 {
                for i in bounds.min.0..=bounds.max.0 {
                    if noise(i, j, k, 0) < SEED_FILL {
                        self.set(i, j, k, Entry::Block(seed_block()));
                        placed += 1;
                    }
                }
            }
        }
        if placed == 0 {
            // A run with nothing to shoot at is not a run.
            let (i, j, k) = (bounds.min.0, bounds.min.1, bounds.min.2);
            self.set(i, j, k, Entry::Block(seed_block()));
        }
        let _ = rng;
    }

    /// The cells the next plane would occupy on `face`.
    pub fn plane_cells(&self, face: Face) -> Vec<(i32, i32, i32)> {
        let at = self.next_plane_on(face);
        let axis = face.axis();
        let along = match axis {
            0 => at.0,
            1 => at.1,
            _ => at.2,
        };
        self.slice_cells(axis, along)
    }

    /// Generate the plane for `ordinal` on `face`, and grow the field onto it.
    pub fn extend(&mut self, face: Face, ordinal: u32, rng: &mut Rng) -> LayerGen {
        let mut stats = LayerGen::default();
        let cells = self.plane_cells(face);
        self.fill_cells(face.axis(), &cells, ordinal, rng, &mut stats);
        self.grow_onto(face);
        stats
    }

    /// Fill an empty plane inside the box: the field grows back into a gap the
    /// player cleared rather than spreading any further. The box does not move,
    /// so the plane is the box's own cross-section and never the whole room.
    pub fn fill_inside(&mut self, axis: usize, at: i32, ordinal: u32, rng: &mut Rng) -> LayerGen {
        let mut stats = LayerGen::default();
        let cells = self.slice_cells(axis, at);
        self.fill_cells(axis, &cells, ordinal, rng, &mut stats);
        stats
    }

    /// Fill one plane: the cells it covers, and the axis it lies on (which is
    /// what the corridors run across).
    fn fill_cells(
        &mut self,
        axis: usize,
        cells: &[(i32, i32, i32)],
        ordinal: u32,
        rng: &mut Rng,
        stats: &mut LayerGen,
    ) {
        let hp = layer_hit_points(ordinal);
        for cell in cells {
            self.set(cell.0, cell.1, cell.2, Entry::Empty);
        }
        if cells.is_empty() {
            return;
        }

        // Devices first: a device occupies a cell, so no block may take it.
        // The ball pickup is guaranteed — it is the player's power curve, and
        // every plane has to carry one — so it goes down before the lasers and
        // scramblers, which are only ever a find.
        if self.place_device(cells, rng, Device::BallPickup) {
            stats.pickups += 1;
        }

        // A plane usually carries no laser and no scrambler at all, and the two
        // of them together never take more than `DEVICES_PER_PLANE_MAX` cells.
        // Two cells stay back for the pickup and for a block, so even the
        // smallest plane still arrives with something in it.
        let spare = (cells.len() as i32 - 2).max(0) as u32;
        let devices = roll_device_count(rng).min(spare);
        for _ in 0..devices {
            let device = if rng.bool_with(LASER_SHARE) {
                Device::laser(rng)
            } else {
                Device::scrambler()
            };
            if !self.place_device(cells, rng, device) {
                break;
            }
            match device {
                Device::Laser { .. } => stats.lasers += 1,
                _ => stats.scramblers += 1,
            }
        }

        for cell in cells {
            if !self.get(cell.0, cell.1, cell.2).is_empty() {
                continue;
            }
            if noise(cell.0, cell.1, cell.2, ordinal) < LAYER_FILL {
                self.set(cell.0, cell.1, cell.2, Entry::Block(Block { hp }));
                stats.blocks += 1;
            }
        }

        // However thin the noise left it, a plane is filled to a floor, so even
        // the first few planes read as structure rather than as a stray block.
        let floor = ((cells.len() as f32) * LAYER_FILL_FLOOR).ceil() as i32;
        if stats.blocks < floor && floor > 0 {
            let wanted = (floor - stats.blocks) as usize;
            let stride = (cells.len() / wanted.max(1)).max(1);
            for cell in cells.iter().step_by(stride) {
                if stats.blocks >= floor {
                    break;
                }
                if !self.get(cell.0, cell.1, cell.2).is_empty() {
                    continue;
                }
                self.set(cell.0, cell.1, cell.2, Entry::Block(Block { hp }));
                stats.blocks += 1;
            }
        }

        // Carve corridors: a plane with no guaranteed opening is a dead plane.
        // Both corridor axes run across the plane, so an opening always reaches
        // from one edge of the plane to the other.
        let (across, along) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let corridors = if cells.len() >= 6 {
            rng.range(CORRIDORS_MIN, CORRIDORS_MAX)
        } else {
            // A plane this small is mostly holes already.
            0
        };
        for corridor in 0..corridors {
            // The lane has to fall inside this plane's own cross-section, which
            // is only as wide as the field has grown so far.
            let line = if corridor % 2 == 0 { across } else { along };
            let (lo, hi) = cells
                .iter()
                .map(|cell| cell_of(*cell, line))
                .fold((i32::MAX, i32::MIN), |(lo, hi), value| {
                    (lo.min(value), hi.max(value))
                });
            let lane = rng.range(lo, hi);
            for cell in cells {
                if cell_of(*cell, line) != lane {
                    continue;
                }
                if matches!(self.get(cell.0, cell.1, cell.2), Entry::Block(_)) {
                    self.set(cell.0, cell.1, cell.2, Entry::Empty);
                    stats.blocks -= 1;
                }
            }
        }

        // A plane that the noise and the corridors between them left empty is
        // not a plane at all: the field is a structure, so it always arrives
        // with at least something in it.
        if stats.blocks == 0 {
            if let Some(cell) = cells
                .iter()
                .find(|cell| self.get(cell.0, cell.1, cell.2).is_empty())
            {
                self.set(cell.0, cell.1, cell.2, Entry::Block(Block { hp }));
                stats.blocks = 1;
            }
        }
    }

    /// Put a device somewhere free in this plane. Returns whether it landed.
    fn place_device(&mut self, cells: &[(i32, i32, i32)], rng: &mut Rng, device: Device) -> bool {
        if cells.is_empty() {
            return false;
        }
        // A few random tries, so a device does not always sit in the same
        // corner, then a scan: one that has anywhere to stand always lands, so
        // the guaranteed pickup can never be lost to an unlucky roll.
        for _ in 0..12 {
            let cell = cells[rng.range(0, cells.len() as i32 - 1) as usize];
            if self.get(cell.0, cell.1, cell.2).is_empty() {
                self.set(cell.0, cell.1, cell.2, Entry::Device(device));
                return true;
            }
        }
        let Some(cell) = cells
            .iter()
            .find(|cell| self.get(cell.0, cell.1, cell.2).is_empty())
        else {
            return false;
        };
        self.set(cell.0, cell.1, cell.2, Entry::Device(device));
        true
    }
}

/// How many lasers and scramblers one plane carries between them: usually none,
/// and never more than [`DEVICES_PER_PLANE_MAX`].
fn roll_device_count(rng: &mut Rng) -> u32 {
    if !rng.bool_with(DEVICE_PLANE_CHANCE) {
        return 0;
    }
    let mut count = 1;
    while count < DEVICES_PER_PLANE_MAX && rng.bool_with(DEVICE_EXTRA_CHANCE) {
        count += 1;
    }
    count
}

fn seed_block() -> Block {
    Block { hp: 1 }
}

fn cell_of(cell: (i32, i32, i32), axis: usize) -> i32 {
    match axis {
        0 => cell.0,
        1 => cell.1,
        _ => cell.2,
    }
}

/// Smoothed value noise in `0.0..1.0`: low frequency blobs plus fine detail, so
/// a plane reads as clusters with tunnels rather than as per-cell speckle.
pub fn noise(i: i32, j: i32, k: i32, seed: u32) -> f32 {
    let coarse = hash01((i >> 1) * 7 + (j >> 1) * 13 + (k >> 1) * 19, seed);
    let fine = hash01(i * 31 + j * 17 + k * 43, seed);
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
