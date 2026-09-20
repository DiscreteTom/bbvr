//! Playing back a laser firing.
//!
//! The damage is already done by the time this runs — the grid decided it the
//! moment a ball touched the laser. What the player needs is to be *shown*
//! which lines were cleared, because a laser that fires out of sight is
//! otherwise indistinguishable from nothing happening.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Light3D, Mesh3D, Transform, Vec3};

use crate::game::components::{Game, RigRefs};
use crate::game::effects::{flash_cell, pulse_light, scaled};
use crate::game::settings::Settings;
use crate::game::tuning::*;
use crate::sim::devices::{AXIS_X, AXIS_Y, AXIS_Z};
use crate::sim::grid::cell_center;
use crate::sim::tuning::{LAUNCH_Z, X_MAX, X_MIN, Y_MAX, Y_MIN, Z_FAR};

/// One laser firing, played back over a third of a second.
struct Sweep {
    /// Where the laser stood, in world space.
    origin: Vec3,
    /// The cells it damaged, with how far along the sweep each one sits, in the
    /// order the beam reaches them.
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
    let (sweep_scale, light_scale) = {
        let settings = world.resource::<Settings>().0;
        (settings.laser_sweep.scale(), settings.room_light.scale())
    };
    let mut peak = 0.0f32;

    for sweep in sweeps.iter_mut() {
        sweep.elapsed += dt;
        // How long the beam takes is one of the player's comfort settings.
        let sweep_secs = LASER_SWEEP_SECS * sweep_scale;
        let progress = (sweep.elapsed / sweep_secs).clamp(0.0, 1.0);
        let fade = 1.0 - ((sweep.elapsed - sweep_secs) / LASER_FADE_SECS).clamp(0.0, 1.0);
        peak = peak.max(fade);

        for (entity, axis, direction) in sweep.beams.clone() {
            let length = reach_to_wall(sweep.origin, axis, direction) * progress;
            if let Some(mut transform) = world.get_mut::<Transform>(entity) {
                transform.translation =
                    sweep.origin + direction_axis(axis) * (direction as f32 * length * 0.5);
                transform.scale = beam_scale(axis, length);
            }
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
                mesh.emissive = scaled(LASER_BEAM_COLOR, fade);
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
    light_the_room(world, peak * light_scale);
}

/// Flash every damaged cell the beam has reached by now, in the order it
/// reaches them.
fn flash_along_the_beam(world: &mut World, sweep: &mut Sweep, progress: f32) {
    while sweep.flashed < sweep.reached.len() {
        let (cell, arrival) = sweep.reached[sweep.flashed];
        if arrival > progress {
            break;
        }
        sweep.flashed += 1;
        flash_cell(world, cell);
        pulse_light(world, cell);
    }
}

/// Where a cell sits along a laser's sweep, as a fraction of the beam's reach.
fn arrival_progress(center: Vec3, at: Vec3, axes: u8) -> f32 {
    let mut best = f32::MAX;
    for axis in [AXIS_X, AXIS_Y, AXIS_Z] {
        if axes & axis == 0 {
            continue;
        }
        let direction = direction_axis(axis);
        let along = (at - center).dot(direction);
        let reach = reach_to_wall(center, axis, if along >= 0.0 { 1 } else { -1 });
        if reach <= 1e-4 {
            continue;
        }
        best = best.min(along.abs() / reach);
    }
    best
}

/// Distance from a point to the room's surface along one axis and direction.
fn reach_to_wall(from: Vec3, axis: u8, direction: i8) -> f32 {
    let (coordinate, ahead, behind) = match axis {
        AXIS_X => (from.x, X_MAX, X_MIN),
        AXIS_Y => (from.y, Y_MAX, Y_MIN),
        _ => (from.z, LAUNCH_Z, Z_FAR),
    };
    let limit = if direction > 0 { ahead } else { behind };
    ((limit - coordinate) * direction as f32).max(0.0)
}

fn direction_axis(axis: u8) -> Vec3 {
    match axis {
        AXIS_X => Vec3::X,
        AXIS_Y => Vec3::Y,
        _ => Vec3::Z,
    }
}

fn beam_scale(axis: u8, length: f32) -> Vec3 {
    let thickness = LASER_BEAM_THICKNESS;
    match axis {
        AXIS_X => Vec3::new(length, thickness, thickness),
        AXIS_Y => Vec3::new(thickness, length, thickness),
        _ => Vec3::new(thickness, thickness, length),
    }
}

/// The room brightens while a laser is firing and falls back as the beam fades.
fn light_the_room(world: &mut World, peak: f32) {
    if world.resource::<Game>().0.state == crate::sim::State::Lost {
        // The run is over: the room stays dark even if a beam is still fading.
        return;
    }
    let Some(light) = world.get_resource::<RigRefs>().map(|refs| refs.light) else {
        return;
    };
    if let Some(mut key) = world.get_mut::<Light3D>(light) {
        key.energy = KEY_LIGHT_ENERGY * (1.0 + LASER_LIGHT_PEAK * peak);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::Views;
    use crate::game::effects::test_support::{beam_pool, world_with};
    use crate::game::tuning::{KEY_LIGHT_ENERGY, LOSS_LIGHT_ENERGY};
    use crate::sim::grid::idx;
    use draclyn::ecs::prelude::{Entity, World};
    use draclyn::{Color, Light3D};

    fn refs_for(world: &mut World, beams: Vec<Entity>) -> Entity {
        let light = world
            .spawn((Light3D::default(), draclyn::DirectionalLight3D::default()))
            .id();
        world.insert_resource(RigRefs {
            origin: light,
            camera: light,
            gun: light,
            hud: light,
            aim_line: Vec::new(),
            barrel: light,
            magazine: Vec::new(),
            flight_marks: Vec::new(),
            light,
            impact_lights: Vec::new(),
            laser_beams: beams,
        });
        light
    }

    /// A block standing in a cell, so the sweep has something to flash there.
    fn block_in(world: &mut World, cell: (i32, i32, i32)) -> Entity {
        let entity = world
            .spawn((
                Mesh3D::cube(0.3, Color::rgb(1.0, 0.9, 0.2)),
                Transform::default(),
            ))
            .id();
        {
            let mut views = world.resource_mut::<Views>();
            if views.cells.is_empty() {
                views.resize(cell_count());
            }
            views.cells[idx(cell.0, cell.1, cell.2)] = Some(entity);
        }
        entity
    }

    fn cell_count() -> usize {
        (crate::sim::tuning::GRID_W * crate::sim::tuning::GRID_H * crate::sim::tuning::GRID_D)
            as usize
    }

    #[test]
    fn a_beam_reaches_the_wall_behind_every_cell_it_can_hit() {
        let center = cell_center(6, 5, 5);
        assert!(
            (reach_to_wall(center, AXIS_X, -1) - (center.x - X_MIN)).abs() < 1e-4,
            "the -x beam runs to the -x wall"
        );
        assert!(
            (reach_to_wall(center, AXIS_X, 1) - (X_MAX - center.x)).abs() < 1e-4,
            "the +x beam runs to the +x wall"
        );
        assert!(
            (reach_to_wall(center, AXIS_Z, -1) - (center.z - Z_FAR)).abs() < 1e-4,
            "the beam into the room runs to the far wall"
        );
        assert!(
            (reach_to_wall(center, AXIS_Z, 1) - (LAUNCH_Z - center.z)).abs() < 1e-4,
            "the beam toward the player stops at the launch plane"
        );
    }

    #[test]
    fn a_cell_is_reached_when_the_beam_has_traveled_that_far() {
        let at = cell_center(6, 5, 5);
        let near = cell_center(6, 5, 7);
        let far = cell_center(6, 5, 20);
        assert!(arrival_progress(at, near, AXIS_Z) < arrival_progress(at, far, AXIS_Z));
        assert!(
            arrival_progress(at, at, AXIS_Z) <= 1e-4,
            "the laser's own cell is reached instantly"
        );
    }

    #[test]
    fn a_laser_sweeps_its_lines_flashing_what_it_hit_and_then_cleans_up() {
        let mut world = world_with(2);
        let near = block_in(&mut world, (6, 5, 8));
        let far = block_in(&mut world, (6, 5, 18));
        let beams = beam_pool(&mut world, 4);
        let light = refs_for(&mut world, beams.clone());

        start(&mut world, (6, 5, 5), AXIS_Z, &[(6, 5, 8), (6, 5, 18)]);
        assert_eq!(world.resource::<Lasers>().sweeps.len(), 1);

        // Play the sweep back frame by frame: the near cell has to light up
        // before the far one, which is the whole point of showing the beam.
        let cells = [near, far];
        let mut first_lit: [Option<u32>; 2] = [None, None];
        for frame in 0..40u32 {
            // The whole frame's effects, because the flash is applied to the
            // mesh by the impact feedback rather than by the sweep itself.
            crate::game::effects::update(&mut world, 1.0 / 60.0);
            if frame == 2 {
                assert!(
                    world.get::<Mesh3D>(far).expect("far block").emissive.b <= 1e-3,
                    "the far cell has not been reached yet"
                );
                assert!(
                    world.get::<Light3D>(light).expect("key light").energy > KEY_LIGHT_ENERGY,
                    "the room brightens while the beam is out"
                );
            }
            for (slot, entity) in cells.iter().enumerate() {
                if first_lit[slot].is_none()
                    && world.get::<Mesh3D>(*entity).expect("block").emissive.b > 0.5
                {
                    first_lit[slot] = Some(frame);
                }
            }
        }
        let near_frame = first_lit[0].expect("the beam flashes the near cell");
        let far_frame = first_lit[1].expect("the beam reaches the far cell too");
        assert!(
            near_frame < far_frame,
            "the beam flashes the cells in the order it reaches them: \
             near at frame {near_frame}, far at frame {far_frame}"
        );
        assert!(world.resource::<Lasers>().sweeps.is_empty());
        assert_eq!(
            world.get::<Transform>(beams[0]).expect("beam").scale,
            Vec3::ZERO,
            "the beam is put away"
        );
    }

    #[test]
    fn a_laser_fading_does_not_light_the_room_back_up_after_the_loss() {
        let mut world = world_with(11);
        let beams = beam_pool(&mut world, 2);
        let light = refs_for(&mut world, beams);
        start(&mut world, (6, 5, 5), AXIS_X, &[]);
        world.resource_mut::<Game>().0.state = crate::sim::State::Lost;
        if let Some(mut key) = world.get_mut::<Light3D>(light) {
            key.energy = LOSS_LIGHT_ENERGY;
        }

        crate::game::effects::update(&mut world, 1.0 / 60.0);

        assert_eq!(
            world.get::<Light3D>(light).expect("key light").energy,
            LOSS_LIGHT_ENERGY,
            "the loss presentation owns the room's light"
        );
    }
}
