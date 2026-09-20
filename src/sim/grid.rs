//! The grid: what stands where, how a layer is generated, and how the field
//! advances.

use glam::Vec3;

use super::devices::Device;
use super::rng::Rng;
use super::tuning::*;

/// Which corner of a cell a cut block has had sliced off.
///
/// Each axis is `-1` for the low side of the cell and `1` for the high side, so
/// the eight corners of a cube have eight names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Corner {
    pub x: i8,
    pub y: i8,
    pub z: i8,
}

impl Corner {
    /// A corner picked at random, so a layer's cuts do not all run one way.
    pub fn roll(rng: &mut Rng) -> Self {
        let pick = |rng: &mut Rng| if rng.unit() < 0.5 { -1 } else { 1 };
        Self {
            x: pick(rng),
            y: pick(rng),
            z: pick(rng),
        }
    }

    /// Where this corner sits in the cell, as a point in `0.0..1.0`.
    pub fn local(self) -> Vec3 {
        let at = |sign: i8| if sign > 0 { 1.0 } else { 0.0 };
        Vec3::new(at(self.x), at(self.y), at(self.z))
    }

    /// The normal of the flat face the slice leaves behind, pointing into the
    /// block.
    pub fn slant_normal(self) -> Vec3 {
        Vec3::new(-self.x as f32, -self.y as f32, -self.z as f32)
            .normalize()
    }
}

/// The shape of a block, which is a gameplay property rather than decoration: a
/// cut block makes a line unreliable, and the player has to route around it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Shape {
    /// Every face is flat and aligned with the grid: a mirror.
    #[default]
    Full,
    /// One corner sliced off by a flat plane. A ball reaching the sliced corner
    /// is deflected at an angle instead of being mirrored.
    Cut { corner: Corner },
}

impl Shape {
    pub fn is_cut(&self) -> bool {
        matches!(self, Shape::Cut { .. })
    }
}

/// What a block is made of, in the four bands the player learns by ear.
///
/// Material is read from the hit points a block was *generated* with, so it
/// stays the same material as it is worn down: a dense block that has been
/// ground thin is still dense.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material {
    /// Warm, cheap and quick to break.
    Cheap,
    Mid,
    Dense,
    /// Cold, expensive and heavy.
    Heavy,
}

impl Material {
    /// The band a block generated with `max_hp` hit points belongs to.
    pub fn of(max_hp: i32) -> Self {
        match max_hp {
            ..=7 => Material::Cheap,
            8..=15 => Material::Mid,
            16..=30 => Material::Dense,
            _ => Material::Heavy,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Material::Cheap => "cheap",
            Material::Mid => "mid",
            Material::Dense => "dense",
            Material::Heavy => "heavy",
        }
    }
}

/// One block. Blocks differ in exactly two ways: shape and hit points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    pub hp: i32,
    /// Hit points it was generated with, so the view can show how worn it is.
    pub max_hp: i32,
    pub shape: Shape,
    /// Whether it came from a spike layer, whose material reads denser and
    /// colder than ordinary material of the same grade.
    pub spike: bool,
}

impl Block {
    /// What this block is made of.
    pub fn material(&self) -> Material {
        Material::of(self.max_hp)
    }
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
}

/// Hit points a block gets when it is generated as layer `ordinal`.
///
/// Layer `n` gets `n`, except every tenth layer which gets double.
pub fn layer_hit_points(ordinal: u32) -> i32 {
    if ordinal % SPIKE_EVERY == 0 {
        (ordinal * 2) as i32
    } else {
        ordinal as i32
    }
}

/// Layer `ordinal` is a spike layer.
pub fn is_spike_layer(ordinal: u32) -> bool {
    ordinal > 0 && ordinal % SPIKE_EVERY == 0
}

/// Cell index to flat index.
pub fn idx(i: i32, j: i32, k: i32) -> usize {
    ((k * GRID_H + j) * GRID_W + i) as usize
}

pub fn in_bounds(i: i32, j: i32, k: i32) -> bool {
    (0..GRID_W).contains(&i) && (0..GRID_H).contains(&j) && (0..GRID_D).contains(&k)
}

/// World position of a cell's minimum corner.
pub fn cell_min(i: i32, j: i32, k: i32) -> Vec3 {
    Vec3::new(
        X_MIN + i as f32 * CELL,
        Y_MIN + j as f32 * CELL,
        LAUNCH_Z - (k as f32 + 1.0) * CELL,
    )
}

/// World position of a cell's center.
pub fn cell_center(i: i32, j: i32, k: i32) -> Vec3 {
    cell_min(i, j, k) + Vec3::splat(CELL * 0.5)
}

/// How far a point sits from a block's sliced corner, in cell widths: `0` at
/// the corner itself and `1` on the flat face the slice left behind.
///
/// A block occupies the half of the cell where this is at least `1`. Below
/// that, the corner is gone, and a ball travelling there is in the notch rather
/// than in the block.
pub fn slice_depth(p: Vec3, cell_min: Vec3, corner: Corner) -> f32 {
    let local = (p - cell_min) / CELL;
    let from_corner = |v: f32, sign: i8| if sign > 0 { 1.0 - v } else { v };
    from_corner(local.x, corner.x) + from_corner(local.y, corner.y) + from_corner(local.z, corner.z)
}

/// The point on the flat face a slice left behind is where this depth is 1.
pub const SLICE_PLANE: f32 = 1.0;

/// Distance along `dir` to the next grid plane at or past `coord`.
///
/// Grid planes are where a ball meets a cell face, so both the ball stepper and
/// the aim line walk the room by stepping from one to the next.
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

/// Cell containing a world position. Out-of-room positions give out-of-range
/// indices, which the ball stepper treats as walls.
pub fn cell_at(p: Vec3) -> (i32, i32, i32) {
    const EPS: f32 = 1e-5;
    (
        (((p.x - X_MIN) / CELL) + EPS).floor() as i32,
        (((p.y - Y_MIN) / CELL) + EPS).floor() as i32,
        (((LAUNCH_Z - p.z) / CELL) + EPS).floor() as i32,
    )
}

/// The field: every cell in the room.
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
            cells: vec![Entry::Empty; (GRID_W * GRID_H * GRID_D) as usize],
        }
    }

    pub fn get(&self, i: i32, j: i32, k: i32) -> Entry {
        if !in_bounds(i, j, k) {
            return Entry::Empty;
        }
        self.cells[idx(i, j, k)]
    }

    /// Every cell, in [`idx`] order. The view diffs this against what it last
    /// drew, which covers damage, destruction and the whole field advancing in
    /// one pass.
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
        let Some(Block {
            hp,
            max_hp,
            shape,
            spike,
        }) = self.get(i, j, k).block()
        else {
            return false;
        };
        if hp <= 1 {
            self.set(i, j, k, Entry::Empty);
            true
        } else {
            self.set(
                i,
                j,
                k,
                Entry::Block(Block {
                    hp: hp - 1,
                    max_hp,
                    shape,
                    spike,
                }),
            );
            false
        }
    }

    pub fn count_blocks(&self) -> usize {
        self.cells
            .iter()
            .filter(|e| matches!(e, Entry::Block(_)))
            .count()
    }

    /// Blocks standing in the layer nearest the player.
    pub fn blocks_in_layer(&self, k: i32) -> usize {
        let mut n = 0;
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                if matches!(self.get(i, j, k), Entry::Block(_)) {
                    n += 1;
                }
            }
        }
        n
    }

    pub fn clear(&mut self) {
        self.cells.fill(Entry::Empty);
    }

    /// The nearest layer that holds any content, or `None` when the room is
    /// clear. This is the number the player is racing.
    pub fn nearest_occupied_layer(&self) -> Option<i32> {
        for k in 0..GRID_D {
            for j in 0..GRID_H {
                for i in 0..GRID_W {
                    if !self.get(i, j, k).is_empty() {
                        return Some(k);
                    }
                }
            }
        }
        None
    }

    /// Move everything one cell toward the player and report whether content
    /// crossed the launch plane.
    pub fn advance(&mut self) -> bool {
        let mut crossed = false;
        for k in 0..GRID_D {
            for j in 0..GRID_H {
                for i in 0..GRID_W {
                    if k == 0 && !self.get(i, j, 0).is_empty() {
                        crossed = true;
                    }
                }
            }
        }
        for k in 0..GRID_D - 1 {
            for j in 0..GRID_H {
                for i in 0..GRID_W {
                    let entry = self.get(i, j, k + 1);
                    self.set(i, j, k, entry);
                }
            }
        }
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                self.set(i, j, GRID_D - 1, Entry::Empty);
            }
        }
        crossed
    }

    /// Remove every device that has done its job. Called at the end of a round.
    pub fn remove_spent_devices(&mut self) {
        for k in 0..GRID_D {
            for j in 0..GRID_H {
                for i in 0..GRID_W {
                    if let Entry::Device(d) = self.get(i, j, k) {
                        if d.is_spent() {
                            self.set(i, j, k, Entry::Empty);
                        }
                    }
                }
            }
        }
    }

    /// The cell a new layer is generated in: one plane in from the far wall.
    pub fn spawn_layer_index() -> i32 {
        GRID_D - 1 - FAR_PLANE_EMPTY
    }

}
