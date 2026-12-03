use super::*;
use crate::game::meta::Meta;

#[test]
fn steamworks_ids_match_the_published_names() {
    assert_eq!(
        Achievement::ALL.map(Achievement::id),
        ["tutorial", "bb", "50", "99", "draclyn"]
    );
}

#[test]
fn installing_the_mirror_does_not_grant_loaded_progress() {
    let mut world = World::new();
    let mut meta = Meta::default();
    meta.profile.complete_tutorial();
    meta.profile.unlock_title_content();
    meta.profile.reach_arcade_round(ARCADE_ROUND);
    meta.profile.reach_endless_round(ENDLESS_ROUND);
    meta.profile.unlock_draclyn_credits();
    world.insert_resource(meta);

    install(&mut world);

    assert!(
        world.resource::<SteamAchievements>().committed.is_empty(),
        "loading milestones must not unlock achievements for this session"
    );
}

#[test]
fn each_mode_only_grants_its_own_round_achievement() {
    assert_eq!(
        for_round(GameMode::Arcade, ARCADE_ROUND),
        Some(Achievement::Arcade50)
    );
    assert_eq!(
        for_round(GameMode::Endless, ENDLESS_ROUND),
        Some(Achievement::Endless99)
    );
    assert_eq!(for_round(GameMode::Arcade, ARCADE_ROUND - 1), None);
    assert_eq!(for_round(GameMode::Endless, ENDLESS_ROUND - 1), None);
    assert_eq!(for_round(GameMode::Endless, ARCADE_ROUND), None);
}
