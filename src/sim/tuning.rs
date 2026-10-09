//! Every tunable number the simulation runs on.
//!
//! These mirror `docs/gdd/10-tuning-values.md`: change a value here and in that
//! table together.

/// Cells along one edge of the room.
///
/// The room is a cube, so this single number is its width, its height and its
/// depth. That equality is the design's first promise.
///
/// It counts both of the room's layers: the inner room the field grows in, and
/// the [`SHELL`]-thick outer layer around it that only the ball ever enters.
pub const GRID_N: i32 = 12;
/// Edge length of one cell, in meters.
pub const CELL: f32 = 0.07;
/// Edge of the cube, in meters.
pub const CUBE_SIDE: f32 = GRID_N as f32 * CELL;
/// Half the cube's edge. The room is centred on the origin of its own space, so
/// the player can turn it about its own middle.
pub const CUBE_HALF: f32 = CUBE_SIDE * 0.5;
/// Position of the low corner of cell (0, 0, 0) in the cube's own space.
pub const LOCAL_MIN: f32 = -CUBE_HALF;

/// Thickness of the room's outer layer, in cells.
///
/// The field never grows into it, so there is always a clear layer of room
/// between the field's own wall and the room's, however far the field has
/// spread. It is the ball's extra flight space, not a wall.
pub const SHELL: i32 = 1;
/// Cells along one edge of the inner room: the one the field grows in.
///
/// The room is this plus a [`SHELL`]-thick layer on every side. Everything
/// about the *field* — the seed core, the box it grows in, and the end of the
/// run — is measured against this room, so the run is exactly as long as it was
/// when the room had a single layer.
pub const INNER_N: i32 = GRID_N - 2 * SHELL;
/// Low cell of the inner room, on every axis.
pub const INNER_MIN: i32 = SHELL;
/// High cell of the inner room, on every axis.
pub const INNER_MAX: i32 = GRID_N - 1 - SHELL;

/// The core the field starts from, in cells on a side.
pub const SEED_SIDE: i32 = 2;
/// How many planes the inner room has room for, over the seed core.
///
/// This is the room's own capacity — `3 * (INNER_N - SEED_SIDE)` — for one
/// filling, and not a round budget: nothing anywhere counts rounds. One plane
/// arrives a round, and clearing a whole outer plane of a face gives the field
/// somewhere to grow again, so a run has no fixed length. It ends on the moment
/// no face of the field's box has room left to reach into.
pub const GROWABLE_PLANES: u32 = 3 * (INNER_N - SEED_SIDE) as u32;

/// Fraction of a new plane filled with blocks before the corridors are carved.
/// Higher is denser: a plane is a wall with holes, never a solid wall.
pub const LAYER_FILL: f32 = 0.38;
/// The least of a plane that is filled, however small the plane is.
///
/// The noise alone leaves the first few planes — which are only a few cells
/// across — nearly empty, and a plane that reads as one block is not a plane.
pub const LAYER_FILL_FLOOR: f32 = 0.25;
/// Corridors carved straight through each new plane, so every plane has an
/// opening a ball can get through.
pub const CORRIDORS_MIN: i32 = 1;
pub const CORRIDORS_MAX: i32 = 2;

/// How close a ball has to get to the muzzle to be collected.
pub const RETURN_ARRIVAL: f32 = 0.08;
/// How far outside the cube a shot may travel before it is called home.
pub const OUTSIDE_RANGE: f32 = 1.4;

/// No impact for this long and the cube nudges a stalled ball somewhere new.
pub const LOOP_TIMEOUT: f32 = 2.5;
/// How far ahead of a stalled ball the intervention looks for a free cell.
pub const LOOP_SEARCH_CELLS: i32 = 6;

/// How many surfaces the aim line reflects off before it stops.
pub const AIM_LINE_REFLECTIONS: u32 = 6;

// Hit points are not a constant: a block arrives with as many as the ordinal of
// the plane it was generated in, one more than the plane before it. See
// [`crate::sim::grid::layer_hit_points`].

/// The most lasers and scramblers one generated plane may carry between them.
///
/// Two cells are always kept back for the plane's pickup and its block, so a
/// plane that is too small for this many devices carries fewer.
pub const DEVICES_PER_PLANE_MAX: u32 = 3;
/// How often a generated plane carries any laser or scrambler at all.
///
/// Most planes carry none: a device is a find the player routes a shot to, not
/// the shape of every wall.
pub const DEVICE_PLANE_CHANCE: f32 = 0.3;
/// Once a plane carries a device, how often it carries one more, up to
/// [`DEVICES_PER_PLANE_MAX`]. Most device planes carry exactly one.
pub const DEVICE_EXTRA_CHANCE: f32 = 0.3;
/// The share of a plane's devices that are lasers rather than scramblers.
///
/// The laser is the payoff the player aims for, so it turns up more often than
/// the scrambler that only throws a shot off.
pub const LASER_SHARE: f32 = 0.65;
/// How far a scrambler may turn a ball away from the line it entered on, in
/// radians: 80°, so the ball keeps at least `cos 80°` of its speed along that
/// line and is never sent back the way it came.
///
/// The azimuth is the whole circle, so a scramble is a cone around the ball's
/// own entering direction, not a single direction.
pub const SCATTER_CONE: f32 = core::f32::consts::PI * 4.0 / 9.0;

/// The magazine starts here, and every collected ball pickup adds this much to
/// it for the next round.
pub const MAGAZINE_START: u32 = 1;
pub const BALL_PICKUP_BONUS: u32 = 1;
/// Seconds between two balls of the same volley.
pub const STREAM_INTERVAL: f32 = 0.12;

/// Score awards.
pub const SCORE_PER_DAMAGE: u64 = 1;
pub const SCORE_PER_BLOCK_DESTROYED: u64 = 5;
pub const SCORE_PER_LASER: u64 = 50;
pub const SCORE_PER_ROUND: u64 = 100;
