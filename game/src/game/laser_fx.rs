//! Playing back a laser firing.
//!
//! The damage is already done by the time this runs — the grid decided it the
//! moment a ball touched the laser. What the player needs is to be *shown* which
//! lines were cleared, because a laser that fires out of sight is otherwise
//! indistinguishable from nothing happening.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Mesh3D, Transform, Vec3};

use crate::game::components::RigRefs;
use crate::game::effects::scaled;
use crate::game::tuning::*;
use crate::sim::devices::{LaserShot, AXIS_X, AXIS_Y, AXIS_Z};
use crate::sim::grid::cell_center;
use crate::sim::tuning::CUBE_SIDE;

/// One laser firing, played back over a quarter of a second.
struct Sweep {
    /// The laser that fired, so same-frame firings share one sweep.
    source: (i32, i32, i32),
    /// The grid lines this laser fired along.
    axes: u8,
    /// Where the laser stood, in the cube's own space.
    origin: Vec3,
    /// The cells it damaged, how far along the sweep each one sits, and whether
    /// that hit broke its block.
    reached: Vec<((i32, i32, i32), f32, bool)>,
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

impl Lasers {
    /// Whether a laser is still sweeping and may yet start score flights.
    pub(crate) fn has_pending(&self) -> bool {
        !self.sweeps.is_empty()
    }
}

/// Start the playback for one firing.
pub fn start(world: &mut World, at: (i32, i32, i32), shot: &LaserShot) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    if refs.laser_beams.is_empty() {
        return;
    }
    let origin = cell_center(at.0, at.1, at.2);
    let mut reached: Vec<((i32, i32, i32), f32, bool)> = shot
        .cells
        .iter()
        .map(|cell| {
            (
                *cell,
                arrival_progress(origin, cell_center(cell.0, cell.1, cell.2), shot.axes),
                shot.destroyed_cells.contains(cell),
            )
        })
        .collect();
    reached.sort_by(|a, b| a.1.total_cmp(&b.1));

    let mut lasers = world.resource_mut::<Lasers>();
    // Every ball reaching the laser is a real firing and keeps its damage
    // entries, but all firings from one source on one frame are one visual
    // event. A shared sweep preserves every hit without multiplying beams,
    // particle bursts and score flights by the magazine size.
    if let Some(sweep) = lasers
        .sweeps
        .iter_mut()
        .find(|sweep| sweep.source == at && sweep.axes == shot.axes && sweep.elapsed == 0.0)
    {
        sweep.reached.extend(reached);
        sweep.reached.sort_by(|a, b| a.1.total_cmp(&b.1));
        return;
    }
    let mut beams = Vec::new();
    for axis in [AXIS_X, AXIS_Y, AXIS_Z] {
        if shot.axes & axis == 0 {
            continue;
        }
        for direction in [-1i8, 1i8] {
            let entity = refs.laser_beams[lasers.next_beam % refs.laser_beams.len()];
            lasers.next_beam = lasers.next_beam.wrapping_add(1);
            beams.push((entity, axis, direction));
        }
    }
    lasers.sweeps.push(Sweep {
        source: at,
        axes: shot.axes,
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
    for sweep in sweeps.iter_mut() {
        sweep.elapsed += dt;
        let progress = (sweep.elapsed / LASER_SWEEP_SECS).clamp(0.0, 1.0);
        let fade = 1.0 - ((sweep.elapsed - LASER_SWEEP_SECS) / LASER_FADE_SECS).clamp(0.0, 1.0);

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

    let done_after = LASER_SWEEP_SECS + LASER_FADE_SECS;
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
        let (cell, at, destroyed) = sweep.reached[sweep.flashed];
        if at > progress {
            break;
        }
        super::feedback::block_hit(world, cell, destroyed);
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
    use crate::game::components::{RigRefs, Views};
    use crate::game::effects::test_support;
    use crate::game::spawn::{CubeParts, FaceParts};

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

    #[test]
    fn same_frame_firings_of_one_laser_share_a_sweep_and_every_hit() {
        let mut world = test_support::world_with(11);
        let marker = world.spawn(Transform::default()).id();
        let beam = world
            .spawn((
                Mesh3D::cuboid(Vec3::ONE, LASER_BEAM_COLOR),
                Transform::default(),
            ))
            .id();
        world.insert_resource(refs(marker, beam));
        let at = (4, 4, 4);
        let near = (4, 4, 6);
        let far = (4, 4, 8);

        start(
            &mut world,
            at,
            &LaserShot {
                axes: AXIS_Z,
                cells: vec![near],
                destroyed_cells: Vec::new(),
                destroyed: 0,
            },
        );
        start(
            &mut world,
            at,
            &LaserShot {
                axes: AXIS_Z,
                cells: vec![near, far],
                destroyed_cells: Vec::new(),
                destroyed: 0,
            },
        );

        let lasers = world.resource::<Lasers>();
        assert_eq!(lasers.sweeps.len(), 1, "the laser has one beam event");
        assert_eq!(
            lasers.sweeps[0].beams.len(),
            2,
            "the sweep uses one pair of beams, not one pair per ball"
        );
        assert_eq!(
            lasers.sweeps[0].reached.len(),
            3,
            "both firings keep every hit they dealt"
        );
    }

    #[test]
    fn a_laser_impact_lights_the_block_and_pulses_around_its_cell() {
        let mut world = test_support::world_with(11);
        world.insert_resource(crate::game::audio::Sfx::new());
        world.insert_resource(crate::game::score_popup::ScorePopups::new());
        let marker = world
            .spawn((
                Mesh3D::cube(IMPACT_FLASH_SIZE, IMPACT_FLASH_COLOR).blended(),
                Transform {
                    scale: Vec3::ZERO,
                    ..Default::default()
                },
            ))
            .id();
        let beam = world
            .spawn((
                Mesh3D::cuboid(Vec3::ONE, LASER_BEAM_COLOR),
                Transform::default(),
            ))
            .id();
        let at = (0, 4, 4);
        let struck = (4, 4, 4);
        let block = world
            .spawn((
                Mesh3D::cube(0.07, draclyn::Color::WHITE),
                Transform::default(),
            ))
            .id();
        let score = crate::game::container_score::spawn(&mut world, marker).unwrap();
        world.insert_resource(score);
        {
            let mut views = world.resource_mut::<Views>();
            views.resize((crate::sim::tuning::GRID_N.pow(3)) as usize);
            views.cells[crate::sim::grid::idx(struck.0, struck.1, struck.2)] = Some(block);
        }
        world.insert_resource(refs(marker, beam));

        start(
            &mut world,
            at,
            &LaserShot {
                axes: AXIS_X,
                cells: vec![struck],
                destroyed_cells: vec![struck],
                destroyed: 1,
            },
        );
        let arrival = arrival_progress(cell_center(at.0, at.1, at.2), cell_center(4, 4, 4), AXIS_X);
        crate::game::effects::update(&mut world, LASER_SWEEP_SECS * arrival);

        assert!(
            world.resource::<Lasers>().has_pending(),
            "the laser is still sweeping across the remaining cells"
        );
        let marker_transform = *world.get::<Transform>(marker).expect("the pulse marker");
        assert_eq!(
            marker_transform.translation,
            cell_center(struck.0, struck.1, struck.2),
            "the pulse is drawn around the block the beam reached"
        );
        assert!(
            world
                .get::<Mesh3D>(marker)
                .expect("the marker mesh")
                .color
                .a
                > 0.0,
            "the pulse is visible"
        );
        assert!(
            world
                .get::<Mesh3D>(block)
                .expect("the block mesh")
                .emissive
                .r
                > 0.0,
            "the struck block lights up like a ball impact"
        );
        let mut emitters =
            draclyn::ecs::prelude::QueryState::<&draclyn::Particles3D>::new(&mut world);
        assert_eq!(
            emitters.iter(&world).count(),
            1,
            "the shattered block leaves a particle burst"
        );
        assert_eq!(
            world
                .resource::<crate::game::score_popup::ScorePopups>()
                .active_len(),
            1,
            "the laser hit starts the same +1 flight as a ball hit"
        );
        let mut sounds =
            draclyn::ecs::prelude::QueryState::<&draclyn::AudioStreamPlayer2D>::new(&mut world);
        assert_eq!(
            sounds.iter(&world).count(),
            1,
            "the laser hit plays the shared block-impact sound"
        );

        crate::game::effects::update(&mut world, LASER_SWEEP_SECS + LASER_FADE_SECS);
        assert!(
            !world.resource::<Lasers>().has_pending(),
            "the playback is settled once every cell has been reached and the beam has faded"
        );
    }

    fn refs(marker: Entity, beam: Entity) -> RigRefs {
        RigRefs {
            origin: marker,
            camera: marker,
            gun: marker,
            aim_line: Vec::new(),
            barrel: marker,
            cube: CubeParts {
                root: marker,
                faces: std::array::from_fn(|_| FaceParts {
                    glass: marker,
                    frame: Vec::new(),
                    ribs: Vec::new(),
                }),
            },
            cage: crate::game::physics::ContainerCage { faces: [marker; 6] },
            light: marker,
            impact_flashes: vec![marker],
            laser_beams: vec![beam],
        }
    }
}
