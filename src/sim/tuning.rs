//! Every tunable number the simulation runs on.
//!
//! These mirror `docs/gdd/10-tuning-values.md`: change a value here and in that
//! table together.

/// Cells along one edge of the container.
///
/// The container is a cube, so this single number is its width, its height and its
/// depth. That equality is the design's first promise.
///
/// It counts both of the container's layers: the inner container the field grows in, and
/// the [`SHELL`]-thick outer layer around it that only the ball ever enters.
pub const GRID_N: i32 = 12;
/// Edge length of one cell, in meters.
pub const CELL: f32 = 0.07;
/// Edge of the cube, in meters.
pub const CUBE_SIDE: f32 = GRID_N as f32 * CELL;
/// Half the cube's edge. The container is centred on the origin of its own space, so
/// the player can turn it about its own middle.
pub const CUBE_HALF: f32 = CUBE_SIDE * 0.5;
/// Position of the low corner of cell (0, 0, 0) in the cube's own space.
pub const LOCAL_MIN: f32 = -CUBE_HALF;

/// Thickness of the container's outer layer, in cells.
///
/// The field never grows into it, so there is always a clear layer of container
/// between the field's own wall and the container's, however far the field has
/// spread. It is the ball's extra flight space, not a wall.
pub const SHELL: i32 = 1;
/// Cells along one edge of the inner container: the one the field grows in.
///
/// The container is this plus a [`SHELL`]-thick layer on every side. Everything
/// about the *field* — the seed core, the box it grows in, and the end of the
/// run — is measured against this container, so the run is exactly as long as it was
/// when the container had a single layer.
pub const INNER_N: i32 = GRID_N - 2 * SHELL;
/// Low cell of the inner container, on every axis.
pub const INNER_MIN: i32 = SHELL;
/// High cell of the inner container, on every axis.
pub const INNER_MAX: i32 = GRID_N - 1 - SHELL;

/// Seed blocks along one axis.
///
/// The seed is a lattice rather than a solid core: each axis holds this many
/// blocks, spaced apart by [`SEED_GAP`] empty cells.
pub const SEED_SIDE: i32 = 2;
/// Empty cells between neighbouring seed blocks along every axis.
pub const SEED_GAP: i32 = 2;
/// Blocks the seed core holds: `SEED_SIDE^3` of them, in the middle of the container.
pub const SEED_BLOCKS: i32 = SEED_SIDE * SEED_SIDE * SEED_SIDE;

/// Cells the inner container holds: what the field fills before a run is over.
///
/// The container is a cube, so this is `INNER_N^3` — 1000 cells. The run ends when
/// every one of them is taken: the container is full of blocks and devices, and the
/// field has nowhere left to stand.
pub const CONTAINER_CAPACITY: usize = (INNER_N * INNER_N * INNER_N) as usize;

/// Blocks the field scatters into the container at the end of a run's opening rounds.
///
/// They fill cells the player has cleared as readily as cells that were always
/// empty, so the container fills the longer a run goes on whatever the player does
/// with it. The scatter gets bigger as the run goes on — see
/// [`BLOCKS_DOUBLE_EVERY`] — so the run is a few dozen rounds rather than the
/// hundred-odd a flat eight against the container's 1000 cells would take. The last
/// round is the one whose scatter fills the container.
pub const BLOCKS_PER_ROUND: i32 = 8;

/// Every this many finished rounds, the scatter's size doubles.
///
/// A flat [`BLOCKS_PER_ROUND`] a round is a run of about 125 rounds even for a
/// player who clears nothing at all — far longer than the game holds anyone's
/// attention. Doubling the scatter fills the container in a few dozen rounds:
/// the field crowds while the player is still getting better at it, and the
/// late rounds of a run are the crowded ones.
pub const BLOCKS_DOUBLE_EVERY: u32 = 10;

/// How many times the scatter doubles before it stops:
/// [`BLOCKS_PER_ROUND`] × 2⁴ = [`BLOCKS_PER_ROUND_MAX`].
///
/// The cap is the container's own pace, not a second balance number: past it one
/// round would scatter a fifth of a nearly empty container.
pub const BLOCKS_DOUBLINGS: u32 = 4;

/// The most one scatter drops: [`BLOCKS_PER_ROUND`] doubled
/// [`BLOCKS_DOUBLINGS`] times — 8 → 16 → 32 → 64 → 128.
pub const BLOCKS_PER_ROUND_MAX: i32 = BLOCKS_PER_ROUND << BLOCKS_DOUBLINGS;

/// Blocks an endless run scatters after every round.
///
/// Unlike arcade's doubling batch, this stays fixed however long the run goes.
pub const ENDLESS_BLOCKS_PER_ROUND: i32 = 32;

/// The filled-cell count at which an endless run stops scattering new content.
///
/// The container holds [`CONTAINER_CAPACITY`] cells. Leaving this margin keeps enough
/// space for play and for the stall-breaking scrambler, even if one scatter
/// crosses the threshold before later rounds stop adding material.
pub const ENDLESS_SPAWN_LIMIT: usize = 900;

/// How close a ball has to get to the muzzle to be collected.
pub const RETURN_ARRIVAL: f32 = 0.08;

/// No impact for this long while a ball is in the container, and the cube nudges the
/// stalled ball somewhere new.
pub const LOOP_TIMEOUT: f32 = 2.5;
/// How far ahead of a stalled ball the intervention looks for a free cell.
pub const LOOP_SEARCH_CELLS: i32 = 6;

/// How many surfaces the aim line reflects off before it stops.
pub const AIM_LINE_REFLECTIONS: u32 = 6;

// Hit points are not a constant: a block arrives with as many as the round it
// was scattered in, one more than the round before it, up to this ceiling. See
// [`crate::sim::grid::batch_hit_points`].
pub const BLOCK_HP_MAX: i32 = 99;

/// The most lasers and scramblers one round may scatter between them.
pub const DEVICES_PER_ROUND_MAX: u32 = 3;
/// How often a round scatters any laser or scrambler at all.
///
/// Most rounds scatter none: a device is a find the player routes a shot to,
/// not something waiting in every pocket of the container.
pub const DEVICE_ROUND_CHANCE: f32 = 0.3;
/// Once a round has a device, how often it has one more, up to
/// [`DEVICES_PER_ROUND_MAX`]. Most device rounds scatter exactly one.
pub const DEVICE_EXTRA_CHANCE: f32 = 0.3;
/// The share of a round's devices that are lasers rather than scramblers.
///
/// The laser is the payoff the player aims for, so it turns up more often than
/// the scrambler that only throws a shot off.
pub const LASER_SHARE: f32 = 0.65;

/// Chance that a scatter places the golden mystery ball instead of rolling its
/// ordinary devices. One in ten thousand rounds.
pub const GOLDEN_DEVICE_CHANCE: f32 = 0.0001;
/// How far a scrambler may turn a ball away from the line it entered on, in
/// radians: 80°, so the ball keeps at least `cos 80°` of its speed along that
/// line and is never sent back the way it came.
///
/// The azimuth is the whole circle, so a scramble is a cone around the ball's
/// own entering direction, not a single direction.
pub const SCATTER_CONE: f32 = core::f32::consts::PI * 4.0 / 9.0;

/// The narrower scrambler cone used only by the tutorial.
///
/// Forty-five degrees keeps at least 71% of the ball's travel toward the
/// container face it entered, so the lesson's scattered balls leave promptly
/// instead of running almost parallel to that face. Normal runs keep the wide
/// [`SCATTER_CONE`].
pub const TUTORIAL_SCATTER_CONE: f32 = core::f32::consts::FRAC_PI_4;

/// The clear run a scrambler owes the ball it has just sent somewhere new, in
/// cells of flight: until the ball has flown this far, that same scrambler
/// leaves it alone.
///
/// A scramble keeps a share of the travel the ball came in with — that is what
/// the cone is for — so a ball boxed in by blocks is sent *on* into the block
/// beyond the scrambler, bounces straight back into the scrambler's own cell,
/// and is sent on again: it can never get out, and the one device that is meant
/// to throw a shot off is the one holding it. A clear run is the cure. The
/// shortest a ball can leave a scrambler's cell and come back is the trip
/// through the cell beyond it — out to a block set into the next cell but one,
/// and back — which is [`CELL`] × 3 less twice the ball's own radius: about two
/// and a half cells for a ball that fits a cell-wide gap. Three cells of flight
/// clears that with a little to spare, and by then the ball is through the cell
/// and on its way wherever it bounced.
///
/// The run is the ball's own, and it is kept against the scrambler's own cell:
/// a shot that crosses a second scrambler is thrown off again as it always was,
/// however soon after the first. Two scramblers can stand in neighbouring
/// cells, one [`CELL`] apart, which a ball crosses in a fraction of this run.
pub const SCATTER_LOCK_CELLS: f32 = 3.0;

/// The magazine starts here, and every collected ball pickup adds this much to
/// it for the next round, up to [`MAGAZINE_MAX`].
pub const MAGAZINE_START: u32 = 1;
pub const BALL_PICKUP_BONUS: u32 = 1;
/// The most balls a run can own. The opening ball plus 98 pickups fills it.
pub const MAGAZINE_MAX: u32 = 99;
/// Seconds between two balls of the same volley.
pub const STREAM_INTERVAL: f32 = 0.12;

/// Score awards.
pub const SCORE_PER_BLOCK_HIT: u64 = 1;
