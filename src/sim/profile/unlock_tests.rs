//! The profile's catalogue unlock milestones.

use super::*;

#[test]
fn each_known_ball_waits_for_its_own_milestone() {
    let mut profile = Profile::new();
    assert!(profile.ball_unlocked(BallType::Standard));
    assert!(!profile.ball_unlocked(BallType::Pebble));
    assert!(!profile.ball_unlocked(BallType::Drift));
    assert!(!profile.ball_unlocked(BallType::Dart));
    assert!(!profile.laser_unlocked());
    assert!(!profile.scrambler_unlocked());

    assert_eq!(
        profile.complete_tutorial(),
        vec![BallType::Pebble],
        "finishing the tutorial unlocks the pebble"
    );
    assert!(profile.ball_unlocked(BallType::Pebble));
    assert!(
        profile.complete_tutorial().is_empty(),
        "the same milestone does not unlock it twice"
    );

    profile.bank(100, 1);
    assert_eq!(profile.arcade_finishes, 1);
    assert!(profile.ball_unlocked(BallType::Drift));
    assert!(profile.laser_unlocked());
    assert!(profile.laser_enabled);
    assert!(!profile.scrambler_unlocked());
    assert!(!profile.ball_unlocked(BallType::Dart));

    profile.bank(200, 1);
    assert!(profile.scrambler_unlocked());
    assert!(profile.scrambler_enabled);

    assert!(profile.reach_arcade_round(DART_ROUNDS - 1).is_empty());
    assert!(!profile.ball_unlocked(BallType::Dart));
    assert_eq!(
        profile.reach_arcade_round(DART_ROUNDS),
        vec![BallType::Dart],
        "reaching round thirty unlocks the dart"
    );
    assert!(profile.ball_unlocked(BallType::Dart));
    assert!(!profile.ball_unlocked(BallType::Bb));
    assert!(!profile.ball_unlocked(BallType::Draclyn));
}

#[test]
fn the_title_unlocks_the_bb_ball_and_draclyn_gun() {
    let mut profile = Profile::new();
    assert!(!profile.ball_unlocked(BallType::Bb));
    assert!(!profile.ball_unlocked(BallType::Draclyn));
    assert!(!profile.gun_unlocked(GunType::Draclyn));

    assert_eq!(
        profile.unlock_title_content(),
        vec![BallType::Bb],
        "the title's last block unlocks the BB ball"
    );

    assert!(profile.ball_unlocked(BallType::Bb));
    assert!(!profile.ball_unlocked(BallType::Draclyn));
    assert!(profile.gun_unlocked(GunType::Draclyn));
    assert!(
        profile.unlock_title_content().is_empty(),
        "unlocking is one-time"
    );
}

#[test]
fn three_strikes_on_the_engine_name_unlock_the_draclyn_ball() {
    let mut profile = Profile::new();

    assert!(profile.click_credits_engine().is_empty());
    assert!(profile.click_credits_engine().is_empty());
    assert!(!profile.ball_unlocked(BallType::Draclyn));

    assert_eq!(
        profile.click_credits_engine(),
        vec![BallType::Draclyn],
        "the third strike opens the hidden engine ball"
    );
    assert!(profile.ball_unlocked(BallType::Draclyn));
    assert!(
        profile.click_credits_engine().is_empty(),
        "the hidden condition is permanent"
    );
}
