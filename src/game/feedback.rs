//! Feedback shared by the title's ball and a run's balls.
//!
//! The two screens have different event sources, but a ball leaving the muzzle,
//! landing back in it, or striking a block should sound and feel the same in
//! both. These entry points keep that policy in one place.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::Vec3;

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

/// A ball striking a block. Impacts are heard, but the run does not buzz the
/// hand for them, so neither does the menu.
pub(crate) fn impact(world: &mut World, at: Vec3, destroyed: bool) {
    super::audio::play_impact(world, at, destroyed);
}

#[cfg(test)]
mod tests;
