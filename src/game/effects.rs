//! The frame's events, and what the room does about them.
//!
//! The player cannot watch the whole room at once, so an event that lands where
//! they are not looking has to announce itself. This module owns impact
//! feedback — the flash on a struck block, the light at the impact point, and
//! the pulse in the hand holding the gun — and hands the rest of the frame's
//! events to the effect that plays them: a laser sweep, a collected reward, a
//! ball's trail.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, Light3D, Mesh3D, Transform};

use crate::game::components::{Recoil, RigRefs, Views};
use crate::game::tuning::*;
use crate::sim::grid::{cell_center, idx};
use crate::sim::Event;

/// The impact feedback that is still playing.
#[derive(Resource, Default)]
pub struct Effects {
    /// Block entities mid-flash, and the seconds each has left.
    flashes: Vec<(Entity, f32)>,
    /// Impact lights in use, the seconds each has left, and the energy it was
    /// fired at (which the player's comfort settings decide).
    lights: Vec<(Entity, f32, f32)>,
    /// Which light of the pool the next impact takes.
    next_light: usize,
}

/// Start whatever this frame's events call for.
pub fn on_events(world: &mut World, events: &[Event]) {
    for event in events {
        match event {
            Event::Hit { cell, .. } => {
                flash_cell(world, *cell);
                pulse_light(world, *cell);
                pulse_the_gun(world);
            }
            Event::Laser { at, shot } => {
                super::laser_fx::start(world, *at, shot.axes, &shot.cells)
            }
            Event::BallPickup { at } => {
                super::flight::start(world, *at, PICKUP_COLOR, PICKUP_MESH_RADIUS)
            }
            Event::Coin { at } => {
                super::flight::start(world, *at, COIN_COLOR, COIN_MESH_RADIUS)
            }
            // The room helping a stalled shot: the spawned scrambler gets the
            // same light every other event gets, so it reads as a thing that
            // happened rather than as the ball glitching.
            Event::Scrambled {
                spawned_at: Some(cell),
                ..
            } => pulse_light(world, *cell),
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
    flashes_and_lights(world, dt);
    super::flight::update(world, dt);
}

/// Light the struck cell: the player may well be looking somewhere else, and a
/// hit has to be perceivable through more than the number on the HUD.
pub(super) fn flash_cell(world: &mut World, cell: (i32, i32, i32)) {
    let Some(entity) = block_entity(world, cell) else {
        return;
    };
    let mut effects = world.resource_mut::<Effects>();
    if !effects.flashes.iter().any(|(known, _)| *known == entity) {
        effects.flashes.push((entity, IMPACT_FLASH_SECS));
    }
}

/// A short light at the impact point, so a hit reads from across the room.
pub(super) fn pulse_light(world: &mut World, cell: (i32, i32, i32)) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let pool = refs.impact_lights.len();
    if pool == 0 {
        return;
    }
    let at = cell_center(cell.0, cell.1, cell.2);
    let scale = world.resource::<crate::game::settings::Settings>().0.room_light.scale();
    let entity = {
        let mut effects = world.resource_mut::<Effects>();
        let entity = refs.impact_lights[effects.next_light % pool];
        effects.next_light = effects.next_light.wrapping_add(1);
        effects.lights.retain(|(known, _, _)| *known != entity);
        effects.lights.push((entity, IMPACT_FLASH_SECS, IMPACT_LIGHT_ENERGY * scale));
        entity
    };
    if let Some(mut transform) = world.get_mut::<Transform>(entity) {
        transform.translation = at;
    }
}

/// A short kick in the hand holding the gun: the player's only physical
/// confirmation that the stream is still connecting. Tied to impacts, never to
/// the trigger, so it says whether the shot is doing anything.
fn pulse_the_gun(world: &mut World) {
    if let Some(mut recoil) = world.get_resource_mut::<Recoil>() {
        recoil.0 = (recoil.0 + IMPACT_PULSE).min(1.0);
    }
}

fn block_entity(world: &World, cell: (i32, i32, i32)) -> Option<Entity> {
    let views = world.resource::<Views>();
    views.cells.get(idx(cell.0, cell.1, cell.2)).copied().flatten()
}

/// Fade the impact flashes out, and put out the lights that have finished.
fn flashes_and_lights(world: &mut World, dt: f32) {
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

    let mut lights = std::mem::take(&mut world.resource_mut::<Effects>().lights);
    for (entity, left, peak) in lights.iter_mut() {
        *left -= dt;
        let strength = (*left / IMPACT_FLASH_SECS).clamp(0.0, 1.0);
        if let Some(mut light) = world.get_mut::<Light3D>(*entity) {
            light.energy = strength * *peak;
        }
    }
    lights.retain(|(entity, left, _)| {
        if *left > 0.0 {
            return true;
        }
        if let Some(mut light) = world.get_mut::<Light3D>(*entity) {
            light.energy = 0.0;
        }
        false
    });

    let mut effects = world.resource_mut::<Effects>();
    effects.flashes = flashes;
    effects.lights = lights;
}

/// A colour turned down toward black, for fading a flash out.
pub(super) fn scaled(color: Color, k: f32) -> Color {
    Color::rgb(color.r * k, color.g * k, color.b * k)
}

#[cfg(test)]
pub(crate) mod test_support {
    use draclyn::ecs::prelude::{Entity, World};
    use draclyn::{Mesh3D, Transform, Vec3};

    use crate::game::components::{Aim, Game, Recoil, Views};
    use crate::game::tuning::LASER_COLOR;
    use crate::sim::Sim;

    /// A world with only what the view's effects need, so each effect can be
    /// played back without a renderer.
    pub fn world_with(seed: u64) -> World {
        let mut world = World::new();
        world.insert_resource(super::Effects::default());
        world.insert_resource(crate::game::laser_fx::Lasers::default());
        world.insert_resource(crate::game::flight::Flights::default());
        world.insert_resource(crate::game::trail::Trails::default());
        world.insert_resource(crate::game::settings::Settings::default());
        world.insert_resource(Game(Sim::new(seed)));
        world.insert_resource(Views::default());
        world.insert_resource(Aim {
            head: Vec3::new(0.0, 1.6, 0.0),
            ..Default::default()
        });
        world.insert_resource(Recoil::default());
        world
    }

    /// A pool of beam meshes, standing in for the ones the game spawns once.
    pub fn beam_pool(world: &mut World, count: usize) -> Vec<Entity> {
        (0..count)
            .map(|_| {
                world
                    .spawn((
                        Mesh3D::cube(0.05, LASER_COLOR),
                        Transform {
                            scale: Vec3::ZERO,
                            ..Default::default()
                        },
                    ))
                    .id()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::World;

    #[test]
    fn an_impact_lights_the_block_it_struck_and_then_goes_out() {
        let mut world = World::new();
        world.insert_resource(Effects::default());
        let block = world
            .spawn((
                Mesh3D::cube(0.3, Color::rgb(1.0, 0.30, 0.24)),
                Transform::default(),
            ))
            .id();
        world
            .resource_mut::<Effects>()
            .flashes
            .push((block, IMPACT_FLASH_SECS));

        flashes_and_lights(&mut world, IMPACT_FLASH_SECS * 0.25);
        let lit = world.get::<Mesh3D>(block).expect("the block is there");
        assert!(
            lit.emissive.r > 0.5,
            "a struck block lights up while the flash lasts: {:?}",
            lit.emissive
        );

        flashes_and_lights(&mut world, IMPACT_FLASH_SECS);
        let out = world.get::<Mesh3D>(block).expect("the block is there");
        assert_eq!(
            (out.emissive.r, out.emissive.g, out.emissive.b),
            (0.0, 0.0, 0.0),
            "and it goes back to its normal colour"
        );
        assert!(world.resource::<Effects>().flashes.is_empty());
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
        let cell = (6, 5, 8);
        let block = world
            .spawn((Mesh3D::cube(0.3, Color::WHITE), Transform::default()))
            .id();
        {
            let mut views = world.resource_mut::<Views>();
            views.resize(crate::game::effects::tests::cell_count());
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
        (crate::sim::tuning::GRID_W * crate::sim::tuning::GRID_H * crate::sim::tuning::GRID_D)
            as usize
    }
}
