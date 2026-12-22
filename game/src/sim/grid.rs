//! The cube grid: what stands where, and where a cell sits in the cube's own
//! space.
//!
//! Every axis is [`GRID_N`](super::tuning::GRID_N) cells long, and the cube is
//! centred on the origin of its own space, so the whole container can be turned
//! about its middle without moving the grid.
//!
//! The container has two layers. The **inner container** is the box of cells the field
//! grows in: blocks and devices live there and nowhere else. The **outer
//! layer** is the [`SHELL`](super::tuning::SHELL) cell thick shell around it,
//! and the field never grows into it — it is the ball's own flight space, one
//! clear cell between the field and the container's wall on every side.
//!
//! Nothing here is aware of a box or a plane. The field is a flat lattice of
//! cells: a block or a device stands in a cell, or the cell is empty, and the
//! run is over when no cell of the inner container is empty any more.

use glam::Vec3;

use super::devices::Device;
use super::face::Face;
use super::tuning::*;

/// One block. Every block is a cube filling its cell, and every block is the
/// same material: what a block is, is its hit points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    /// Hit points left. A block arrives with as many as the ordinal of the
    /// round it was scattered in, and never gains any back.
    pub hp: i32,
}

/// What occupies a cell.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Entry {
    #[default]
    Empty,
    Block(Block),
    Device(Device),
}

impl Entry {
    pub fn is_empty(&self) -> bool {
        matches!(self, Entry::Empty)
    }

    pub fn block(&self) -> Option<Block> {
        match self {
            Entry::Block(b) => Some(*b),
            _ => None,
        }
    }

    pub fn device(&self) -> Option<Device> {
        match self {
            Entry::Device(device) => Some(*device),
            _ => None,
        }
    }
}

/// Hit points a block gets when it is scattered in batch `ordinal`: one more
/// than the batch before it, up to [`BLOCK_HP_MAX`].
///
/// The ordinal counts every batch the run has scattered, so a block that lands
/// in a cell the player had cleared arrives as tough as the round it lands in,
/// not as tough as whatever stood there before.
pub fn batch_hit_points(ordinal: u32) -> i32 {
    ordinal.min(BLOCK_HP_MAX as u32) as i32
}

/// Blocks one scatter drops, against the batch `ordinal`: [`BLOCKS_PER_ROUND`]
/// for the run's first [`BLOCKS_DOUBLE_EVERY`] rounds, then doubled every
/// [`BLOCKS_DOUBLE_EVERY`] rounds after that, up to [`BLOCKS_PER_ROUND_MAX`].
///
/// The ordinal counts every batch the run has scattered, with the seed core as
/// batch 1, so `ordinal - 1` rounds have been played when this scatter lands. A
/// flat [`BLOCKS_PER_ROUND`] a round would take the container's 1000 cells about 125
/// rounds to fill; the doubling brings that down to a few dozen, so the field
/// crowds while the player is still playing it.
pub fn blocks_per_round(ordinal: u32) -> i32 {
    // The round this scatter follows: the seed core is batch 1, not a round.
    let rounds = ordinal.saturating_sub(1);
    let doublings = rounds.saturating_sub(1) / BLOCKS_DOUBLE_EVERY;
    BLOCKS_PER_ROUND << doublings.min(BLOCKS_DOUBLINGS)
}

/// Cell index to flat index.
pub fn idx(i: i32, j: i32, k: i32) -> usize {
    ((k * GRID_N + j) * GRID_N + i) as usize
}

/// The cell a flat index stands for: the inverse of [`idx`].
pub fn cell_of(at: usize) -> (i32, i32, i32) {
    let n = GRID_N as usize;
    (
        (at % n) as i32,
        ((at / n) % n) as i32,
        (at / (n * n)) as i32,
    )
}

pub fn in_bounds(i: i32, j: i32, k: i32) -> bool {
    (0..GRID_N).contains(&i) && (0..GRID_N).contains(&j) && (0..GRID_N).contains(&k)
}

/// Whether a cell is in the inner container: the box of the container the field grows in.
///
/// The container is one layer bigger than this on every side, and that outer layer
/// is never grown into. It is what a ball has left to fly in once the field has
/// reached its own wall, so a run that is nearly over still has somewhere to
/// bounce.
pub fn in_field(i: i32, j: i32, k: i32) -> bool {
    (INNER_MIN..=INNER_MAX).contains(&i)
        && (INNER_MIN..=INNER_MAX).contains(&j)
        && (INNER_MIN..=INNER_MAX).contains(&k)
}

/// Position of a cell's minimum corner, in the cube's own space.
pub fn cell_min(i: i32, j: i32, k: i32) -> Vec3 {
    LOCAL_MIN + Vec3::new(i as f32, j as f32, k as f32) * CELL
}

/// Position of a cell's centre, in the cube's own space.
pub fn cell_center(i: i32, j: i32, k: i32) -> Vec3 {
    cell_min(i, j, k) + Vec3::splat(CELL * 0.5)
}

/// Distance along `dir` to the next grid plane at or past `coord`.
///
/// Grid planes are where a ball meets a cell face, so both the ball stepper and
/// the aim line walk the cube by stepping from one to the next.
pub fn next_plane(coord: f32, dir: f32, origin: f32) -> f32 {
    const EPSILON: f32 = 1e-4;
    if dir > EPSILON {
        let m = ((coord - origin) / CELL).floor() + 1.0;
        (origin + m * CELL - coord) / dir
    } else if dir < -EPSILON {
        let m = ((coord - origin) / CELL).ceil() - 1.0;
        (origin + m * CELL - coord) / dir
    } else {
        f32::INFINITY
    }
}

/// Cell containing a position in the cube's own space. Positions outside the
/// cube give out-of-range indices, which the ball stepper reads as a face.
pub fn cell_at(p: Vec3) -> (i32, i32, i32) {
    const EPS: f32 = 1e-5;
    (
        (((p.x - LOCAL_MIN) / CELL) + EPS).floor() as i32,
        (((p.y - LOCAL_MIN) / CELL) + EPS).floor() as i32,
        (((p.z - LOCAL_MIN) / CELL) + EPS).floor() as i32,
    )
}

/// The face of the cube a step crossed when the probe landed outside the grid,
/// if it did.
///
/// The axis the step crossed decides which face it met, unless the crossing
/// landed exactly on an edge and the probe came out of the cube on another axis
/// as well.
pub fn crossed_face(i: i32, j: i32, k: i32, axis: u8) -> Option<Face> {
    use super::devices::{AXIS_X, AXIS_Y};

    let coords = [i, j, k];
    let crossed = match axis {
        AXIS_X => 0,
        AXIS_Y => 1,
        _ => 2,
    };
    if !(0..GRID_N).contains(&coords[crossed]) {
        return Some(Face::from_axis_sign(
            crossed,
            if coords[crossed] < 0 { -1 } else { 1 },
        ));
    }
    for other in 0..3 {
        if !(0..GRID_N).contains(&coords[other]) {
            return Some(Face::from_axis_sign(
                other,
                if coords[other] < 0 { -1 } else { 1 },
            ));
        }
    }
    None
}

/// The field: every cell in the cube, and what stands in it.
#[derive(Clone)]
pub struct Field {
    cells: Vec<Entry>,
}

impl Default for Field {
    fn default() -> Self {
        Self::new()
    }
}

impl Field {
    pub fn new() -> Self {
        Self {
            cells: vec![Entry::Empty; (GRID_N * GRID_N * GRID_N) as usize],
        }
    }

    /// Every empty cell of the inner container.
    ///
    /// Only the inner container counts: the layer around it is the ball's own flight
    /// space, and nothing is ever placed there. This is where the generator
    /// picks a cell for a block or a device from.
    pub fn empty_cells(&self) -> Vec<(i32, i32, i32)> {
        let mut out = Vec::new();
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    if self.get(i, j, k).is_empty() {
                        out.push((i, j, k));
                    }
                }
            }
        }
        out
    }

    /// Whether the container is full: every cell of the inner container holds a block or
    /// a device, so there is nowhere left for the field to stand.
    ///
    /// This is the run's one ending. The outer layer never counts: it is the
    /// ball's own container, and the field never enters it.
    pub fn is_full(&self) -> bool {
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    if self.get(i, j, k).is_empty() {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn get(&self, i: i32, j: i32, k: i32) -> Entry {
        if !in_bounds(i, j, k) {
            return Entry::Empty;
        }
        self.cells[idx(i, j, k)]
    }

    /// Every cell, in [`idx`] order. The view diffs this against what it last
    /// drew, which covers damage, destruction and a whole round of new blocks
    /// in one pass.
    pub fn entries(&self) -> &[Entry] {
        &self.cells
    }

    pub fn set(&mut self, i: i32, j: i32, k: i32, entry: Entry) {
        if in_bounds(i, j, k) {
            let at = idx(i, j, k);
            self.cells[at] = entry;
        }
    }

    /// Damage a block in place. Returns `true` when it shattered.
    pub fn damage(&mut self, i: i32, j: i32, k: i32) -> bool {
        let Some(Block { hp }) = self.get(i, j, k).block() else {
            return false;
        };
        if hp <= 1 {
            self.set(i, j, k, Entry::Empty);
            true
        } else {
            self.set(i, j, k, Entry::Block(Block { hp: hp - 1 }));
            false
        }
    }

    pub fn count_blocks(&self) -> usize {
        self.cells
            .iter()
            .filter(|entry| matches!(entry, Entry::Block(_)))
            .count()
    }

    /// How many ball pickups are still standing in the container. A pickup already
    /// collected has left its cell, and its ball has joined the magazine.
    pub fn count_pickups(&self) -> usize {
        self.cells
            .iter()
            .filter(|entry| matches!(entry, Entry::Device(Device::BallPickup)))
            .count()
    }

    /// How many cells of the inner container hold something — a block or a device.
    /// The container is full when this reaches [`CONTAINER_CAPACITY`](super::tuning::CONTAINER_CAPACITY).
    pub fn count_filled(&self) -> usize {
        let mut filled = 0;
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    filled += (!self.get(i, j, k).is_empty()) as usize;
                }
            }
        }
        filled
    }

    pub fn clear(&mut self) {
        self.cells.fill(Entry::Empty);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_container_is_a_cube() {
        assert_eq!(
            GRID_N * GRID_N * GRID_N,
            (Field::new().entries().len()) as i32
        );
        assert!((CUBE_SIDE - GRID_N as f32 * CELL).abs() < 1e-6);
        assert!((CUBE_HALF * 2.0 - CUBE_SIDE).abs() < 1e-6);
    }

    #[test]
    fn the_inner_container_is_one_layer_inside_the_container() {
        assert_eq!(INNER_N, GRID_N - 2 * SHELL, "one layer on every side");
        assert_eq!((INNER_MIN, INNER_MAX), (SHELL, GRID_N - 1 - SHELL));
        for i in 0..GRID_N {
            assert_eq!(
                in_field(i, INNER_MIN, INNER_MIN),
                (INNER_MIN..=INNER_MAX).contains(&i),
                "the field's container is the inner cells on every axis, cell {i} included"
            );
        }
        assert!(
            !in_field(0, 0, 0) && !in_field(GRID_N - 1, GRID_N - 1, GRID_N - 1),
            "the container's own corners are the ball's, not the field's"
        );
    }

    #[test]
    fn cell_indices_round_trip_through_cube_space() {
        for k in 0..GRID_N {
            for j in 0..GRID_N {
                for i in 0..GRID_N {
                    let center = cell_center(i, j, k);
                    assert_eq!(cell_at(center), (i, j, k), "centre of ({i},{j},{k})");
                }
            }
        }
    }

    #[test]
    fn the_far_corner_of_the_grid_sits_on_the_cube_s_face() {
        let corner = cell_min(0, 0, 0);
        assert!((corner - Vec3::splat(LOCAL_MIN)).length() < 1e-6);
        let far = cell_min(GRID_N - 1, GRID_N - 1, GRID_N - 1) + Vec3::splat(CELL);
        assert!((far - Vec3::splat(CUBE_HALF)).length() < 1e-6);
    }

    #[test]
    fn hit_points_climb_one_a_batch_up_to_the_ceiling() {
        assert_eq!(batch_hit_points(1), 1, "the seed core is the first batch");
        assert_eq!(batch_hit_points(2), 2);
        assert_eq!(batch_hit_points(6), 6);
        assert_eq!(batch_hit_points(24), 24);
        assert_eq!(batch_hit_points(98), 98);
        assert_eq!(batch_hit_points(99), BLOCK_HP_MAX);
        assert_eq!(batch_hit_points(100), BLOCK_HP_MAX, "the cap holds");
        assert_eq!(batch_hit_points(240), BLOCK_HP_MAX);
    }

    /// The scatter doubles every ten rounds and then holds: a flat eight against
    /// 1000 cells is a hundred-odd rounds, so the growth has to accelerate.
    #[test]
    fn the_scatter_doubles_every_ten_rounds_and_then_holds() {
        // The seed core is batch 1, so a round's own scatter is its number + 1.
        let blocks = |round: u32| blocks_per_round(round + 1);
        assert_eq!(blocks(1), BLOCKS_PER_ROUND, "round 1 opens at eight");
        assert_eq!(
            blocks(10),
            BLOCKS_PER_ROUND,
            "the first ten rounds are flat"
        );
        assert_eq!(
            blocks(11),
            BLOCKS_PER_ROUND * 2,
            "the tier turns at round 11"
        );
        assert_eq!(blocks(20), BLOCKS_PER_ROUND * 2);
        assert_eq!(blocks(21), BLOCKS_PER_ROUND * 4);
        assert_eq!(blocks(31), BLOCKS_PER_ROUND * 8);
        assert_eq!(blocks(41), BLOCKS_PER_ROUND_MAX);
        assert_eq!(blocks(200), BLOCKS_PER_ROUND_MAX, "and the cap holds");
    }

    #[test]
    fn the_container_is_full_only_when_every_inner_cell_is_taken() {
        let mut field = Field::new();
        assert!(!field.is_full(), "an empty container is not full");
        assert_eq!(field.empty_cells().len(), CONTAINER_CAPACITY);
        assert_eq!(field.count_filled(), 0);

        // Fill every inner cell but one.
        let mut last = None;
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    if (i, j, k) == (INNER_MAX, INNER_MAX, INNER_MAX) {
                        last = Some((i, j, k));
                        continue;
                    }
                    field.set(i, j, k, Entry::Block(Block { hp: 1 }));
                }
            }
        }
        assert!(!field.is_full(), "one free cell still leaves space to grow");
        assert_eq!(field.count_filled(), CONTAINER_CAPACITY - 1);
        assert_eq!(field.empty_cells(), vec![last.unwrap()]);

        let (i, j, k) = last.unwrap();
        field.set(i, j, k, Entry::Block(Block { hp: 1 }));
        assert!(
            field.is_full(),
            "with the last cell taken the container is full"
        );
        assert_eq!(field.count_filled(), CONTAINER_CAPACITY);
        assert!(field.empty_cells().is_empty());
    }

    /// The outer layer is the ball's own container, so filling it never makes the
    /// field full: only the inner container counts.
    #[test]
    fn the_outer_layer_never_counts_toward_the_container_being_full() {
        let mut field = Field::new();
        for k in 0..GRID_N {
            for j in 0..GRID_N {
                for i in 0..GRID_N {
                    if !in_field(i, j, k) {
                        field.set(i, j, k, Entry::Block(Block { hp: 1 }));
                    }
                }
            }
        }
        assert!(
            !field.is_full(),
            "a full outer layer is not a full container"
        );
        assert_eq!(
            field.empty_cells().len(),
            CONTAINER_CAPACITY,
            "the container's own inner cells are what count"
        );
    }
}
