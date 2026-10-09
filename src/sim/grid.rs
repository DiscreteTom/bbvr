//! The cube grid: what stands where, and where a cell sits in the cube's own
//! space.
//!
//! Every axis is [`GRID_N`](super::tuning::GRID_N) cells long, and the cube is
//! centred on the origin of its own space, so the whole room can be turned
//! about its middle without moving the grid.
//!
//! The room has two layers. The **inner room** is the box of cells the field
//! grows in: blocks and devices live there and nowhere else. The **outer
//! layer** is the [`SHELL`](super::tuning::SHELL) cell thick shell around it,
//! and the field never grows into it — it is the ball's own flight space, one
//! clear cell between the field and the room's wall on every side.

use glam::Vec3;

use super::devices::Device;
use super::face::Face;
use super::tuning::*;

/// One block. Every block is a cube filling its cell, and every block is the
/// same material: what a block is, is its hit points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Block {
    /// Hit points left. A block arrives with as many as the ordinal of the
    /// plane it was generated in, and never gains any back.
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

/// Hit points a block gets when it is generated as plane `ordinal`: one more
/// than the plane before it, with no ceiling.
///
/// The ordinal counts every plane the run has generated, so a plane grown back
/// into a layer the player had cleared arrives as tough as the round it is
/// grown in, not as tough as the layer it lands on.
pub fn layer_hit_points(ordinal: u32) -> i32 {
    ordinal.min(i32::MAX as u32) as i32
}

/// Cell index to flat index.
pub fn idx(i: i32, j: i32, k: i32) -> usize {
    ((k * GRID_N + j) * GRID_N + i) as usize
}

pub fn in_bounds(i: i32, j: i32, k: i32) -> bool {
    (0..GRID_N).contains(&i) && (0..GRID_N).contains(&j) && (0..GRID_N).contains(&k)
}

/// Whether a cell is in the inner room: the box of the room the field grows in.
///
/// The room is one layer bigger than this on every side, and that outer layer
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

/// The box of cells the field occupies, inclusive on both ends.
///
/// The field grows outward from its seed core, one face of this box at a time,
/// and the box is re-derived from the material still standing at the end of
/// every round, so it is the record of how much room is left in the run. It
/// lives inside the inner room: the box can reach the inner room's wall and
/// never the room's own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bounds {
    pub min: (i32, i32, i32),
    pub max: (i32, i32, i32),
}

impl Bounds {
    /// The core a field starts from: [`SEED_SIDE`] cells on a side, centred.
    pub fn seed() -> Self {
        let low = INNER_MIN + (INNER_N - SEED_SIDE) / 2;
        Self {
            min: (low, low, low),
            max: (
                low + SEED_SIDE - 1,
                low + SEED_SIDE - 1,
                low + SEED_SIDE - 1,
            ),
        }
    }

    pub fn contains(&self, cell: (i32, i32, i32)) -> bool {
        (self.min.0..=self.max.0).contains(&cell.0)
            && (self.min.1..=self.max.1).contains(&cell.1)
            && (self.min.2..=self.max.2).contains(&cell.2)
    }
}

/// Where the field grows at the end of a round: a gap inside its box, or a face
/// of the box with room outside it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Growth {
    /// Fill the empty plane at `at` on `axis`, inside the box. The box does not
    /// move: the field is healing a hole rather than spreading.
    Inside { axis: usize, at: i32 },
    /// Grow a plane onto `face`, outside the box.
    Outside(Face),
}

/// The two axes a plane on `axis` spans.
fn across_axes(axis: usize) -> (usize, usize) {
    match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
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

    /// Re-derive the box from the material still standing in the inner room,
    /// and report whether it moved.
    ///
    /// Clearing a whole outer plane of a face gives that face back: the box
    /// pulls in on that side, and the plane outside it is room the field can
    /// grow into again. With nothing left at all the box falls back to the
    /// seed core's, so the field grows from the middle of the room again.
    ///
    /// Cells outside the inner room never count: that layer is the ball's, and
    /// nothing is ever grown there.
    pub fn reclaim(&mut self) -> bool {
        let live = self.live_box();
        let moved = live != self.bounds;
        self.bounds = live;
        moved
    }

    /// The tight box around the material still standing, or the seed core's
    /// when the field is empty.
    fn live_box(&self) -> Bounds {
        let mut live: Option<Bounds> = None;
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    if self.get(i, j, k).is_empty() {
                        continue;
                    }
                    live = Some(match live {
                        None => Bounds {
                            min: (i, j, k),
                            max: (i, j, k),
                        },
                        Some(box_so_far) => Bounds {
                            min: (
                                box_so_far.min.0.min(i),
                                box_so_far.min.1.min(j),
                                box_so_far.min.2.min(k),
                            ),
                            max: (
                                box_so_far.max.0.max(i),
                                box_so_far.max.1.max(j),
                                box_so_far.max.2.max(k),
                            ),
                        },
                    });
                }
            }
        }
        live.unwrap_or_else(Bounds::seed)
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

    /// Whether the field still has room to grow on this face: the plane just
    /// outside the box is inside the inner room, so the face is not yet at the
    /// wall and has not been left with material outside it.
    pub fn can_extend(&self, face: Face) -> bool {
        in_field(
            self.next_plane_on(face).0,
            self.next_plane_on(face).1,
            self.next_plane_on(face).2,
        )
    }

    /// Whether this face of the box has reached the inner room's wall: there is
    /// no room on it, because the plane just outside the box is beyond the
    /// inner room.
    ///
    /// This is the run's progress as the player can see it: every face that has
    /// reached a wall is one fewer left to grow onto, and when all six have,
    /// there is nowhere left to grow and the run ends. The box is the tight
    /// hull of the material still standing, so a face at the wall is a face with
    /// material behind it.
    pub fn at_wall(&self, face: Face) -> bool {
        !self.can_extend(face)
    }

    /// The cells of the box's cross-section on `axis` at `at`: a plane inside
    /// the box, spanning the other two axes' bounds.
    pub fn slice_cells(&self, axis: usize, at: i32) -> Vec<(i32, i32, i32)> {
        let bounds = self.bounds();
        let (across, along) = across_axes(axis);
        let span = |a: usize| match a {
            0 => bounds.min.0..=bounds.max.0,
            1 => bounds.min.1..=bounds.max.1,
            _ => bounds.min.2..=bounds.max.2,
        };
        let mut out = Vec::new();
        for u in span(across) {
            for v in span(along) {
                let mut cell = [0; 3];
                cell[axis] = at;
                cell[across] = u;
                cell[along] = v;
                out.push((cell[0], cell[1], cell[2]));
            }
        }
        out
    }

    /// The empty planes inside the box: every axis, and every coordinate
    /// strictly between the box's own faces where the whole cross-section is
    /// empty.
    ///
    /// The box is the tight hull of the material still standing, so its own
    /// faces always hold something; a plane with the field on both sides of it
    /// is a gap the field can grow back into. Detection runs on all three axes,
    /// so a slice the player drilled in any direction is found.
    pub fn empty_planes(&self) -> Vec<(usize, i32)> {
        let bounds = self.bounds();
        let mut out = Vec::new();
        for axis in 0..3 {
            let (lo, hi) = match axis {
                0 => (bounds.min.0, bounds.max.0),
                1 => (bounds.min.1, bounds.max.1),
                _ => (bounds.min.2, bounds.max.2),
            };
            for at in lo + 1..hi {
                if self
                    .slice_cells(axis, at)
                    .iter()
                    .all(|cell| self.get(cell.0, cell.1, cell.2).is_empty())
                {
                    out.push((axis, at));
                }
            }
        }
        out
    }

    /// Whether the field has anywhere left to grow: an empty plane inside the
    /// box, or a face of the box with room outside it.
    pub fn can_grow(&self) -> bool {
        Face::ALL.into_iter().any(|face| self.can_extend(face)) || !self.empty_planes().is_empty()
    }

    /// Whether every face of the box has reached the inner room's wall: the box
    /// is as wide as the inner room. The run ends when the box is full *and*
    /// holds no empty plane — see [`Field::can_grow`].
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

    pub fn clear(&mut self) {
        self.cells.fill(Entry::Empty);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_is_a_cube() {
        assert_eq!(
            GRID_N * GRID_N * GRID_N,
            (Field::new().entries().len()) as i32
        );
        assert!((CUBE_SIDE - GRID_N as f32 * CELL).abs() < 1e-6);
        assert!((CUBE_HALF * 2.0 - CUBE_SIDE).abs() < 1e-6);
    }

    #[test]
    fn the_inner_room_is_one_layer_inside_the_room() {
        assert_eq!(INNER_N, GRID_N - 2 * SHELL, "one layer on every side");
        assert_eq!((INNER_MIN, INNER_MAX), (SHELL, GRID_N - 1 - SHELL));
        for i in 0..GRID_N {
            assert_eq!(
                in_field(i, INNER_MIN, INNER_MIN),
                (INNER_MIN..=INNER_MAX).contains(&i),
                "the field's room is the inner cells on every axis, cell {i} included"
            );
        }
        assert!(
            !in_field(0, 0, 0) && !in_field(GRID_N - 1, GRID_N - 1, GRID_N - 1),
            "the room's own corners are the ball's, not the field's"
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
    fn hit_points_climb_one_a_plane_with_no_ceiling() {
        assert_eq!(layer_hit_points(1), 1, "the seed core is the first plane");
        assert_eq!(layer_hit_points(2), 2);
        assert_eq!(layer_hit_points(6), 6);
        assert_eq!(layer_hit_points(24), 24);
        assert_eq!(layer_hit_points(240), 240, "the curve never levels off");
    }

    #[test]
    fn the_seed_core_sits_in_the_middle_of_the_cube() {
        let bounds = Bounds::seed();
        let span = bounds.max.0 - bounds.min.0 + 1;
        assert_eq!(span, SEED_SIDE);
        assert!(
            (bounds.min.0 + bounds.max.0 - (INNER_MIN + INNER_MAX)).abs() <= 1,
            "the core sits in the middle of the field's own room"
        );
        assert!(
            in_field(bounds.min.0, bounds.min.1, bounds.min.2)
                && in_field(bounds.max.0, bounds.max.1, bounds.max.2),
            "and inside it, with the clear layer all around"
        );
    }

    #[test]
    fn a_field_can_grow_until_every_face_touches_the_inner_room() {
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
        assert_eq!(
            grew, GROWABLE_PLANES,
            "the inner room gives every one of its planes up before it is full"
        );
        assert_eq!(
            field.bounds(),
            Bounds {
                min: (INNER_MIN, INNER_MIN, INNER_MIN),
                max: (INNER_MAX, INNER_MAX, INNER_MAX),
            },
            "and the box it stopped at is the inner room, not the room"
        );
    }

    /// A face reads as at the wall only once the box reaches that wall, which
    /// is what the view lights a room face up on: the seed core has room on
    /// every side, and a box grown only toward +X has reached only that wall.
    #[test]
    fn a_face_reads_as_at_the_wall_only_when_the_box_reaches_it() {
        let mut field = Field::new();
        assert!(
            Face::ALL.into_iter().all(|face| !field.at_wall(face)),
            "the seed core sits in the middle, a cell from every wall"
        );

        while field.can_extend(Face::PosX) {
            field.grow_onto(Face::PosX);
        }

        assert!(field.at_wall(Face::PosX), "the box is against the +X wall");
        for face in Face::ALL {
            if face != Face::PosX {
                assert!(!field.at_wall(face), "{face:?} still has room");
            }
        }
    }
}
