//! Feedback shared by every source of a block hit.
//!
//! Balls, menu shots and lasers have different event sources, but their
//! moments should sound and look the same. These entry points keep that policy
//! in one place.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Color, Vec3};

use super::components::Game;
use super::muzzle_fx::{self, Moment as MuzzleMoment};

/// A ball leaving the muzzle.
pub(crate) fn fired(world: &mut World, at: Vec3) {
    super::audio::play_shot(world, at);
    super::haptics::shot(world);
}

/// A ball landing back in the gun.
///
/// `at` is in scene space, or in `parent`'s local space when a parent is given.
/// `parent` keeps the particle burst attached to a moving scene node. `None`
/// leaves it fixed at the point where the reward or menu ball landed.
pub(crate) fn home(world: &mut World, at: Vec3, parent: Option<Entity>) {
    muzzle_fx::start_burst(world, parent, MuzzleMoment::Home, at, Vec3::ZERO);
    super::audio::play_home(world, at);
    super::haptics::home(world);
}

/// A menu ball striking a cube. Impacts are heard, but the run does not buzz
/// the hand for them, so neither does the menu.
pub(crate) fn impact(world: &mut World, at: Vec3, destroyed: bool) {
    super::audio::play_impact(world, at, destroyed);
}

/// One hit point taken off a block, whatever removed it.
///
/// This is the single feedback entry for block damage. Ball events and every
/// cell reached by a laser sweep both land here, so a new channel added for
/// one source is automatically shared by all of them.
pub(crate) fn block_hit(world: &mut World, cell: (i32, i32, i32), destroyed: bool) {
    super::effects::impact_cell(world, cell);
    if destroyed {
        super::effects::break_burst(world, cell);
    }
    super::score_popup::spawn_for_block_hit(
        world,
        cell,
        hit_color(world, cell, destroyed),
        destroyed,
    );
    super::audio::play_impact(world, super::effects::world_at(world, cell), destroyed);
}

/// The colour the struck block wore when the hit landed.
///
/// Damage is applied before events reach the view. A surviving block therefore
/// shows the colour of its new hit-point total plus the one just removed; a
/// destroyed block is always the one-hit-point colour. Reading the field rather
/// than the already-updated surface mesh keeps the debris colour the same for a
/// ball hit and a later point on a laser sweep.
fn hit_color(world: &World, cell: (i32, i32, i32), destroyed: bool) -> Color {
    let hp_before = if destroyed {
        1
    } else {
        world
            .get_resource::<Game>()
            .and_then(|game| game.0.field.get(cell.0, cell.1, cell.2).block())
            .map(|block| block.hp.saturating_add(1))
            .unwrap_or(1)
    };
    super::tuning::block_color(hp_before)
}

#[cfg(test)]
mod tests;
