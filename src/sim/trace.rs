//! The aim line: where a shot would go, and what it would land on.
//!
//! The line is the player's only read of the room before spending the magazine,
//! so it follows the same reflections a ball will and stops at the first block
//! or device it reaches: everything past that point depends on blocks that are
//! about to be destroyed.

use glam::Vec3;

use super::devices::{AXIS_X, AXIS_Y, AXIS_Z};
use super::grid::{cell_at, next_plane, Entry, Field};
use super::tuning::*;

const PROBE: f32 = 1e-4;

/// What the aim line shows: the polyline it draws, and the first thing on it.
#[derive(Clone, Debug, Default)]
pub struct Trace {
    /// Points along the line, starting at `origin`.
    pub points: Vec<Vec3>,
    /// The first occupied cell, how far along the line it sits, and what it is.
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

/// The first occupied cell along a line, with how far away it is.
///
/// Used for the readout of whatever the gun is pointed at. The line reflects
/// off the room's surfaces exactly as a ball does, up to
/// [`AIM_LINE_REFLECTIONS`] times, so the readout matches the line the player is
/// looking at.
pub fn raycast(
    field: &Field,
    origin: Vec3,
    dir: Vec3,
    max_dist: f32,
) -> Option<((i32, i32, i32), f32, Entry)> {
    trace(field, origin, dir, max_dist, AIM_LINE_REFLECTIONS).hit
}

/// Walk a line through the room: a straight run, a reflection off whatever
/// surface it meets, and so on, stopping at the first occupied cell or once
/// `max_reflections` surfaces have been used.
pub fn trace(
    field: &Field,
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
        let tx = next_plane(pos.x, dir.x, X_MIN);
        let ty = next_plane(pos.y, dir.y, Y_MIN);
        let tz = next_plane(LAUNCH_Z - pos.z, -dir.z, 0.0);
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

        // Which surfaces the line can meet. The side walls, the floor, the
        // ceiling and the far wall reflect; the launch plane collects a line
        // heading home, and there is nothing beyond it for a line heading out.
        let wall = match axis {
            AXIS_X => !(0..GRID_W).contains(&i),
            AXIS_Y => !(0..GRID_H).contains(&j),
            _ => k >= GRID_D,
        };
        if axis == AXIS_Z && k < 0 {
            out.points.push(pos);
            return out;
        }
        if !wall {
            if !(0..GRID_D).contains(&k) {
                // The muzzle's own space, behind the launch plane and running
                // parallel to it: there is no surface to bounce off, and none
                // of the grid is out here to hit.
                if dir.z >= 0.0 {
                    out.points.push(pos);
                    return out;
                }
            } else {
                let entry = field.get(i, j, k);
                if !entry.is_empty() {
                    out.points.push(pos);
                    out.hit = Some(((i, j, k), travelled, entry));
                    return out;
                }
            }
            pos = probe;
            continue;
        }

        out.points.push(pos);
        if reflections >= max_reflections {
            return out;
        }
        reflections += 1;
        if axis == AXIS_Z {
            dir.z = -dir.z;
        } else if axis == AXIS_X {
            dir.x = -dir.x;
        } else {
            dir.y = -dir.y;
        }
        pos += dir * PROBE;
    }
    out
}
