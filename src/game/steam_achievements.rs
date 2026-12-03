//! Steam achievements for the persistent milestones already tracked by the
//! profile.
//!
//! The local profile remains authoritative for gameplay unlocks. This module
//! mirrors those milestones into Steamworks, grants achievements that an older
//! profile has already earned at launch, and commits each Steam change
//! immediately so its overlay notification can appear.

use std::collections::HashSet;

use draclyn::ecs::prelude::{Resource, World};

use crate::sim::{BallType, GameMode, Profile};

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

/// Install the achievement mirror for a loaded profile.
pub(crate) fn install(world: &mut World, profile: &Profile) {
    if world.get_resource::<SteamAchievements>().is_none() {
        world.insert_resource(SteamAchievements::default());
    }
    sync_profile(world, profile);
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

/// Grant every achievement whose condition is already recorded in a profile.
pub(crate) fn sync_profile(world: &mut World, profile: &Profile) {
    for achievement in earned_by(profile) {
        unlock(world, achievement);
    }
}

/// The achievement reached by completing `round` in `mode`, if any.
pub(crate) fn for_round(mode: GameMode, round: u32) -> Option<Achievement> {
    match mode {
        GameMode::Arcade if round >= ARCADE_ROUND => Some(Achievement::Arcade50),
        GameMode::Endless if round >= ENDLESS_ROUND => Some(Achievement::Endless99),
        GameMode::Arcade | GameMode::Endless => None,
    }
}

fn earned_by(profile: &Profile) -> Vec<Achievement> {
    Achievement::ALL
        .into_iter()
        .filter(|achievement| match achievement {
            Achievement::Tutorial => profile.tutorial_completed,
            Achievement::Bb => profile.title_cleared,
            Achievement::Arcade50 => profile.best_arcade_round >= ARCADE_ROUND,
            Achievement::Endless99 => profile.best_endless_round >= ENDLESS_ROUND,
            Achievement::Draclyn => profile.ball_unlocked(BallType::Draclyn),
        })
        .collect()
}

#[cfg(test)]
mod tests;
