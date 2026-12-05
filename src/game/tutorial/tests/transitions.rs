use super::*;

#[test]
fn the_top_panel_keeps_the_finished_lesson_until_the_next_hud_appears() {
    let mut app = app();
    flow::start_tutorial(&mut app.world);
    open_instruction(&mut app.world);
    finish_instruction(&mut app);
    app.world.insert_resource(Fade::settled(&app.world));

    let panel = *app
        .world
        .resource::<crate::game::container_score::ContainerScore>();
    crate::game::container_score::update(&mut app.world, 0.0);
    let old = app
        .world
        .get::<UiText>(panel.readout)
        .expect("the tutorial prompt")
        .content
        .clone();
    app.world.resource_mut::<Game>().0.field.clear();
    on_events(
        &mut app.world,
        &[Event::RoundEnded {
            round: 1,
            dealt_damage: true,
        }],
    );

    assert_eq!(
        app.world.resource::<Tutorial>().stage(),
        TutorialStage::Pickup
    );
    assert_eq!(
        instruction_text(&mut app.world),
        i18n::tr(&app.world, Key::TutorialPickup),
        "the arriving HUD already carries the next lesson"
    );

    update(&mut app.world, 0.0);
    crate::game::fade::update(&mut app.world, crate::game::tuning::FADE_SECS);
    crate::game::container_score::update(&mut app.world, 0.0);
    assert_eq!(crate::game::fade::run_alpha(&app.world), 0.0);
    assert_eq!(
        app.world
            .get::<UiText>(panel.readout)
            .expect("the tutorial prompt")
            .content,
        old,
        "the container keeps the finished lesson's text throughout its fade"
    );

    let mut frames = 0;
    while crate::game::fade::panel_alpha(&app.world) <= 0.0 && frames < 10 {
        update(&mut app.world, 1.0 / 60.0);
        crate::game::fade::update(&mut app.world, 1.0 / 60.0);
        frames += 1;
    }
    assert!(frames < 10, "the next tutorial HUD starts fading in");
    crate::game::container_score::update(&mut app.world, 0.0);
    assert_eq!(
        app.world
            .get::<UiText>(panel.readout)
            .expect("the tutorial prompt")
            .content,
        i18n::tr(&app.world, Key::TutorialPickup),
        "the container text changes only as the next HUD appears"
    );
}

#[test]
fn the_top_panel_keeps_the_failed_lesson_until_the_retry_hud_appears() {
    let mut app = app();
    install_stage(&mut app.world, TutorialStage::Bounce);
    {
        let mut tutorial = app.world.resource_mut::<Tutorial>();
        tutorial.active = true;
        tutorial.stage = TutorialStage::Bounce;
        tutorial.installed = Some(TutorialStage::Bounce);
        tutorial.phase = Phase::Playing;
        tutorial.hint = instruction_key(TutorialStage::Bounce);
    }
    flow::set(&mut app.world, Run::Playing);
    app.world.insert_resource(Fade::settled(&app.world));
    let panel = *app
        .world
        .resource::<crate::game::container_score::ContainerScore>();
    crate::game::container_score::update(&mut app.world, 0.0);
    let old = app
        .world
        .get::<UiText>(panel.readout)
        .expect("the tutorial prompt")
        .content
        .clone();
    app.world
        .resource_mut::<Game>()
        .0
        .field
        .set(3, 4, 5, Entry::Empty);

    on_events(
        &mut app.world,
        &[Event::RoundEnded {
            round: 1,
            dealt_damage: true,
        }],
    );
    assert_eq!(app.world.resource::<Tutorial>().phase, Phase::Failure);

    update(&mut app.world, 0.0);
    crate::game::fade::update(&mut app.world, crate::game::tuning::FADE_SECS);
    crate::game::container_score::update(&mut app.world, 0.0);
    assert_eq!(
        app.world
            .get::<UiText>(panel.readout)
            .expect("the tutorial prompt")
            .content,
        old,
        "the failed lesson stays on the container throughout its fade"
    );

    let mut frames = 0;
    while crate::game::fade::panel_alpha(&app.world) <= 0.0 && frames < 10 {
        update(&mut app.world, 1.0 / 60.0);
        crate::game::fade::update(&mut app.world, 1.0 / 60.0);
        frames += 1;
    }
    assert!(frames < 10, "the retry HUD starts fading in");
    crate::game::container_score::update(&mut app.world, 0.0);
    assert_eq!(
        app.world
            .get::<UiText>(panel.readout)
            .expect("the tutorial prompt")
            .content,
        i18n::tr(&app.world, Key::TutorialRetry),
        "the container adopts the retry text with the retry HUD"
    );
}
