//! Playing back a laser firing.
//!
//! The damage is already done by the time this runs — the grid decided it the
//! moment a ball touched the laser. What the player needs is to be *shown* which
//! lines were cleared, because a laser that fires out of sight is otherwise
//! indistinguishable from nothing happening.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Mesh3D, Transform, Vec3};

use crate::game::components::RigRefs;
use crate::game::effects::{flash_cell, scaled};
use crate::game::settings::Settings;
use crate::game::tuning::*;
use crate::sim::devices::{AXIS_X, AXIS_Y, AXIS_Z};
use crate::sim::grid::cell_center;
use crate::sim::tuning::CUBE_SIDE;

/// One laser firing, played back over a quarter of a second.
struct Sweep {
    /// Where the laser stood, in the cube's own space.
    origin: Vec3,
    /// The cells it damaged, with how far along the sweep each one sits.
    reached: Vec<((i32, i32, i32), f32)>,
    elapsed: f32,
    beams: Vec<(Entity, u8, i8)>,
    flashed: usize,
}

/// Every laser firing currently being played back.
#[derive(Resource, Default)]
pub struct Lasers {
    sweeps: Vec<Sweep>,
    /// Which beams of the pool the next sweep takes.
    next_beam: usize,
}

/// Start the playback for one firing.
pub fn start(world: &mut World, at: (i32, i32, i32), axes: u8, cells: &[(i32, i32, i32)]) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    if refs.laser_beams.is_empty() {
        return;
    }
    let origin = cell_center(at.0, at.1, at.2);
    let mut reached: Vec<((i32, i32, i32), f32)> = cells
        .iter()
        .map(|cell| {
            (
                *cell,
                arrival_progress(origin, cell_center(cell.0, cell.1, cell.2), axes),
            )
        })
        .collect();
    reached.sort_by(|a, b| a.1.total_cmp(&b.1));

    let mut lasers = world.resource_mut::<Lasers>();
    let mut beams = Vec::new();
    for axis in [AXIS_X, AXIS_Y, AXIS_Z] {
        if axes & axis == 0 {
            continue;
        }
        for direction in [-1i8, 1i8] {
            let entity = refs.laser_beams[lasers.next_beam % refs.laser_beams.len()];
            lasers.next_beam = lasers.next_beam.wrapping_add(1);
            beams.push((entity, axis, direction));
        }
    }
    lasers.sweeps.push(Sweep {
        origin,
        reached,
        elapsed: 0.0,
        beams,
        flashed: 0,
    });
}

/// Sweep every beam on, flash what it passes, and put away what has finished.
pub fn update(world: &mut World, dt: f32) {
    let mut sweeps = std::mem::take(&mut world.resource_mut::<Lasers>().sweeps);
    if sweeps.is_empty() {
        return;
    }
    let sweep_scale = world.resource::<Settings>().0.laser_sweep.scale();
    for sweep in sweeps.iter_mut() {
        sweep.elapsed += dt;
        // How long the beam takes is one of the player's comfort settings.
        let sweep_secs = LASER_SWEEP_SECS * sweep_scale;
        let progress = (sweep.elapsed / sweep_secs).clamp(0.0, 1.0);
        let fade = 1.0 - ((sweep.elapsed - sweep_secs) / LASER_FADE_SECS).clamp(0.0, 1.0);

        for (entity, axis, direction) in sweep.beams.clone() {
            let length = reach_to_face(sweep.origin, axis, direction) * progress;
            if let Some(mut transform) = world.get_mut::<Transform>(entity) {
                transform.translation =
                    sweep.origin + direction_axis(axis) * (direction as f32 * length * 0.5);
                transform.scale = beam_scale(axis, length);
            }
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
                mesh.emissive = scaled(LASER_BEAM_COLOR, fade * LASER_LIGHT_PEAK);
            }
        }
        flash_along_the_beam(world, sweep, progress);
    }

    let done_after = sweep_scale * LASER_SWEEP_SECS + LASER_FADE_SECS;
    sweeps.retain(|sweep| {
        let done = sweep.elapsed >= done_after;
        if done {
            for (entity, _, _) in &sweep.beams {
                if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
                    transform.scale = Vec3::ZERO;
                }
            }
        }
        !done
    });
    world.resource_mut::<Lasers>().sweeps = sweeps;
}

/// Flash each cell the beam has reached by now, once.
fn flash_along_the_beam(world: &mut World, sweep: &mut Sweep, progress: f32) {
    while sweep.flashed < sweep.reached.len() {
        let (cell, at) = sweep.reached[sweep.flashed];
        if at > progress {
            break;
        }
        flash_cell(world, cell);
        sweep.flashed += 1;
    }
}

/// How far along the beam a cell sits: the distance from the laser to it,
/// measured the way the beam travels.
fn arrival_progress(origin: Vec3, cell: Vec3, axes: u8) -> f32 {
    let axis = if axes & AXIS_X != 0 {
        AXIS_X
    } else if axes & AXIS_Y != 0 {
        AXIS_Y
    } else {
        AXIS_Z
    };
    let delta = (cell - origin).abs();
    let along = match axis {
        AXIS_X => delta.x,
        AXIS_Y => delta.y,
        _ => delta.z,
    };
    along / CUBE_SIDE
}

/// How far the beam reaches from `from` before it meets the cube's own face.
fn reach_to_face(from: Vec3, axis: u8, direction: i8) -> f32 {
    let half = CUBE_SIDE * 0.5;
    let (at, low, high) = match axis {
        AXIS_X => (from.x, -half, half),
        AXIS_Y => (from.y, -half, half),
        _ => (from.z, -half, half),
    };
    if direction > 0 {
        high - at
    } else {
        at - low
    }
}

fn direction_axis(axis: u8) -> Vec3 {
    match axis {
        AXIS_X => Vec3::X,
        AXIS_Y => Vec3::Y,
        _ => Vec3::Z,
    }
}

fn beam_scale(axis: u8, length: f32) -> Vec3 {
    match axis {
        AXIS_X => Vec3::new(length, LASER_BEAM_THICKNESS, LASER_BEAM_THICKNESS),
        AXIS_Y => Vec3::new(LASER_BEAM_THICKNESS, length, LASER_BEAM_THICKNESS),
        _ => Vec3::new(LASER_BEAM_THICKNESS, LASER_BEAM_THICKNESS, length),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(n: i32) -> Vec3 {
        cell_center(n, n, n)
    }

    #[test]
    fn a_beam_reaches_the_cube_s_face_from_where_it_stands() {
        let at = cell(4);
        let half = CUBE_SIDE * 0.5;
        assert!((reach_to_face(at, AXIS_X, 1) - (half - at.x)).abs() < 1e-4);
        assert!((reach_to_face(at, AXIS_X, -1) - (at.x + half)).abs() < 1e-4);
        assert!((reach_to_face(at, AXIS_Z, 1) - (half - at.z)).abs() < 1e-4);
    }

    #[test]
    fn the_beam_arm_is_scaled_along_the_axis_it_fires_on() {
        let scale = beam_scale(AXIS_Y, 0.5);
        assert!((scale.y - 0.5).abs() < 1e-6);
        assert!((scale.x - LASER_BEAM_THICKNESS).abs() < 1e-6);
    }

    #[test]
    fn a_cell_further_down_the_beam_is_reached_later() {
        let origin = cell(0);
        let near = arrival_progress(origin, cell(2), AXIS_X);
        let far = arrival_progress(origin, cell(crate::sim::tuning::GRID_N - 1), AXIS_X);
        assert!(near < far);
        assert!((0.0..=1.0).contains(&far));
    }
}
