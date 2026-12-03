use super::*;

#[test]
fn steamworks_ids_match_the_published_names() {
    assert_eq!(
        Achievement::ALL.map(Achievement::id),
        ["tutorial", "bb", "50", "99", "draclyn"]
    );
}

#[test]
fn a_profile_grants_each_already_earned_achievement() {
    let mut profile = Profile::default();
    profile.complete_tutorial();
    profile.unlock_title_content();
    profile.reach_arcade_round(ARCADE_ROUND);
    profile.reach_endless_round(ENDLESS_ROUND);
    profile.unlock_draclyn_credits();

    assert_eq!(earned_by(&profile), Achievement::ALL);
}

#[test]
fn progress_below_a_milestone_does_not_grant_its_achievement() {
    let mut profile = Profile::default();
    profile.reach_arcade_round(ARCADE_ROUND - 1);
    profile.reach_endless_round(ENDLESS_ROUND - 1);

    assert!(earned_by(&profile).is_empty());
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
