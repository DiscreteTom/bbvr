//! The frame's events, and what the cube does about them.
//!
//! The player cannot watch every corner of the cube at once, so an event that
//! lands where they are not looking has to announce itself. This module owns
//! impact feedback — the flash on a struck block and the flash at the impact
//! point — and hands the rest of the frame's events to the effect that plays
//! them: a laser sweep, a collected pickup, a scrambled ball.
//!
//! Both flashes are geometry, not lights. A light would join every draw's light
//! table, so every lit fragment of the cube would run one more BRDF for every
//! impact still in flight; a field that is being shot at has several. The block
//! wears the flash in its own emissive term and the impact point gets an unlit
//! marker, which is the same signal for a fraction of the shading.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, Mesh3D, Transform, Vec3};

use crate::game::components::{RigRefs, Views};
use crate::game::muzzle_fx::Moment as MuzzleMoment;
use crate::game::tuning::*;
use crate::sim::grid::{cell_center, idx};
use crate::sim::Event;

/// The impact feedback that is still playing.
#[derive(Resource, Default)]
pub struct Effects {
    /// Block entities mid-flash, and the seconds each has left.
    flashes: Vec<(Entity, f32)>,
    /// Impact markers in use, and the seconds each has left.
    markers: Vec<(Entity, f32)>,
    /// Which marker of the pool the next impact takes.
    next_marker: usize,
}

/// Start whatever this frame's events call for.
pub fn on_events(world: &mut World, events: &[Event]) {
    for event in events {
        match event {
            Event::BallFired { at, dir } => muzzle_burst(world, MuzzleMoment::Fired, *at, *dir),
            Event::Collected { at } => muzzle_burst(world, MuzzleMoment::Home, *at, Vec3::ZERO),
            Event::Hit { cell, destroyed } => {
                impact_cell(world, *cell);
                if *destroyed {
                    break_burst(world, *cell);
                }
            }
            Event::Laser { at, shot } => super::laser_fx::start(world, *at, shot),
            Event::BallPickup { at } => super::flight::start(world, *at),
            Event::GoldenFound { at } => pulse_flash(world, *at),
            // A scrambler arriving in front of a stalled ball gets the same
            // light every other event gets, so it reads as a thing that
            // happened rather than as the ball glitching.
            Event::Scrambled {
                spawned_at: Some(cell),
                ..
            } => pulse_flash(world, *cell),
            _ => {}
        }
    }
}

/// Play the full impact read on a block: light its surface and pulse around
/// its cell. Balls and lasers both use this, so every source of damage reads
/// the same wherever the player is looking.
pub(super) fn impact_cell(world: &mut World, cell: (i32, i32, i32)) {
    flash_cell(world, cell);
    pulse_flash(world, cell);
}

/// Move every effect on, and let the finished ones go.
pub fn update(world: &mut World, dt: f32) {
    // The sweep runs first: it is what starts the flashes along the beam, and
    // applying them in the same frame keeps the beam and the blocks it passes
    // in step.
    super::laser_fx::update(world, dt);
    flashes_and_markers(world, dt);
    super::wall_fx::update(world, dt);
    super::break_fx::update(world, dt);
    super::muzzle_fx::update(world, dt);
    super::flight::update(world, dt);
}

/// A short spark at the muzzle, in the room's own space.
fn muzzle_burst(world: &mut World, moment: MuzzleMoment, at: Vec3, dir: Vec3) {
    let Some(room) = world.get_resource::<RigRefs>().map(|refs| refs.cube.root) else {
        return;
    };
    super::muzzle_fx::start(world, room, moment, at, dir);
}

/// A broken block's own moment: the impact read, then the sparks it leaves.
fn break_burst(world: &mut World, cell: (i32, i32, i32)) {
    let Some(room) = world.get_resource::<RigRefs>().map(|refs| refs.cube.root) else {
        return;
    };
    super::break_fx::start(world, room, cell);
}

/// A point of the cube, for the things that cannot be parented to it — flashes
/// and sounds. The cube lives in its own space, which is the space the scene is
/// drawn in, so a cube-local point is already where the thing goes.
pub fn world_at(_world: &World, cell: (i32, i32, i32)) -> Vec3 {
    cell_center(cell.0, cell.1, cell.2)
}

/// Light the struck cell: the player may well be looking somewhere else, and a
/// hit has to be perceivable through more than the number in the readout.
pub(super) fn flash_cell(world: &mut World, cell: (i32, i32, i32)) {
    let Some(entity) = block_entity(world, cell) else {
        return;
    };
    let mut effects = world.resource_mut::<Effects>();
    if !effects.flashes.iter().any(|(known, _)| *known == entity) {
        effects.flashes.push((entity, IMPACT_FLASH_SECS));
    }
}

/// A short flash at the impact point, so a hit reads from outside the cube.
///
/// The marker is drawn around the struck cell, so the block it marks cannot
/// hide it: a hit on the far side of the field is still seen from the player's
/// side of the cube.
pub(super) fn pulse_flash(world: &mut World, cell: (i32, i32, i32)) {
    pulse_at(world, world_at(world, cell));
}

/// Pulse the same impact marker at a point rather than around a cell. The room's
/// own wall has no cell of its own, so its flash is placed exactly where the
/// ball met the surface.
pub(super) fn pulse_at(world: &mut World, at: Vec3) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let pool = refs.impact_flashes.len();
    if pool == 0 {
        return;
    }
    let entity = {
        let mut effects = world.resource_mut::<Effects>();
        let entity = refs.impact_flashes[effects.next_marker % pool];
        effects.next_marker = effects.next_marker.wrapping_add(1);
        effects.markers.retain(|(known, _)| *known != entity);
        effects.markers.push((entity, IMPACT_FLASH_SECS));
        entity
    };
    if let Some(mut transform) = world.get_mut::<Transform>(entity) {
        transform.translation = at;
        transform.scale = Vec3::ONE;
    }
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.color = flash_colour(1.0);
    }
}

/// The flash's colour at `strength`: the marker's own tint, faded through its
/// alpha so the blend brings it in and out rather than the tint going black.
fn flash_colour(strength: f32) -> Color {
    Color::rgba(
        IMPACT_FLASH_COLOR.r,
        IMPACT_FLASH_COLOR.g,
        IMPACT_FLASH_COLOR.b,
        strength,
    )
}

fn block_entity(world: &World, cell: (i32, i32, i32)) -> Option<Entity> {
    let views = world.resource::<Views>();
    views
        .cells
        .get(idx(cell.0, cell.1, cell.2))
        .copied()
        .flatten()
}

/// Fade the impact flashes out, and put away the markers that have finished.
fn flashes_and_markers(world: &mut World, dt: f32) {
    let mut flashes = std::mem::take(&mut world.resource_mut::<Effects>().flashes);
    for (entity, left) in flashes.iter_mut() {
        *left -= dt;
        let strength = (*left / IMPACT_FLASH_SECS).clamp(0.0, 1.0);
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
            mesh.emissive = scaled(IMPACT_FLASH_COLOR, strength);
        }
    }
    flashes.retain(|(entity, left)| {
        if *left > 0.0 {
            return true;
        }
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
            mesh.emissive = Color::rgb(0.0, 0.0, 0.0);
        }
        false
    });

    let mut markers = std::mem::take(&mut world.resource_mut::<Effects>().markers);
    for (entity, left) in markers.iter_mut() {
        *left -= dt;
        let strength = (*left / IMPACT_FLASH_SECS).clamp(0.0, 1.0);
        // The marker grows as it fades, so the flash reads as a puff leaving
        // the cell rather than as a box switching off.
        let grow = 1.0 + (1.0 - strength) * IMPACT_FLASH_GROWTH;
        if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
            transform.scale = Vec3::splat(grow);
        }
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
            mesh.color = flash_colour(strength);
        }
    }
    markers.retain(|(entity, left)| {
        if *left > 0.0 {
            return true;
        }
        if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
            transform.scale = Vec3::ZERO;
        }
        false
    });

    let mut effects = world.resource_mut::<Effects>();
    effects.flashes = flashes;
    effects.markers = markers;
}

/// A colour turned down toward black, for fading a flash out.
pub(super) fn scaled(color: Color, k: f32) -> Color {
    Color::rgb(color.r * k, color.g * k, color.b * k)
}

#[cfg(test)]
pub(crate) mod test_support {
    use draclyn::ecs::prelude::World;
    use draclyn::Vec3;

    use crate::game::components::{Aim, CubePose, Game, Views};
    use crate::sim::Sim;

    /// A world with only what the view's effects need, so each effect can be
    /// played back without a renderer.
    pub fn world_with(seed: u64) -> World {
        let mut world = World::new();
        world.insert_resource(super::Effects::default());
        world.insert_resource(crate::game::laser_fx::Lasers::default());
        world.insert_resource(crate::game::flight::Flights::default());
        world.insert_resource(crate::game::balls::Balls::default());
        world.insert_resource(crate::game::settings::Settings::default());
        world.insert_resource(crate::game::hp_text::HpText::new());
        world.insert_resource(crate::game::pickup_text::PickupText::new());
        world.insert_resource(crate::game::scrambler_text::ScramblerIcon::new());
        world.insert_resource(Game(Sim::new(seed)));
        world.insert_resource(Views::default());
        world.insert_resource(CubePose::default());
        world.insert_resource(Aim {
            head: Vec3::new(0.0, 1.6, 0.0),
            ..Default::default()
        });
        world
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::Recoil;
    use draclyn::ecs::prelude::{QueryState, World};
    use draclyn::Particles3D;

    #[test]
    fn an_impact_flashes_the_block_it_struck_and_then_goes_out() {
        let mut world = World::new();
        world.insert_resource(Effects::default());
        let block = world
            .spawn((
                Mesh3D::cube(0.07, Color::rgb(0.98, 0.30, 0.24)),
                Transform::default(),
            ))
            .id();
        world
            .resource_mut::<Effects>()
            .flashes
            .push((block, IMPACT_FLASH_SECS));

        flashes_and_markers(&mut world, IMPACT_FLASH_SECS * 0.25);
        let lit = world.get::<Mesh3D>(block).expect("the block is there");
        assert!(
            lit.emissive.r > 0.5,
            "a struck block lights up while the flash lasts: {:?}",
            lit.emissive
        );

        flashes_and_markers(&mut world, IMPACT_FLASH_SECS);
        let out = world.get::<Mesh3D>(block).expect("the block is there");
        assert_eq!(
            (out.emissive.r, out.emissive.g, out.emissive.b),
            (0.0, 0.0, 0.0),
            "and it goes back to its normal colour"
        );
        assert!(world.resource::<Effects>().flashes.is_empty());
    }

    /// The other half of the hit feedback: the flash at the impact point. It is
    /// drawn on the cell that was struck and taken away when it has faded.
    #[test]
    fn an_impact_draws_a_flash_on_the_cell_it_struck_and_takes_it_away() {
        let mut world = test_support::world_with(7);
        let marker = world
            .spawn((
                Mesh3D::cube(IMPACT_FLASH_SIZE, IMPACT_FLASH_COLOR).blended(),
                Transform {
                    scale: Vec3::ZERO,
                    ..Default::default()
                },
            ))
            .id();
        world.insert_resource(refs_with_marker(marker));

        pulse_flash(&mut world, (4, 4, 7));

        let transform = *world.get::<Transform>(marker).expect("the marker");
        assert_eq!(
            transform.translation,
            cell_center(4, 4, 7),
            "the flash stands on the cell that was struck"
        );
        let lit = world.get::<Mesh3D>(marker).expect("the marker");
        assert!(lit.color.a > 0.0, "and it is drawn: {:?}", lit.color);
        assert_eq!(world.resource::<Effects>().markers.len(), 1);

        flashes_and_markers(&mut world, IMPACT_FLASH_SECS);
        let out = *world.get::<Transform>(marker).expect("the marker");
        assert_eq!(out.scale, Vec3::ZERO, "a finished flash is put away again");
        assert!(world.resource::<Effects>().markers.is_empty());
    }

    /// A world with the cube's parts named, so a flash can be placed in it.
    fn refs_with_marker(marker: Entity) -> RigRefs {
        use crate::game::spawn::{CubeParts, FaceParts};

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
            cage: crate::game::physics::RoomCage { faces: [marker; 6] },
            light: marker,
            impact_flashes: vec![marker],
            laser_beams: Vec::new(),
        }
    }

    /// A ball meeting a block — or the room's own wall — is seen and heard, but
    /// never felt in the gun: the barrel kicks when a ball leaves or comes home,
    /// so a long volley rattling around the cube leaves the gun steady in the
    /// player's hand.
    #[test]
    fn an_impact_does_not_move_the_gun() {
        let mut world = test_support::world_with(5);
        world.insert_resource(Recoil::default());

        on_events(
            &mut world,
            &[Event::Hit {
                cell: (4, 4, 4),
                destroyed: false,
            }],
        );

        assert_eq!(
            world.resource::<Recoil>().0,
            0.0,
            "an impact does not kick the gun"
        );
    }

    #[test]
    fn a_flash_lands_on_the_block_in_the_cell_that_was_hit() {
        let mut world = test_support::world_with(3);
        let cell = (4, 4, 4);
        let block = world
            .spawn((Mesh3D::cube(0.07, Color::WHITE), Transform::default()))
            .id();
        {
            let mut views = world.resource_mut::<Views>();
            views.resize(cell_count());
            views.cells[idx(cell.0, cell.1, cell.2)] = Some(block);
        }

        flash_cell(&mut world, cell);
        assert_eq!(
            world.resource::<Effects>().flashes,
            vec![(block, IMPACT_FLASH_SECS)],
            "the flash belongs to the block standing in that cell"
        );

        flash_cell(&mut world, (1, 1, 1));
        assert_eq!(
            world.resource::<Effects>().flashes.len(),
            1,
            "an empty cell has nothing to light up"
        );
    }

    #[test]
    fn a_destroyed_block_leaves_a_burst_in_its_cell() {
        let mut world = test_support::world_with(12);
        let room = world.spawn(Transform::default()).id();
        world.insert_resource(refs_with_marker(room));
        let cell = (4, 5, 6);

        on_events(
            &mut world,
            &[Event::Hit {
                cell,
                destroyed: true,
            }],
        );

        let mut emitters = QueryState::<(&Particles3D, &Transform)>::new(&mut world);
        let (particles, transform) = emitters
            .iter(&world)
            .next()
            .expect("the broken block leaves sparks");
        assert_eq!(transform.translation, cell_center(cell.0, cell.1, cell.2));
        assert!(particles.one_shot);
    }

    #[test]
    fn every_fired_ball_and_every_ball_home_gets_its_own_muzzle_burst() {
        let mut world = test_support::world_with(14);
        let room = world.spawn(Transform::default()).id();
        world.insert_resource(refs_with_marker(room));
        let first = Vec3::new(0.0, 0.0, -0.8);
        let second = Vec3::new(0.1, 0.0, -0.8);
        let home = Vec3::new(0.1, 0.2, -0.8);

        on_events(
            &mut world,
            &[
                Event::BallFired {
                    at: first,
                    dir: Vec3::Z,
                },
                Event::BallFired {
                    at: second,
                    dir: Vec3::Z,
                },
                Event::Collected { at: home },
            ],
        );

        let mut emitters = QueryState::<(&Particles3D, &Transform)>::new(&mut world);
        let bursts: Vec<_> = emitters
            .iter(&world)
            .map(|(particles, transform)| (particles.material.color, transform.translation))
            .collect();
        assert_eq!(bursts.len(), 3, "each ball's two ends get their own burst");
        assert_eq!(bursts[0], (FIRE_BURST_COLOR, first));
        assert_eq!(bursts[1], (FIRE_BURST_COLOR, second));
        assert_eq!(bursts[2], (HOME_BURST_COLOR, home));
    }

    #[test]
    fn a_surviving_block_does_not_leave_a_burst() {
        let mut world = test_support::world_with(13);
        let room = world.spawn(Transform::default()).id();
        world.insert_resource(refs_with_marker(room));

        on_events(
            &mut world,
            &[Event::Hit {
                cell: (4, 5, 6),
                destroyed: false,
            }],
        );

        let mut emitters = QueryState::<&Particles3D>::new(&mut world);
        assert_eq!(emitters.iter(&world).count(), 0);
    }

    fn cell_count() -> usize {
        let n = crate::sim::tuning::GRID_N;
        (n * n * n) as usize
    }
}
