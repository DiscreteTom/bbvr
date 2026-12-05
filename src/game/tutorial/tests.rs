use super::*;
use crate::game::fade::Fade;
use crate::game::i18n;
use crate::sim::{Block, Entry};
use draclyn::ecs::prelude::QueryState;
use draclyn::{AudioStreamPlayer, UiNode, UiText, Vec3, Visibility};

mod transitions;

fn app() -> draclyn::App {
    let mut app = draclyn::App::new_frame_loop();
    crate::game::build_game(&mut app);
    app.world.insert_resource(Fade::settled(&app.world));
    app
}

fn instruction_text(world: &mut World) -> String {
    let tutorial = world.resource::<Tutorial>();
    let expected = match tutorial.phase {
        Phase::Failure => i18n::tr(world, Key::TutorialRetry),
        Phase::Complete => i18n::tr(world, Key::TutorialComplete),
        Phase::Instruction => i18n::tr(world, instruction_key(tutorial.stage)),
        Phase::Playing | Phase::WaitingForPickup | Phase::Leaving => {
            panic!("no instruction HUD for {:?}", tutorial.phase);
        }
    };
    let mut texts = QueryState::<&UiText>::new(world);
    assert!(
        texts.iter(world).any(|text| text.content == expected),
        "the tutorial HUD says {expected:?}"
    );
    expected
}

fn tutorial_voices(world: &mut World) -> usize {
    let mut players = QueryState::<&AudioStreamPlayer>::new(world);
    players.iter(world).count()
}

fn finish_instruction(app: &mut draclyn::App) {
    update(&mut app.world, ARCADE_INTRO_HOLD_SECS);
    assert_eq!(flow::get(&app.world), Run::Playing);
    assert!(!is_open(&app.world));
}

#[test]
fn the_container_hud_shows_only_the_current_tutorial_step() {
    let mut app = app();
    {
        let mut tutorial = app.world.resource_mut::<Tutorial>();
        tutorial.active = true;
        tutorial.stage = TutorialStage::Laser;
        tutorial.phase = Phase::Playing;
        tutorial.hint = instruction_key(TutorialStage::Laser);
    }

    crate::game::container_score::update(&mut app.world, 0.0);
    let panel = *app
        .world
        .resource::<crate::game::container_score::ContainerScore>();
    let expected = i18n::tr(&app.world, Key::TutorialLaser);
    assert_eq!(
        app.world
            .get::<UiText>(panel.readout)
            .expect("the tutorial prompt")
            .content,
        expected
    );
    for (entity, what) in [
        (panel.score_text, "score"),
        (panel.score_gain_text, "score gain"),
        (panel.smashed_text, "smashed count"),
        (panel.smashed_gain_text, "smashed gain"),
        (panel.progress, "fill bar"),
        (panel.progress_label, "fill label"),
        (panel.progress_text, "fill percentage"),
    ] {
        assert!(
            matches!(
                app.world.get::<Visibility>(entity),
                Some(Visibility::Hidden)
            ),
            "the tutorial hides the {what}"
        );
    }
    assert_eq!(
        app.world.get::<UiNode>(panel.readout),
        Some(&UiNode::full_rect()),
        "the lesson text uses the whole top panel"
    );

    stop(&mut app.world);
    crate::game::container_score::update(&mut app.world, 0.0);
    let expected = crate::game::container_score::readout(
        &app.world.resource::<Game>().0,
        i18n::language_of(&app.world),
    );
    assert_eq!(
        app.world
            .get::<UiText>(panel.readout)
            .expect("the restored run readout")
            .content,
        expected
    );
    for entity in [
        panel.score_text,
        panel.score_gain_text,
        panel.smashed_text,
        panel.smashed_gain_text,
        panel.progress,
        panel.progress_label,
        panel.progress_text,
    ] {
        assert!(
            !matches!(
                app.world.get::<Visibility>(entity),
                Some(Visibility::Hidden)
            ),
            "leaving the tutorial restores the normal run panel"
        );
    }
    assert_eq!(
        app.world.get::<UiNode>(panel.readout),
        Some(&UiNode::bar(
            draclyn::Vec2::new(
                crate::game::tuning::CONTAINER_HUD_CANVAS.x,
                crate::game::tuning::CONTAINER_HUD_READOUT_HEIGHT,
            ),
            crate::game::tuning::CONTAINER_HUD_READOUT_Y,
        )),
        "the run readout returns to its normal row"
    );
}

#[test]
fn the_first_lesson_is_ten_balls_against_one_ten_hit_point_block() {
    let mut app = app();
    flow::start_tutorial(&mut app.world);
    open_instruction(&mut app.world);

    assert_eq!(flow::get(&app.world), Run::Briefing);
    assert_eq!(
        app.world.resource::<Tutorial>().stage(),
        TutorialStage::BreakBlock
    );
    assert_eq!(app.world.resource::<Game>().0.magazine, 10);
    assert_eq!(
        app.world
            .resource::<Game>()
            .0
            .field
            .get(5, 5, 5)
            .block()
            .map(|block| block.hp),
        Some(10)
    );
    assert_eq!(
        instruction_text(&mut app.world),
        i18n::tr(&app.world, Key::TutorialFire)
    );
    assert!(
        !app.world
            .resource::<crate::game::container_score::ContainerScore>()
            .prompt_visible,
        "the first lesson opens without the operation panel"
    );

    finish_instruction(&mut app);
}

#[test]
fn breaking_the_first_block_presents_the_pickup_lesson() {
    let mut app = app();
    flow::start_tutorial(&mut app.world);
    open_instruction(&mut app.world);
    finish_instruction(&mut app);
    app.world.resource_mut::<Game>().0.field.clear();

    on_events(
        &mut app.world,
        &[Event::RoundEnded {
            round: 1,
            dealt_damage: true,
        }],
    );
    update(&mut app.world, 0.0);

    assert_eq!(
        app.world.resource::<Tutorial>().stage(),
        TutorialStage::Pickup
    );
    assert_eq!(app.world.resource::<Game>().0.magazine, 1);
    assert!(is_open(&app.world));
    assert_eq!(flow::get(&app.world), Run::Briefing);
    assert_eq!(
        tutorial_voices(&mut app.world),
        1,
        "passing the first lesson gets one confirmation sound"
    );
}

#[test]
fn the_pickup_waits_for_its_reward_to_land_before_showing_the_two_hit_point_block() {
    let mut app = app();
    install_stage(&mut app.world, TutorialStage::Pickup);
    {
        let mut tutorial = app.world.resource_mut::<Tutorial>();
        tutorial.active = true;
        tutorial.stage = TutorialStage::Pickup;
        tutorial.phase = Phase::Playing;
    }
    app.world.resource_mut::<Game>().0.field.clear();

    on_events(
        &mut app.world,
        &[Event::RoundEnded {
            round: 1,
            dealt_damage: true,
        }],
    );
    assert_eq!(
        app.world.resource::<Tutorial>().phase,
        Phase::WaitingForPickup
    );
    assert_eq!(
        tutorial_voices(&mut app.world),
        0,
        "the pickup step is not confirmed until its reward lands"
    );

    super::super::flight::start(&mut app.world, (5, 5, 5));
    update(&mut app.world, 0.0);
    assert_eq!(app.world.resource::<Game>().0.field.count_blocks(), 0);

    let mut frames = 0;
    while super::super::flight::in_flight(&app.world) > 0 && frames < 600 {
        super::super::effects::update(&mut app.world, 1.0 / 60.0);
        update(&mut app.world, 1.0 / 60.0);
        frames += 1;
    }
    assert!(frames < 600, "the reward comes home");
    let sim = &app.world.resource::<Game>().0;
    assert_eq!(sim.magazine, 2);
    assert_eq!(sim.field.count_blocks(), 1);
    assert_eq!(
        sim.field.get(5, 5, 5).block().map(|block| block.hp),
        Some(2)
    );
    assert_eq!(
        tutorial_voices(&mut app.world),
        1,
        "the landed pickup confirms the step once"
    );
}

#[test]
fn firing_is_held_while_the_pickup_reward_is_still_in_the_air() {
    let mut app = app();
    {
        let mut tutorial = app.world.resource_mut::<Tutorial>();
        tutorial.active = true;
        tutorial.phase = Phase::WaitingForPickup;
    }
    assert!(blocks_fire(&app.world));

    app.world.resource_mut::<Tutorial>().phase = Phase::Playing;
    assert!(!blocks_fire(&app.world));
}

#[test]
fn failing_a_multi_target_lesson_shows_rejection_before_restoring_the_field() {
    let mut app = app();
    install_stage(&mut app.world, TutorialStage::Bounce);
    {
        let mut tutorial = app.world.resource_mut::<Tutorial>();
        tutorial.active = true;
        tutorial.stage = TutorialStage::Bounce;
        tutorial.phase = Phase::Playing;
    }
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
    assert!(is_open(&app.world));
    assert_eq!(flow::get(&app.world), Run::Briefing);
    assert_eq!(tutorial_voices(&mut app.world), 1);
    assert_eq!(
        instruction_text(&mut app.world),
        i18n::tr(&app.world, Key::TutorialRetry)
    );
    assert_eq!(
        app.world.resource::<Game>().0.field.count_blocks(),
        1,
        "the failed field stays in place while the player hears and reads the reset"
    );

    update(&mut app.world, ARCADE_INTRO_HOLD_SECS);

    assert_eq!(flow::get(&app.world), Run::Playing);
    assert!(!is_open(&app.world));
    let sim = &app.world.resource::<Game>().0;
    assert_eq!(sim.magazine, 10);
    assert_eq!(sim.field.count_blocks(), 2);
    assert!(sim
        .field
        .entries()
        .iter()
        .filter_map(Entry::block)
        .all(|block| block.hp == 10));
}

#[test]
fn passing_the_last_lesson_shows_the_completion_hud_and_returns_to_title() {
    let mut app = app();
    install_stage(&mut app.world, TutorialStage::Scrambler);
    {
        let mut tutorial = app.world.resource_mut::<Tutorial>();
        tutorial.active = true;
        tutorial.stage = TutorialStage::Scrambler;
        tutorial.phase = Phase::Playing;
    }

    on_events(
        &mut app.world,
        &[Event::Scrambled {
            pos: Vec3::ZERO,
            spawned_at: None,
        }],
    );
    on_events(
        &mut app.world,
        &[Event::RoundEnded {
            round: 1,
            dealt_damage: true,
        }],
    );
    assert_eq!(app.world.resource::<Tutorial>().phase, Phase::Complete);
    instruction_text(&mut app.world);
    assert_eq!(
        tutorial_voices(&mut app.world),
        1,
        "finishing the tutorial gets one confirmation sound"
    );
    assert!(
        app.world
            .resource::<crate::game::meta::Meta>()
            .profile
            .tutorial_completed,
        "the completion is written to the profile"
    );

    update(&mut app.world, ARCADE_INTRO_HOLD_SECS);
    assert_eq!(
        flow::get(&app.world),
        Run::ReturningToTitle,
        "the final HUD hands the finished tutorial back to the title"
    );
}

#[test]
fn the_last_lesson_fails_when_the_scrambler_was_not_reached() {
    let mut app = app();
    install_stage(&mut app.world, TutorialStage::Scrambler);
    {
        let mut tutorial = app.world.resource_mut::<Tutorial>();
        tutorial.active = true;
        tutorial.stage = TutorialStage::Scrambler;
        tutorial.phase = Phase::Playing;
    }

    on_events(
        &mut app.world,
        &[Event::RoundEnded {
            round: 1,
            dealt_damage: true,
        }],
    );

    assert_eq!(
        app.world.resource::<Tutorial>().phase,
        Phase::Failure,
        "a round that missed the scrambler must retry the lesson"
    );
    assert!(
        !app.world
            .resource::<crate::game::meta::Meta>()
            .profile
            .tutorial_completed,
        "missing the scrambler must not complete the tutorial"
    );
}

#[test]
fn a_tutorial_round_is_never_written_as_an_endless_save() {
    let mut app = app();
    flow::start_tutorial(&mut app.world);
    app.world
        .resource_mut::<Game>()
        .0
        .field
        .set(4, 4, 4, Entry::Block(Block { hp: 1 }));

    crate::game::sync::round_ended(&mut app.world, 1);

    assert!(
        !app.world
            .resource::<crate::game::meta::Meta>()
            .has_run(crate::sim::GameMode::Endless),
        "the tutorial's fixed fields never replace a real saved run"
    );
}
