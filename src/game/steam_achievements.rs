//! Steam achievements for the persistent milestones already tracked by the
//! profile.
//!
//! The local profile remains authoritative for gameplay unlocks. This module
//! mirrors milestones reached during play into Steamworks and commits each
//! Steam change immediately so its overlay notification can appear. Loading a
//! profile never retroactively grants achievements.

use std::collections::HashSet;

use draclyn::ecs::prelude::{Resource, World};

use crate::sim::GameMode;

pub const ARCADE_ROUND: u32 = 50;
pub const ENDLESS_ROUND: u32 = 99;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Achievement {
    Tutorial,
    Bb,
    Arcade50,
    Endless99,
    Draclyn,
}

impl Achievement {
    pub const ALL: [Self; 5] = [
        Self::Tutorial,
        Self::Bb,
        Self::Arcade50,
        Self::Endless99,
        Self::Draclyn,
    ];

    /// The API Name configured for this achievement in Steamworks.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Tutorial => "tutorial",
            Self::Bb => "bb",
            Self::Arcade50 => "50",
            Self::Endless99 => "99",
            Self::Draclyn => "draclyn",
        }
    }
}

#[derive(Resource, Default)]
struct SteamAchievements {
    committed: HashSet<Achievement>,
}

/// Install the achievement mirror for this session.
pub(crate) fn install(world: &mut World) {
    if world.get_resource::<SteamAchievements>().is_none() {
        world.insert_resource(SteamAchievements::default());
    }
}

/// Unlock one achievement and commit the resulting stats immediately.
pub(crate) fn unlock(world: &mut World, achievement: Achievement) {
    if world
        .get_resource::<SteamAchievements>()
        .is_none_or(|state| state.committed.contains(&achievement))
    {
        return;
    }
    let Some(steam) = world.get_resource::<draclyn::SteamClient>().cloned() else {
        return;
    };
    let stats = steam.user_stats();
    if let Err(()) = stats.achievement(achievement.id()).set() {
        log::warn!(
            "could not set Steam achievement {}; check that it exists in Steamworks",
            achievement.id()
        );
        return;
    }
    if let Err(()) = stats.store_stats() {
        log::warn!(
            "could not store Steam achievement {}; it will be retried",
            achievement.id()
        );
        return;
    }
    world
        .resource_mut::<SteamAchievements>()
        .committed
        .insert(achievement);
    log::info!("Steam achievement unlocked: {}", achievement.id());
}

/// The achievement reached by completing `round` in `mode`, if any.
pub(crate) fn for_round(mode: GameMode, round: u32) -> Option<Achievement> {
    match mode {
        GameMode::Arcade if round >= ARCADE_ROUND => Some(Achievement::Arcade50),
        GameMode::Endless if round >= ENDLESS_ROUND => Some(Achievement::Endless99),
        GameMode::Arcade | GameMode::Endless => None,
    }
}

#[cfg(test)]
mod tests;
