//! The cube grid: what stands where, and where a cell sits in the cube's own
//! space.
//!
//! Every axis is [`GRID_N`](super::tuning::GRID_N) cells long, and the cube is
//! centred on the origin of its own space, so the whole room can be turned
//! about its middle without moving the grid.

use glam::Vec3;

use super::devices::Device;
use super::face::Face;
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
    /// A corner picked at random, so a plane's cuts do not all run one way.
    pub fn roll(rng: &mut super::rng::Rng) -> Self {
        let pick = |rng: &mut super::rng::Rng| if rng.unit() < 0.5 { -1 } else { 1 };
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
        Vec3::new(-self.x as f32, -self.y as f32, -self.z as f32).normalize()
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
            ..=1 => Material::Cheap,
            2..=3 => Material::Mid,
            4..=6 => Material::Dense,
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
    /// Whether it came from a spike plane, whose material reads denser and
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

    pub fn device(&self) -> Option<Device> {
        match self {
            Entry::Device(device) => Some(*device),
            _ => None,
        }
    }
}

/// Hit points a block gets when it is generated as plane `ordinal`.
pub fn layer_hit_points(ordinal: u32) -> i32 {
    let band = 1 + ordinal.saturating_sub(1) / HP_PER_BAND;
    if is_spike_layer(ordinal) {
        (band * 2) as i32
    } else {
        band as i32
    }
}

/// Plane `ordinal` is a spike plane.
pub fn is_spike_layer(ordinal: u32) -> bool {
    ordinal > 0 && ordinal % SPIKE_EVERY == 0
}

/// Cell index to flat index.
pub fn idx(i: i32, j: i32, k: i32) -> usize {
    ((k * GRID_N + j) * GRID_N + i) as usize
}

pub fn in_bounds(i: i32, j: i32, k: i32) -> bool {
    (0..GRID_N).contains(&i) && (0..GRID_N).contains(&j) && (0..GRID_N).contains(&k)
}

/// Position of a cell's minimum corner, in the cube's own space.
pub fn cell_min(i: i32, j: i32, k: i32) -> Vec3 {
    LOCAL_MIN + Vec3::new(i as f32, j as f32, k as f32) * CELL
}

/// Position of a cell's centre, in the cube's own space.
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

/// The box of cells the field occupies, inclusive on both ends.
///
/// The field grows outward from its seed core, one face of this box at a time,
/// so the box is also the record of how much room is left in the run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bounds {
    pub min: (i32, i32, i32),
    pub max: (i32, i32, i32),
}

impl Bounds {
    /// The core a field starts from: [`SEED_SIDE`] cells on a side, centred.
    pub fn seed() -> Self {
        let low = (GRID_N - SEED_SIDE) / 2;
        Self {
            min: (low, low, low),
            max: (low + SEED_SIDE - 1, low + SEED_SIDE - 1, low + SEED_SIDE - 1),
        }
    }

    pub fn contains(&self, cell: (i32, i32, i32)) -> bool {
        (self.min.0..=self.max.0).contains(&cell.0)
            && (self.min.1..=self.max.1).contains(&cell.1)
            && (self.min.2..=self.max.2).contains(&cell.2)
    }
}

/// The field: every cell in the cube, and the box its content occupies.
#[derive(Clone)]
pub struct Field {
    cells: Vec<Entry>,
    bounds: Bounds,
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
            bounds: Bounds::seed(),
        }
    }

    pub fn bounds(&self) -> Bounds {
        self.bounds
    }

    /// The cell the next plane would be generated in, on this face.
    pub fn next_plane_on(&self, face: Face) -> (i32, i32, i32) {
        let axis = face.axis();
        let mut cell = if face.sign() > 0 {
            self.bounds.max
        } else {
            self.bounds.min
        };
        match axis {
            0 => cell.0 += face.sign(),
            1 => cell.1 += face.sign(),
            _ => cell.2 += face.sign(),
        }
        cell
    }

    /// Whether the field still has room to grow on this face.
    pub fn can_extend(&self, face: Face) -> bool {
        in_bounds(
            self.next_plane_on(face).0,
            self.next_plane_on(face).1,
            self.next_plane_on(face).2,
        )
    }

    /// Whether every face of the field has reached the cube: the run is over.
    pub fn is_full(&self) -> bool {
        Face::ALL.into_iter().all(|face| !self.can_extend(face))
    }

    pub fn get(&self, i: i32, j: i32, k: i32) -> Entry {
        if !in_bounds(i, j, k) {
            return Entry::Empty;
        }
        self.cells[idx(i, j, k)]
    }

    /// Every cell, in [`idx`] order. The view diffs this against what it last
    /// drew, which covers damage, destruction and a whole new plane in one
    /// pass.
    pub fn entries(&self) -> &[Entry] {
        &self.cells
    }

    pub fn set(&mut self, i: i32, j: i32, k: i32, entry: Entry) {
        if in_bounds(i, j, k) {
            let at = idx(i, j, k);
            self.cells[at] = entry;
        }
    }

    /// Grow the field's bounds onto `face`, after that plane has been filled.
    pub fn grow_onto(&mut self, face: Face) {
        match face.axis() {
            0 if face.sign() > 0 => self.bounds.max.0 += 1,
            0 => self.bounds.min.0 -= 1,
            1 if face.sign() > 0 => self.bounds.max.1 += 1,
            1 => self.bounds.min.1 -= 1,
            2 if face.sign() > 0 => self.bounds.max.2 += 1,
            _ => self.bounds.min.2 -= 1,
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
            .filter(|entry| matches!(entry, Entry::Block(_)))
            .count()
    }

    pub fn clear(&mut self) {
        self.cells.fill(Entry::Empty);
    }

    /// How many planes have been generated into the field so far, including
    /// the seed core's own.
    pub fn planes(&self) -> u32 {
        1 + (self.bounds.max.0 - self.bounds.min.0 + 1 - SEED_SIDE) as u32
            + (self.bounds.max.1 - self.bounds.min.1 + 1 - SEED_SIDE) as u32
            + (self.bounds.max.2 - self.bounds.min.2 + 1 - SEED_SIDE) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_is_a_cube() {
        assert_eq!(GRID_N * GRID_N * GRID_N, (Field::new().entries().len()) as i32);
        assert!((CUBE_SIDE - GRID_N as f32 * CELL).abs() < 1e-6);
        assert!((CUBE_HALF * 2.0 - CUBE_SIDE).abs() < 1e-6);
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
    fn material_is_read_from_the_hit_points_a_block_was_generated_with() {
        assert_eq!(Material::of(1), Material::Cheap);
        assert_eq!(Material::of(2), Material::Mid);
        assert_eq!(Material::of(3), Material::Mid);
        assert_eq!(Material::of(4), Material::Dense);
        assert_eq!(Material::of(6), Material::Dense);
        assert_eq!(Material::of(7), Material::Heavy);
        assert_eq!(Material::of(24), Material::Heavy);
    }

    #[test]
    fn hit_points_climb_one_band_at_a_time_and_double_on_a_spike_plane() {
        assert_eq!(layer_hit_points(1), 1);
        assert_eq!(layer_hit_points(5), 1);
        assert_eq!(layer_hit_points(6), 2, "the sixth plane is a spike plane");
        assert_eq!(layer_hit_points(7), 2);
        assert_eq!(layer_hit_points(12), 4, "spike material is twice as tough");
        assert_eq!(layer_hit_points(13), 3);
        assert!(is_spike_layer(6));
        assert!(!is_spike_layer(7));
    }

    #[test]
    fn the_seed_core_sits_in_the_middle_of_the_cube() {
        let bounds = Bounds::seed();
        let span = bounds.max.0 - bounds.min.0 + 1;
        assert_eq!(span, SEED_SIDE);
        assert!(
            (bounds.min.0 + bounds.max.0 - (GRID_N - 1)).abs() <= 1,
            "the core sits in the middle of the cube"
        );
    }

    #[test]
    fn a_field_can_grow_until_every_face_touches_the_cube() {
        let mut field = Field::new();
        let mut grew = 0;
        while !field.is_full() {
            let face = Face::ALL
                .into_iter()
                .find(|face| field.can_extend(*face))
                .expect("a field that is not full has a face to grow onto");
            field.grow_onto(face);
            grew += 1;
            assert!(grew < 200, "the field never fills");
        }
        assert_eq!(grew, RUN_ROUNDS, "a run lasts as many rounds as it has cells");
    }
}
