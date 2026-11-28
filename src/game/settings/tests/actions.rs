//! Clear-save and reset-settings behaviour.

use super::*;

#[test]
fn the_actions_share_one_clear_row_with_the_way_out() {
    let mut app = settings_app();
    open(&mut app.world);
    let clear = clear_save_button(&app).cube;
    let reset = reset_settings_button(&app).cube;
    let back = app
        .world
        .resource::<SettingsPanel>()
        .close
        .expect("a way out");
    let x = [clear, reset, back].map(|button| pixel_x(&app.world, button));
    let y = [clear, reset, back].map(|button| pixel_y(&app.world, button));

    assert!(x.windows(2).all(|pair| pair[1] - pair[0] >= 360.0));
    assert!(
        y.iter().all(|at| (*at - ACTIONS_Y).abs() < 0.01),
        "action row y: {y:?}"
    );
}

#[test]
fn clearing_the_save_requires_a_confirmation_and_keeps_settings() {
    let mut app = settings_app();
    let options = Options {
        haptics: 0.4,
        music: 0.3,
        language: Language::Zh,
        ..Default::default()
    };
    app.world.resource_mut::<Settings>().0 = options;
    app.world
        .insert_resource(crate::game::components::Game(crate::sim::Sim::new(1)));
    app.world
        .resource_mut::<crate::game::components::Game>()
        .0
        .devices = crate::sim::EnabledDevices::NONE;
    {
        let mut meta = app.world.resource_mut::<Meta>();
        meta.profile.best_score = 900;
        meta.profile.arcade_finishes = 2;
        meta.profile.tutorial_completed = true;
        meta.profile.options = options;
    }
    open(&mut app.world);
    let clear = clear_save_button(&app);

    click(&mut app.world, clear.cube);

    assert_eq!(
        app.world.resource::<Meta>().profile.best_score,
        900,
        "the first press only asks for confirmation"
    );
    assert_eq!(label_of(&app.world, clear.label), "CONFIRM CLEAR");
    assert_eq!(
        app.world.resource::<SettingsPanel>().actions.confirmation,
        Some(super::super::actions::Confirmation::ClearSave)
    );

    click(&mut app.world, clear.cube);

    let meta = app.world.resource::<Meta>();
    assert_eq!(meta.profile.best_score, 0);
    assert_eq!(meta.profile.arcade_finishes, 0);
    assert!(!meta.profile.tutorial_completed);
    assert_eq!(meta.profile.selected_ball, crate::sim::BallType::Standard);
    assert_eq!(meta.profile.options, options);
    assert_eq!(
        app.world
            .resource::<crate::game::components::Game>()
            .0
            .devices,
        crate::sim::EnabledDevices::ALL,
        "clearing progress cannot remove default device content"
    );
    assert_eq!(label_of(&app.world, clear.label), "CLEAR SAVE");
    assert_eq!(
        app.world
            .resource::<crate::game::notice::NoticeHud>()
            .queued(),
        1,
        "clearing the save queues a confirmation HUD"
    );
}

#[test]
fn resetting_settings_requires_a_confirmation_and_keeps_progress_and_language() {
    let mut app = settings_app();
    let options = Options {
        haptics: 0.2,
        render_scale: RenderScale::Pct150,
        foveation: Foveation::Disabled,
        music: 0.3,
        effects: 0.4,
        language: Language::Zh,
    };
    app.world.resource_mut::<Settings>().0 = options;
    {
        let mut meta = app.world.resource_mut::<Meta>();
        meta.profile.best_score = 900;
        meta.profile.arcade_finishes = 2;
        meta.profile.options = options;
    }
    open(&mut app.world);
    let reset = reset_settings_button(&app);

    click(&mut app.world, reset.cube);
    assert_eq!(
        app.world.resource::<Settings>().0,
        options,
        "the first press only asks for confirmation"
    );
    assert_eq!(label_of(&app.world, reset.label), "CONFIRM RESET");

    click(&mut app.world, reset.cube);

    let expected = Options {
        language: Language::Zh,
        ..Options::default()
    };
    assert_eq!(app.world.resource::<Settings>().0, expected);
    assert_eq!(app.world.resource::<Meta>().profile.options, expected);
    assert_eq!(app.world.resource::<Meta>().profile.best_score, 900);
    assert_eq!(app.world.resource::<Meta>().profile.arcade_finishes, 2);
    assert_eq!(
        app.world
            .get::<ProgressBar>(level_controls(&app, Level::Haptics).progress)
            .expect("the vibration bar")
            .value,
        1.0,
        "the panel redraws the reset levels"
    );
    assert_eq!(
        app.world
            .resource::<crate::game::notice::NoticeHud>()
            .queued(),
        1,
        "resetting settings queues a confirmation HUD"
    );
}

#[test]
fn another_control_cancels_a_pending_confirmation() {
    let mut app = settings_app();
    open(&mut app.world);
    let clear = clear_save_button(&app);
    let music = level_controls(&app, Level::Music);

    click(&mut app.world, clear.cube);
    assert_eq!(
        app.world.resource::<SettingsPanel>().actions.confirmation,
        Some(super::super::actions::Confirmation::ClearSave)
    );

    click(&mut app.world, music.minus.cube);

    assert_eq!(
        app.world.resource::<SettingsPanel>().actions.confirmation,
        None
    );
    assert_eq!(label_of(&app.world, clear.label), "CLEAR SAVE");
}
