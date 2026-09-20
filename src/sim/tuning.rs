//! Every tunable number the simulation runs on.
//!
//! These mirror `docs/gdd/10-tuning-values.md`: change a value here and in that
//! table together.

/// Grid width in cells (room width / `CELL`).
pub const GRID_W: i32 = 12;
/// Grid height in cells (room height / `CELL`).
pub const GRID_H: i32 = 10;
/// Grid depth in cells (room depth / `CELL`).
pub const GRID_D: i32 = 24;
/// Edge length of one cell in meters.
pub const CELL: f32 = 0.30;

/// How many layers make up the field at any moment.
pub const FIELD_DEPTH: u32 = 6;
/// World z of the launch plane: the front face of the launch zone.
pub const LAUNCH_Z: f32 = -0.60;
/// Cells against the far wall that are never populated.
pub const FAR_PLANE_EMPTY: i32 = 1;

/// Fraction of a layer's cross-section filled with blocks before corridors are
/// carved. Higher is denser.
pub const LAYER_FILL: f32 = 0.42;
/// Corridors carved straight through each layer, so every layer has openings.
pub const CORRIDORS_MIN: i32 = 1;
pub const CORRIDORS_MAX: i32 = 3;

/// The magazine starts here and grows by this much every round.
pub const MAGAZINE_START: u32 = 1;
pub const MAGAZINE_PER_ROUND: u32 = 1;
/// A collected ball pickup adds this much to the magazine, permanently.
pub const BALL_PICKUP_BONUS: u32 = 1;

/// Ball speed in meters per second.
pub const BALL_SPEED: f32 = 12.0;
/// Seconds between two balls of the same stream.
pub const STREAM_INTERVAL: f32 = 0.15;
/// Balls in flight are capped so a huge magazine still resolves in bounded time.
pub const MAX_BALLS_IN_FLIGHT: usize = 64;
/// How long a ball may stay in the room before it is collected anyway.
///
/// Without this a ball can ricochet inside a dense field for a long time, and
/// the round only ends when it happens to find its way home, which makes round
/// length unbounded. The ball dims over its last second so the fade is legible.
pub const BALL_LIFETIME: f32 = 12.0;
/// How long before the end a ball starts fading.
pub const BALL_FADE: f32 = 1.0;
/// How many surfaces the aim line reflects off before it stops.
pub const AIM_LINE_REFLECTIONS: u32 = 4;

/// No impact for this long and the room intervenes with a scrambler.
pub const LOOP_TIMEOUT: f32 = 5.0;
/// How far ahead of a stalled ball the intervention looks for a free cell.
pub const LOOP_SEARCH_CELLS: i32 = 8;

/// Every layer whose ordinal is a multiple of this has doubled hit points.
pub const SPIKE_EVERY: u32 = 10;

/// How often devices appear, in layers.
pub const LASER_EVERY: u32 = 4;
pub const SCRAMBLER_EVERY: u32 = 9;
/// Chance per layer that a coin appears.
pub const COIN_CHANCE: f32 = 0.5;

/// The first layer that may contain cut blocks, and the share of a layer's
/// blocks that are cut once they start appearing.
///
/// Cut blocks arrive late on purpose: the player has to have learned how a
/// straight ball behaves in a closed room before a block that refuses to mirror
/// it is fair.
pub const CUT_CUBE_FROM: u32 = 21;
pub const CUT_CUBE_SHARE: f32 = 0.30;

/// The solo entrance the first cut cube, laser, coin or scrambler of a run
/// gets, and the larger one a spike layer gets.
pub const NEW_TYPE_BEAT_SECS: f32 = 1.6;
pub const SPIKE_BEAT_SECS: f32 = 2.4;
/// How far in front of the field the solo unit stands while it is introduced.
pub const BEAT_LEAD_CELLS: i32 = 2;

/// Score awards.
pub const SCORE_PER_DAMAGE: u64 = 1;
pub const SCORE_PER_BLOCK_DESTROYED: u64 = 5;
pub const SCORE_PER_LASER: u64 = 50;
pub const SCORE_PER_ROUND: u64 = 100;

/// Coins paid at the end of a run for each round the player survived, so a run
/// that finds no coin devices still makes progress toward the shop.
pub const COIN_PAYOUT_PER_ROUND: u32 = 1;

/// Simulation fixed timestep. The ball stepper is exact between steps, so a
/// larger step costs nothing but reaction latency.
pub const STEP: f32 = 1.0 / 90.0;

/// Room bounds derived from the grid.
pub const X_MIN: f32 = -(GRID_W as f32) * CELL * 0.5;
pub const X_MAX: f32 = (GRID_W as f32) * CELL * 0.5;
pub const Y_MIN: f32 = 0.0;
pub const Y_MAX: f32 = (GRID_H as f32) * CELL;
pub const Z_FAR: f32 = LAUNCH_Z - (GRID_D as f32) * CELL;
