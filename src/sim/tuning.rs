//! Every tunable number the simulation runs on.
//!
//! These mirror `docs/gdd/10-tuning-values.md`: change a value here and in that
//! table together.

/// Cells along one edge of the room.
///
/// The room is a cube, so this single number is its width, its height and its
/// depth. That equality is the design's first promise.
pub const GRID_N: i32 = 10;
/// Edge length of one cell, in meters.
pub const CELL: f32 = 0.07;
/// Edge of the cube, in meters.
pub const CUBE_SIDE: f32 = GRID_N as f32 * CELL;
/// Half the cube's edge. The room is centred on the origin of its own space, so
/// the player can turn it about its own middle.
pub const CUBE_HALF: f32 = CUBE_SIDE * 0.5;
/// Position of the low corner of cell (0, 0, 0) in the cube's own space.
pub const LOCAL_MIN: f32 = -CUBE_HALF;

/// The core the field starts from, in cells on a side.
pub const SEED_SIDE: i32 = 2;
/// How many rounds a run lasts.
///
/// Every round grows one face of the field's bounding box by one cell, and the
/// run ends when all six faces have reached the cube's own faces:
/// `3 * (GRID_N - SEED_SIDE)` rounds.
pub const RUN_ROUNDS: u32 = 3 * (GRID_N - SEED_SIDE) as u32;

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

/// How long a ball may stay inside before it is sent home anyway.
///
/// A ball only leaves through the window, and a shot that runs parallel to
/// every opening can bounce for a long time. The ball dims over its last second
/// so the ending is legible.
///
/// This is also what bounds a volley: the last ball of a large magazine is on
/// the same clock as the first.
pub const BALL_LIFETIME: f32 = 5.0;
/// How long before the end a ball starts fading.
pub const BALL_FADE: f32 = 1.0;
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

/// Hit points a block gains per band: plane `n` is generated with
/// `1 + (n - 1) / HP_PER_BAND` hit points.
///
/// A round is a single ball, so a block that takes many hits to break is a
/// block the run never gets through. Material gets tougher, but never tough.
pub const HP_PER_BAND: u32 = 6;
/// Every plane whose ordinal is a multiple of this is a spike plane: the same
/// material an octave down, with double hit points.
pub const SPIKE_EVERY: u32 = 6;

/// How often devices appear, in generated planes.
pub const LASER_EVERY: u32 = 3;
pub const SCRAMBLER_EVERY: u32 = 7;

/// The magazine starts here, and every collected ball pickup adds this much to
/// it for the next round.
pub const MAGAZINE_START: u32 = 1;
pub const BALL_PICKUP_BONUS: u32 = 1;
/// Seconds between two balls of the same volley.
pub const STREAM_INTERVAL: f32 = 0.12;
/// Balls in flight are capped so a huge magazine still resolves in bounded
/// time: the rest wait at the muzzle for their turn.
pub const MAX_BALLS_IN_FLIGHT: usize = 48;

/// The first plane that may contain cut blocks, and the share of a plane's
/// blocks that are cut once they start appearing.
pub const CUT_FROM: u32 = 6;
pub const CUT_SHARE: f32 = 0.30;

/// The solo entrance the first cut cube, laser or scrambler of a run
/// gets, and the larger one a spike plane gets.
pub const NEW_TYPE_BEAT_SECS: f32 = 1.6;
pub const SPIKE_BEAT_SECS: f32 = 2.4;
/// How far toward the window a solo unit stands while it is introduced, in
/// cells outside the field's own bounds.
pub const BEAT_LEAD_CELLS: i32 = 2;

/// Score awards.
pub const SCORE_PER_DAMAGE: u64 = 1;
pub const SCORE_PER_BLOCK_DESTROYED: u64 = 5;
pub const SCORE_PER_LASER: u64 = 50;
pub const SCORE_PER_ROUND: u64 = 100;

/// Simulation fixed timestep. The ball stepper is exact between steps, so a
/// larger step costs nothing but reaction latency.
pub const STEP: f32 = 1.0 / 90.0;
