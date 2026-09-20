//! The aim line: where a shot would go, and what it would land on.
//!
//! The line is the player's only read of the cube before spending the round's
//! ball, so it follows the same reflections a ball will — off the outside of the
//! closed faces, through the window, off the inside of the closed faces — and
//! stops at the first block it reaches. Devices do not stop it: a shot passes
//! through a device, so the line runs through it to whatever stands behind.

use glam::Vec3;

use super::devices::{AXIS_X, AXIS_Y, AXIS_Z};
use super::face::Face;
use super::grid::{cell_at, crossed_face, next_plane, Entry, Field};
use super::tuning::*;

const PROBE: f32 = 1e-4;

/// What the aim line shows: the polyline it draws, and the first thing on it.
#[derive(Clone, Debug, Default)]
pub struct Trace {
    /// Points along the line, starting at `origin`.
    pub points: Vec<Vec3>,
    /// The first block on the line, how far along it sits, and what it is. A
    /// device never appears here: the line passes through one.
    pub hit: Option<((i32, i32, i32), f32, Entry)>,
}

impl Trace {
    /// Total length of the polyline.
    pub fn length(&self) -> f32 {
        self.points
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .sum()
    }
}

/// The first block along a line, with how far away it is.
///
/// A device is not a hit: a ball passes through one, so the line does too. The
/// line reflects off the cube exactly as a ball does, up to
/// [`AIM_LINE_REFLECTIONS`] times, which is what makes it readable as the line
/// the shot will take.
pub fn raycast(
    field: &Field,
    window: Face,
    origin: Vec3,
    dir: Vec3,
    max_dist: f32,
) -> Option<((i32, i32, i32), f32, Entry)> {
    trace(field, window, origin, dir, max_dist, AIM_LINE_REFLECTIONS).hit
}

/// Walk a line through the cube: a straight run, a reflection off whatever
/// surface it meets, and so on, stopping at the first occupied cell or once
/// `max_reflections` surfaces have been used.
pub fn trace(
    field: &Field,
    window: Face,
    origin: Vec3,
    dir: Vec3,
    max_dist: f32,
    max_reflections: u32,
) -> Trace {
    let mut out = Trace {
        points: vec![origin],
        hit: None,
    };
    let mut pos = origin;
    let mut dir = dir.normalize_or_zero();
    if dir == Vec3::ZERO {
        return out;
    }
    let mut inside = Face::contains_point(pos);
    let mut travelled = 0.0;
    let mut reflections = 0;
    // Every crossing costs a real distance and the reflections are bounded, so
    // this only catches a pathological zero-length face crossing.
    let mut guard = 0u32;

    while travelled < max_dist {
        guard += 1;
        if guard > 100_000 {
            break;
        }

        if !inside {
            let Some((face, t)) = Face::entered_by(pos, dir) else {
                // Nothing ahead: the line runs its budget out in open space.
                out.points.push(pos + dir * (max_dist - travelled));
                break;
            };
            if t > max_dist - travelled {
                out.points.push(pos + dir * (max_dist - travelled));
                break;
            }
            pos += dir * t;
            travelled += t;
            out.points.push(pos);
            if reflections >= max_reflections {
                return out;
            }
            reflections += 1;
            if face == window {
                inside = true;
            } else {
                dir = mirrored(dir, face.axis());
            }
            pos += dir * PROBE;
            continue;
        }

        let tx = next_plane(pos.x, dir.x, LOCAL_MIN);
        let ty = next_plane(pos.y, dir.y, LOCAL_MIN);
        let tz = next_plane(pos.z, dir.z, LOCAL_MIN);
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
        if !t.is_finite() {
            break;
        }
        if t > max_dist - travelled {
            // The line's budget runs out before the next surface.
            out.points.push(pos + dir * (max_dist - travelled));
            break;
        }

        let probe = pos + dir * (t + PROBE);
        let (i, j, k) = cell_at(probe);
        pos += dir * t;
        travelled += t;

        if let Some(face) = crossed_face(i, j, k, axis) {
            out.points.push(pos);
            if reflections >= max_reflections {
                return out;
            }
            reflections += 1;
            if face == window {
                inside = false;
            } else {
                dir = mirrored(dir, face.axis());
            }
            pos += dir * PROBE;
            continue;
        }

        let entry = field.get(i, j, k);
        if entry.block().is_some() {
            out.points.push(pos);
            out.hit = Some(((i, j, k), travelled, entry));
            return out;
        }
        pos = probe;
    }
    out
}

fn mirrored(dir: Vec3, axis: usize) -> Vec3 {
    let mut dir = dir;
    dir[axis] = -dir[axis];
    dir
}
