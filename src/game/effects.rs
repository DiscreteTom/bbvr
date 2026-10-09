//! The frame's events, and what the cube does about them.
//!
//! The player cannot watch every corner of the cube at once, so an event that
//! lands where they are not looking has to announce itself. This module owns
//! impact feedback — the flash on a struck block, the flash at the impact point
//! and the pulse in the hand holding the gun — and hands the rest of the frame's
//! events to the effect that plays them: a laser sweep, a collected pickup, a
//! scrambled ball.
//!
//! Both flashes are geometry, not lights. A light would join every draw's light
//! table, so every lit fragment of the cube would run one more BRDF for every
//! impact still in flight; a field that is being shot at has several. The block
//! wears the flash in its own emissive term and the impact point gets an unlit
//! marker, which is the same signal for a fraction of the shading.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, Mesh3D, Transform, Vec3};

use crate::game::components::{Recoil, RigRefs, Views};
use crate::game::tuning::*;
use crate::sim::grid::{cell_center, idx};
use crate::sim::Event;

/// The impact feedback that is still playing.
#[derive(Resource, Default)]
pub struct Effects {
    /// Block entities mid-flash, and the seconds each has left.
    flashes: Vec<(Entity, f32)>,
    /// Impact markers in use, the seconds each has left, and the strength it
    /// was fired at (which the player's comfort settings decide).
    markers: Vec<(Entity, f32, f32)>,
    /// Which marker of the pool the next impact takes.
    next_marker: usize,
}

/// Start whatever this frame's events call for.
pub fn on_events(world: &mut World, events: &[Event]) {
    for event in events {
        match event {
            Event::Hit { cell, .. } => {
                flash_cell(world, *cell);
                pulse_flash(world, *cell);
                pulse_the_gun(world);
            }
            Event::Laser { at, shot } => super::laser_fx::start(world, *at, shot.axes, &shot.cells),
            Event::BallPickup { at } => {
                super::flight::start(world, *at, PICKUP_COLOR, PICKUP_MESH_RADIUS)
            }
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

/// Move every effect on, and let the finished ones go.
pub fn update(world: &mut World, dt: f32) {
    // The sweep runs first: it is what starts the flashes along the beam, and
    // applying them in the same frame keeps the beam and the blocks it passes
    // in step.
    super::laser_fx::update(world, dt);
    flashes_and_markers(world, dt);
    super::flight::update(world, dt);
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
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let pool = refs.impact_flashes.len();
    if pool == 0 {
        return;
    }
    let at = world_at(world, cell);
    let peak = world
        .resource::<crate::game::settings::Settings>()
        .0
        .room_light
        .scale();
    let entity = {
        let mut effects = world.resource_mut::<Effects>();
        let entity = refs.impact_flashes[effects.next_marker % pool];
        effects.next_marker = effects.next_marker.wrapping_add(1);
        effects.markers.retain(|(known, _, _)| *known != entity);
        effects.markers.push((entity, IMPACT_FLASH_SECS, peak));
        entity
    };
    if let Some(mut transform) = world.get_mut::<Transform>(entity) {
        transform.translation = at;
        transform.scale = Vec3::ONE;
    }
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.color = flash_colour(1.0, peak);
    }
}

/// The flash's colour at `strength`: the marker's own tint, faded through its
/// alpha so the blend brings it in and out rather than the tint going black.
fn flash_colour(strength: f32, peak: f32) -> Color {
    Color::rgba(
        IMPACT_FLASH_COLOR.r,
        IMPACT_FLASH_COLOR.g,
        IMPACT_FLASH_COLOR.b,
        strength * peak,
    )
}

/// A short kick in the hand holding the gun: the player's only physical
/// confirmation that the shot is still connecting. Tied to impacts, never to
/// the trigger, so it says whether the shot is doing anything.
fn pulse_the_gun(world: &mut World) {
    if let Some(mut recoil) = world.get_resource_mut::<Recoil>() {
        recoil.0 = (recoil.0 + IMPACT_PULSE).min(1.0);
    }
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
    for (entity, left, peak) in markers.iter_mut() {
        *left -= dt;
        let strength = (*left / IMPACT_FLASH_SECS).clamp(0.0, 1.0);
        // The marker grows as it fades, so the flash reads as a puff leaving
        // the cell rather than as a box switching off.
        let grow = 1.0 + (1.0 - strength) * IMPACT_FLASH_GROWTH;
        if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
            transform.scale = Vec3::splat(grow);
        }
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
            mesh.color = flash_colour(strength, *peak);
        }
    }
    markers.retain(|(entity, left, _)| {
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

    use crate::game::components::{Aim, CubePose, Game, Recoil, Views};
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
        world.insert_resource(Recoil::default());
        world
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::World;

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
                    wall: marker,
                }),
            },
            cage: crate::game::physics::RoomCage { faces: [marker; 6] },
            light: marker,
            impact_flashes: vec![marker],
            laser_beams: Vec::new(),
        }
    }

    #[test]
    fn an_impact_pulses_the_gun_in_the_player_s_hand() {
        let mut world = World::new();
        world.insert_resource(Recoil::default());
        world.insert_resource(Effects::default());

        pulse_the_gun(&mut world);
        pulse_the_gun(&mut world);

        let recoil = world.resource::<Recoil>().0;
        assert!(recoil > 0.0, "the gun kicks on an impact");
        assert!(recoil <= 1.0, "and never past its full kick: {recoil}");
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

    fn cell_count() -> usize {
        let n = crate::sim::tuning::GRID_N;
        (n * n * n) as usize
    }
}
