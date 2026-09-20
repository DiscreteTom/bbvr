//! Ball flight: a straight line through a cube of axis-aligned cells.
//!
//! There is no gravity and no energy loss, so a ball's path is a sequence of
//! exact reflections. The stepper walks the grid plane by plane, which makes a
//! hit land on the face the ball actually crossed instead of on whatever the
//! previous frame happened to be near.
//!
//! A ball's journey has three legs. It leaves the muzzle outside the cube and
//! flies at the window; it bounces around inside, off the blocks and the five
//! closed faces; and then it finds the window again, leaves, and flies home to
//! the gun.

use glam::Vec3;

use super::ball_types::BallType;
use super::devices::{scrambled_direction, Device, LaserShot, AXIS_X, AXIS_Y, AXIS_Z};
use super::face::Face;
use super::grid::{
    cell_at, cell_min, crossed_face, next_plane, slice_depth, Entry, Field, Shape, SLICE_PLANE,
};
use super::rng::Rng;
use super::tuning::*;

const EPS: f32 = 1e-4;
/// How far past a face the stepper looks to decide what it is entering, and how
/// far it steps back off a face it bounced from.
const PROBE: f32 = 1e-4;
/// A hard stop on crossings inside one step, so a corner cannot spin.
const MAX_REFLECTIONS_PER_STEP: u32 = 512;
/// The length of the normal of a sliced face, whose components are all one.
const SQRT_THREE: f32 = 1.732_050_8;

/// Which leg of its journey a ball is on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// Out of the gun and on its way to the window. The closed faces bounce it
    /// off the outside just as they bounce it off the inside.
    Approach,
    /// Inside the cube, bouncing off the five closed faces and the blocks.
    Inside,
    /// Through the window and on its way home to the gun.
    Home,
}

/// A ball in flight.
#[derive(Clone, Debug)]
pub struct Ball {
    pub pos: Vec3,
    pub dir: Vec3,
    pub speed: f32,
    /// Seconds this ball has been in flight.
    pub age: f32,
    /// Diameter in meters. Decides which openings the ball fits through.
    pub diameter: f32,
    /// Which leg of the journey this ball is on.
    pub phase: Phase,
    /// Whether a scrambler has sent this ball somewhere new.
    pub scrambled: bool,
    /// How far this ball has travelled outside the cube since it was fired.
    pub outside: f32,
}

impl Ball {
    pub fn new(pos: Vec3, dir: Vec3, speed: f32) -> Self {
        Self::with_diameter(pos, dir, speed, BallType::Standard.diameter())
    }

    pub fn with_ball_type(pos: Vec3, dir: Vec3, ball: BallType) -> Self {
        Self::with_diameter(pos, dir, ball.speed(), ball.diameter())
    }

    pub fn with_diameter(pos: Vec3, dir: Vec3, speed: f32, diameter: f32) -> Self {
        Self {
            pos,
            dir: dir.normalize_or_zero(),
            speed,
            age: 0.0,
            diameter,
            phase: if Face::contains_point(pos) {
                Phase::Inside
            } else {
                Phase::Approach
            },
            scrambled: false,
            outside: 0.0,
        }
    }

    /// 1.0 while in its prime, falling to 0.0 over its last second of flight.
    pub fn fading(&self) -> f32 {
        ((BALL_LIFETIME - self.age) / BALL_FADE).clamp(0.0, 1.0)
    }

    /// Whether this ball is wide enough to care about the width of an opening.
    pub fn needs_wide_openings(&self) -> bool {
        self.diameter > CELL
    }

    /// Whether the ball is inside the cube.
    pub fn inside(&self) -> bool {
        self.phase == Phase::Inside
    }
}

/// Something the simulation did, for the view to show.
#[derive(Clone, Debug)]
pub enum Event {
    /// A ball took a hit point off a block.
    Hit {
        cell: (i32, i32, i32),
        destroyed: bool,
        /// What the block is made of, so its impact has the right voice.
        material: super::grid::Material,
        /// Spike-plane material sits at a lower register.
        spike: bool,
    },
    /// A laser fired.
    Laser { at: (i32, i32, i32), shot: LaserShot },
    /// A ball pickup was collected: one more ball next round.
    BallPickup { at: (i32, i32, i32) },
    /// A ball was sent off in a new direction.
    Scrambled {
        pos: Vec3,
        spawned_at: Option<(i32, i32, i32)>,
    },
    /// A ball came home to the gun.
    Collected,
    /// The round ended and the field grew onto a new face.
    Grown { face: Face, layer: super::layer::LayerGen },
    /// The round ended with nowhere left to grow: the cube is full.
    RoundEnded {
        round: u32,
        dealt_damage: bool,
    },
    /// A type the player has not seen this run is making its solo entrance.
    Beat {
        element: crate::sim::Element,
        at: (i32, i32, i32),
    },
}

/// What a step did to the ball.
pub enum StepResult {
    Alive,
    Collected,
}

/// Move one ball `dist` meters along its direction, bouncing off the cube's
/// closed faces and the blocks, and triggering devices.
pub fn step_ball(
    field: &mut Field,
    ball: &mut Ball,
    dist: f32,
    window: Face,
    muzzle: Vec3,
    rng: &mut Rng,
    out: &mut Vec<Event>,
) -> StepResult {
    let mut remaining = dist;
    let mut crossings = 0;

    while remaining > EPS {
        crossings += 1;
        if crossings > MAX_REFLECTIONS_PER_STEP {
            break;
        }
        match ball.phase {
            Phase::Approach => {
                if ball.outside > OUTSIDE_RANGE {
                    // A shot that never got in: call it home rather than let it
                    // fly away forever.
                    ball.phase = Phase::Home;
                    continue;
                }
                match Face::entered_by(ball.pos, ball.dir) {
                    Some((face, t)) if t <= remaining + EPS => {
                        let t = t.max(0.0);
                        ball.pos += ball.dir * t;
                        remaining -= t;
                        ball.outside += t;
                        if face == window {
                            ball.phase = Phase::Inside;
                        } else {
                            bounce_off(ball, face);
                        }
                        ball.pos += ball.dir * PROBE;
                    }
                    _ => {
                        ball.pos += ball.dir * remaining;
                        ball.outside += remaining;
                        remaining = 0.0;
                    }
                }
            }
            Phase::Home => {
                let to_home = muzzle - ball.pos;
                let distance = to_home.length();
                if distance <= RETURN_ARRIVAL {
                    out.push(Event::Collected);
                    return StepResult::Collected;
                }
                ball.dir = to_home / distance;
                let step = remaining.min(distance);
                ball.pos += ball.dir * step;
                remaining -= step;
                if distance - step <= RETURN_ARRIVAL {
                    out.push(Event::Collected);
                    return StepResult::Collected;
                }
            }
            Phase::Inside => {
                // A ball inside the notch a slice left behind is in the block's
                // cell but not in the block. The first thing it meets is the
                // flat face the slice left, which is not aligned with the grid,
                // so it is a candidate plane alongside x, y and z.
                let slice = slice_ahead(field, ball.pos, ball.dir);
                let tx = next_plane(ball.pos.x, ball.dir.x, LOCAL_MIN);
                let ty = next_plane(ball.pos.y, ball.dir.y, LOCAL_MIN);
                let tz = next_plane(ball.pos.z, ball.dir.z, LOCAL_MIN);
                let mut t = tx;
                let mut axis = AXIS_X;
                if ty < t {
                    t = ty;
                    axis = AXIS_Y;
                }
                if tz < t {
                    t = tz;
                    axis = AXIS_Z;
                }
                let mut meets_slice = false;
                if let Some((distance, _)) = slice {
                    if distance < t {
                        t = distance;
                        meets_slice = true;
                    }
                }
                if !t.is_finite() {
                    // Nothing left to cross: just drift.
                    ball.pos += ball.dir * remaining;
                    break;
                }
                if t > remaining {
                    ball.pos += ball.dir * remaining;
                    break;
                }

                ball.pos += ball.dir * t;
                remaining -= t.max(0.0);

                if meets_slice {
                    // The sliced face mirrors like any other, just not about an
                    // axis: the ball leaves on an angle the player did not plan.
                    let (_, normal) = slice.expect("a slice plane was chosen");
                    reflect_off(ball, normal);
                    ball.pos += ball.dir * PROBE;
                    continue;
                }

                // Look one probe-length past the face: that is the cell the
                // ball is entering, whichever direction it crossed the plane
                // in. Deciding on the plane itself picks the wrong side half
                // the time.
                let probe = ball.pos + ball.dir * PROBE;
                let (i, j, k) = cell_at(probe);

                if let Some(face) = crossed_face(i, j, k, axis) {
                    if face == window {
                        // Home: the window is the only way out, and the ball
                        // leaves it on its way back to the gun.
                        ball.pos = probe;
                        ball.phase = Phase::Home;
                        continue;
                    }
                    bounce_off(ball, face);
                    ball.pos += ball.dir * PROBE;
                    continue;
                }

                // A ball wider than a cell can be stopped by the opening
                // itself, before it ever reaches whatever stands behind it.
                // Balls that fit inside one cell can pass through every opening
                // the grid can present, so they never pay for this test.
                let narrow = ball.needs_wide_openings()
                    && !fits_through(field, i, j, k, axis, ball.diameter);
                if narrow {
                    reflect(ball, axis);
                    ball.pos += ball.dir * PROBE;
                    continue;
                }

                match field.get(i, j, k) {
                    Entry::Empty => ball.pos = probe,
                    Entry::Block(_) => match cut_corner(field, i, j, k) {
                        // Threading the corner that was sliced off: the ball is
                        // past the block's surface, not into it.
                        Some(corner)
                            if slice_depth(probe, cell_min(i, j, k), corner) < SLICE_PLANE => {}
                        _ => {
                            let block = field.get(i, j, k).block();
                            let destroyed = field.damage(i, j, k);
                            out.push(Event::Hit {
                                cell: (i, j, k),
                                destroyed,
                                material: block
                                    .map(|block| block.material())
                                    .unwrap_or(super::grid::Material::Cheap),
                                spike: block.is_some_and(|block| block.spike),
                            });
                            reflect(ball, axis);
                            ball.pos += ball.dir * PROBE;
                        }
                    },
                    Entry::Device(device) => {
                        // A device has no volume: the ball flies straight on
                        // through it, and reaching it is the whole trigger. A
                        // scrambler may still change where the ball goes from
                        // here, but nothing in the field turns it around.
                        trigger(field, device, (i, j, k), ball, rng, out);
                        ball.pos = probe;
                    }
                }
            }
        }
    }

    StepResult::Alive
}

/// Whether a ball of `diameter` fits through the face it is crossing into
/// `(i, j, k)` along `axis`.
///
/// The opening is only as wide as the run of empty cells around it in the two
/// directions perpendicular to the crossing, which is what makes a single-cell
/// gap a wall to a ball wider than a cell.
fn fits_through(field: &Field, i: i32, j: i32, k: i32, axis: u8, diameter: f32) -> bool {
    let (a, b) = match axis {
        AXIS_X => (1, 2),
        AXIS_Y => (0, 2),
        _ => (0, 1),
    };
    free_span(field, i, j, k, a) >= diameter && free_span(field, i, j, k, b) >= diameter
}

/// The width of the empty run through a cell along `axis`, in meters.
///
/// A device leaves the run open: it has no volume, so a ball wide enough to
/// care about the width of an opening can still pass through a cell that holds
/// one. Blocks are what make an opening narrow.
fn free_span(field: &Field, i: i32, j: i32, k: i32, axis: usize) -> f32 {
    let mut cells = 1;
    for sign in [-1, 1] {
        let mut step = 1;
        loop {
            let cell = shift(i, j, k, axis, sign * step);
            if !super::grid::in_bounds(cell.0, cell.1, cell.2)
                || field.get(cell.0, cell.1, cell.2).block().is_some()
            {
                break;
            }
            cells += 1;
            step += 1;
        }
    }
    cells as f32 * CELL
}

fn shift(i: i32, j: i32, k: i32, axis: usize, by: i32) -> (i32, i32, i32) {
    match axis {
        0 => (i + by, j, k),
        1 => (i, j + by, k),
        _ => (i, j, k + by),
    }
}

fn reflect(ball: &mut Ball, axis: u8) {
    match axis {
        AXIS_X => ball.dir.x = -ball.dir.x,
        AXIS_Y => ball.dir.y = -ball.dir.y,
        _ => ball.dir.z = -ball.dir.z,
    }
    ball.dir = ball.dir.normalize_or_zero();
}

/// Bounce a ball off a face of the cube, from either side of it.
fn bounce_off(ball: &mut Ball, face: Face) {
    reflect(ball, match face.axis() {
        0 => AXIS_X,
        1 => AXIS_Y,
        _ => AXIS_Z,
    });
}

/// Mirror a ball about a face with an arbitrary normal, which points into the
/// block the face belongs to.
fn reflect_off(ball: &mut Ball, normal: Vec3) {
    let along = ball.dir.dot(normal);
    if along > 0.0 {
        ball.dir = (ball.dir - normal * (2.0 * along)).normalize_or_zero();
    }
}

/// The corner a cut block had sliced off, if there is a cut block in this cell.
fn cut_corner(field: &Field, i: i32, j: i32, k: i32) -> Option<super::grid::Corner> {
    match field.get(i, j, k).block().map(|block| block.shape) {
        Some(Shape::Cut { corner }) => Some(corner),
        _ => None,
    }
}

/// Where a ball travelling through a sliced-off corner meets the face the slice
/// left behind, and the normal of that face. `None` when no such face is ahead
/// of it inside this cell.
fn slice_ahead(field: &Field, pos: Vec3, dir: Vec3) -> Option<(f32, Vec3)> {
    let (i, j, k) = cell_at(pos);
    let corner = cut_corner(field, i, j, k)?;
    let depth = slice_depth(pos, cell_min(i, j, k), corner);
    if depth >= SLICE_PLANE {
        // Inside the block's own half of the cell: nothing to cross here.
        return None;
    }
    let normal = corner.slant_normal();
    let into = dir.dot(normal);
    if into <= EPS {
        return None;
    }
    // `slice_depth` falls by one cell width per meter travelled along the
    // normal's own axis, so the distance to the face is the deficit over the
    // rate it is being closed at.
    let distance = (SLICE_PLANE - depth) * CELL / (into * SQRT_THREE);
    Some((distance, normal))
}

fn trigger(
    field: &mut Field,
    device: Device,
    at: (i32, i32, i32),
    ball: &mut Ball,
    rng: &mut Rng,
    out: &mut Vec<Event>,
) {
    match device {
        Device::Laser { .. } => {
            let Some(shot) = super::devices::trigger_laser(field, at) else {
                return;
            };
            out.push(Event::Laser { at, shot });
        }
        Device::BallPickup => {
            field.set(at.0, at.1, at.2, Entry::Empty);
            out.push(Event::BallPickup { at });
        }
        // Every ball that reaches a scrambler is sent somewhere new. The device
        // is what the round spends, not the effect: one scrambler can scatter a
        // whole volley, and then it leaves with the round.
        Device::Scrambler { .. } => {
            super::devices::mark_scrambler_triggered(field, at);
            ball.dir = scrambled_direction(rng);
            ball.scrambled = true;
            out.push(Event::Scrambled {
                pos: ball.pos,
                spawned_at: None,
            });
        }
    }
}

/// Find the first free cell ahead of a stalled ball, for the anti-loop
/// intervention. Returns `None` when the whole search runs into solid cells.
pub fn free_cell_ahead(field: &Field, ball: &Ball) -> Option<(i32, i32, i32)> {
    for n in 0..=LOOP_SEARCH_CELLS {
        let p = ball.pos + ball.dir * (n as f32 * CELL);
        let (i, j, k) = cell_at(p);
        if !super::grid::in_bounds(i, j, k) {
            return None;
        }
        if field.get(i, j, k).is_empty() {
            return Some((i, j, k));
        }
    }
    None
}
