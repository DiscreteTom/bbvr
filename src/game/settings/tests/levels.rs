use super::*;

#[test]
fn level_controls_disappear_at_their_limit() {
    let mut app = settings_app();
    open(&mut app.world);
    let control = level_controls(&app, Level::Music);
    assert!(is_visible(&app.world, control.minus));
    assert!(is_entity_visible(&app.world, control.minus_label));
    assert!(!is_visible(&app.world, control.plus), "100% has no way up");
    assert!(!is_entity_visible(&app.world, control.plus_label));

    for _ in 0..10 {
        click(&mut app.world, control.minus.cube);
    }

    assert_eq!(app.world.resource::<Settings>().0.music, 0.0);
    assert!(!is_visible(&app.world, control.minus), "0% has no way down");
    assert!(!is_entity_visible(&app.world, control.minus_label));
    assert!(is_visible(&app.world, control.plus));
    assert!(is_entity_visible(&app.world, control.plus_label));

    click(&mut app.world, control.plus.cube);
    assert!(
        is_visible(&app.world, control.minus) && is_entity_visible(&app.world, control.minus_label),
        "leaving 0% brings minus back"
    );
}

/// A level is changed by shooting its minus and plus cubes, and the panel reads
/// the number back beside them.
#[test]
fn level_blocks_set_the_option_and_read_it_back() {
    let mut app = settings_app();
    open(&mut app.world);
    let control = level_controls(&app, Level::Music);
    assert_eq!(
        app.world
            .get::<ProgressBar>(control.progress)
            .expect("the level progress bar")
            .value,
        1.0
    );

    for _ in 0..6 {
        click(&mut app.world, control.minus.cube);
    }

    assert_eq!(app.world.resource::<Settings>().0.music, 0.4);
    assert_eq!(
        app.world
            .get::<ProgressBar>(control.progress)
            .expect("the level progress bar")
            .value,
        0.4,
        "the progress bar reads the level back"
    );
    assert_eq!(
        app.world.resource::<Settings>().0.haptics,
        1.0,
        "and the other levels are left alone"
    );
}

/// A level is saved with the profile too, so a player only sets it once.
#[test]
fn a_level_set_by_blocks_is_saved_with_the_profile() {
    let mut app = settings_app();
    let dir = std::env::temp_dir().join("bbvr-levels-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
    });
    open(&mut app.world);
    let vibration = level_controls(&app, Level::Haptics);

    for _ in 0..5 {
        click(&mut app.world, vibration.minus.cube);
    }

    assert_eq!(app.world.resource::<Meta>().profile.options.haptics, 0.5);
    assert!(!app.world.resource::<Meta>().dirty, "and flushed to disk");
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("haptics=0.5"), "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}
