use super::*;
use crate::game::components::{Aim, CubePose};
use crate::game::tuning::*;
use crate::sim::save::RunSave;
use crate::sim::tuning::{CONTAINER_CAPACITY, CUBE_HALF, INNER_MAX, INNER_MIN};
use crate::sim::{BallType, Block, Entry, GameMode, Sim, State};
use draclyn::ecs::prelude::ChildOf;
use draclyn::{
    I18nKey, Quat, RenderGroup, RenderGroupDepth, Transform, Translated, UiPresenter, UiText,
};

fn world_with_sim(sim: Sim) -> (World, Entity, ContainerScore) {
    let mut world = World::new();
    let container = world.spawn(Transform::default()).id();
    world.insert_resource(Game(sim));
    world.insert_resource(Aim::default());
    world.insert_resource(CubePose::default());
    let panel = spawn(&mut world, container);
    world.insert_resource(panel);
    (world, container, panel)
}

fn world_with_score() -> (World, Entity, ContainerScore) {
    world_with_sim(Sim::new(1))
}

fn shown(world: &World, entity: Entity) -> String {
    world
        .get::<UiText>(entity)
        .expect("the panel label")
        .content
        .clone()
}

#[test]
fn the_merged_panel_has_round_time_fill_score_and_smashed_blocks() {
    let mut sim = Sim::restore(
        &RunSave {
            mode: GameMode::Arcade,
            round: 4,
            score: 100,
            blocks_smashed: 20,
            magazine: 1,
            best_round_damage: 9,
            run_secs: 80,
            rng: 1,
            cells: Vec::new(),
        },
        BallType::Standard,
    );
    sim.score = 223;
    sim.blocks_smashed = 33;
    sim.run_secs = 754.0;
    sim.state = State::Resolving;
    let (mut world, _, panel) = world_with_sim(sim);
    update(&mut world, 0.0);

    assert_eq!(
        shown(&world, panel.readout),
        "ARCADE MODE    ROUND 4    TIME 12:34"
    );
    assert_eq!(shown(&world, panel.score_text), "SCORE 100");
    assert_eq!(shown(&world, panel.score_gain_text), "+123");
    assert_eq!(shown(&world, panel.smashed_text), "SMASHED 20");
    assert_eq!(shown(&world, panel.smashed_gain_text), "+13");
    assert_eq!(shown(&world, panel.progress_text), "0%");
    for label in [
        panel.readout,
        panel.score_text,
        panel.score_gain_text,
        panel.smashed_text,
        panel.smashed_gain_text,
        panel.progress,
        panel.progress_text,
    ] {
        assert_eq!(
            world.get::<ChildOf>(label).map(|parent| parent.0),
            Some(panel.hud_root)
        );
    }
}

#[test]
fn the_operation_panel_carries_the_controls() {
    let (mut world, _, panel) = world_with_score();
    update(&mut world, 0.0);

    assert_eq!(
        shown(&world, panel.controls),
        Key::Controls.tr(Language::En)
    );
    assert_eq!(
        Key::Controls.tr(Language::Zh),
        "扳机键开火\nA/B/X/Y切换透视 / 长按召回小球\n摇杆旋转容器 / 抓握移动容器"
    );
    assert_eq!(
        shown(&world, panel.controls).lines().count(),
        3,
        "the operation panel keeps its instructions to three concise rows"
    );
    assert_eq!(
        world.get::<ChildOf>(panel.controls).map(|parent| parent.0),
        Some(panel.prompt_root)
    );
    assert!(
        world.get::<Translated<Key>>(panel.controls).is_some(),
        "the controls stay translated when the player changes language"
    );
}

#[test]
fn the_operation_panel_can_step_aside_while_the_top_panel_stays_up() {
    let (mut world, _, panel) = world_with_score();
    update(&mut world, 0.0);
    assert_eq!(
        world
            .get::<Transform>(panel.prompt_root)
            .expect("the operation panel")
            .scale,
        Vec3::ONE
    );

    set_controls_visible(&mut world, false);
    update(&mut world, 0.0);
    assert_eq!(
        world
            .get::<Transform>(panel.prompt_root)
            .expect("the hidden operation panel")
            .scale,
        Vec3::ZERO,
        "the tutorial hides only the controls below the container"
    );
    assert_eq!(
        world
            .get::<Transform>(panel.hud_root)
            .expect("the run panel")
            .scale,
        Vec3::ONE
    );

    set_controls_visible(&mut world, true);
    update(&mut world, 0.0);
    assert_eq!(
        world
            .get::<Transform>(panel.prompt_root)
            .expect("the restored operation panel")
            .scale,
        Vec3::ONE
    );
}

#[test]
fn between_rounds_the_first_panel_returns_to_run_totals() {
    let sim = Sim::restore(
        &RunSave {
            mode: GameMode::Arcade,
            round: 4,
            score: 456,
            blocks_smashed: 17,
            magazine: 1,
            best_round_damage: 9,
            run_secs: 80,
            rng: 1,
            cells: Vec::new(),
        },
        BallType::Standard,
    );
    let (mut world, _, panel) = world_with_sim(sim);
    update(&mut world, 0.0);

    assert_eq!(shown(&world, panel.score_text), "SCORE 456");
    assert_eq!(shown(&world, panel.score_gain_text), "");
    assert_eq!(shown(&world, panel.smashed_text), "SMASHED 17");
    assert_eq!(shown(&world, panel.smashed_gain_text), "");
}

#[test]
fn the_run_line_and_stats_use_the_requested_format_in_every_language() {
    let mut sim = Sim::new(1);
    sim.score = 223;
    sim.blocks_smashed = 13;
    sim.run_secs = 754.0;
    sim.state = State::Resolving;

    assert_eq!(
        readout(&sim, false, Language::En),
        "ARCADE MODE    ROUND 1    TIME 12:34"
    );
    assert_eq!(
        readout(&sim, false, Language::Zh),
        "街机模式    回合 1    时间 12:34"
    );
    assert_eq!(
        stats(&sim, sim.score, sim.blocks_smashed, Language::En),
        Stats {
            score: "SCORE 0".into(),
            score_gain: "+223".into(),
            smashed: "SMASHED 0".into(),
            smashed_gain: "+13".into(),
        }
    );
    assert_eq!(
        stats(&sim, sim.score, sim.blocks_smashed, Language::Zh),
        Stats {
            score: "分数 0".into(),
            score_gain: "+223".into(),
            smashed: "击碎 0".into(),
            smashed_gain: "+13".into(),
        }
    );
}

#[test]
fn the_run_line_names_the_active_mode_before_the_round() {
    let mut sim = Sim::new(1);
    sim.round = 4;

    assert_eq!(
        readout(&sim, true, Language::Zh),
        "新手教程    回合 4    时间 0:00"
    );
    assert_eq!(
        readout(&sim, false, Language::Zh),
        "街机模式    回合 4    时间 0:00"
    );

    sim.mode = GameMode::Endless;
    assert_eq!(
        readout(&sim, false, Language::En),
        "ENDLESS MODE    ROUND 4    TIME 0:00"
    );
}

#[test]
fn the_run_panel_keeps_every_value_in_one_compact_layout() {
    assert!(
        (CONTAINER_HUD_METERS.x - 1.40).abs() < 1e-5,
        "the merged run panel is 50 cm wider than its original 90 cm width"
    );
    for (canvas, meters, name) in [
        (CONTAINER_HUD_CANVAS, CONTAINER_HUD_METERS, "run"),
        (
            CONTAINER_PROMPT_CANVAS,
            CONTAINER_PROMPT_METERS,
            "operation",
        ),
    ] {
        let canvas_aspect = canvas.x / canvas.y;
        let physical_aspect = meters.x / meters.y;
        assert!(
            (canvas_aspect - physical_aspect).abs() < 1e-4,
            "the {name} panel must not stretch: {canvas_aspect} vs {physical_aspect}"
        );
    }
    assert!(
        CONTAINER_HUD_METERS.y > CONTAINER_PROMPT_METERS.y,
        "the merged run panel is taller than the operation prompt"
    );
    assert!(
        CONTAINER_HUD_SCORE_GAIN_X + CONTAINER_HUD_GAIN_WIDTH <= CONTAINER_HUD_SMASHED_X,
        "score and smashed blocks use separate columns on one line"
    );
    assert!(
        CONTAINER_HUD_SMASHED_GAIN_X + CONTAINER_HUD_GAIN_WIDTH <= CONTAINER_HUD_CANVAS.x,
        "the smashed-block column stays inside the merged panel"
    );
    assert!(
        CONTAINER_HUD_SCORE_X + CONTAINER_HUD_TOTAL_WIDTH <= CONTAINER_HUD_SCORE_GAIN_X,
        "the score total and its gain are separate labels"
    );
    assert!(
        CONTAINER_HUD_SMASHED_X + CONTAINER_HUD_TOTAL_WIDTH <= CONTAINER_HUD_SMASHED_GAIN_X,
        "the smashed total and its gain are separate labels"
    );
    assert!(CONTAINER_HUD_READOUT_Y + CONTAINER_HUD_READOUT_HEIGHT <= CONTAINER_HUD_STAT_Y);
    assert!(CONTAINER_HUD_STAT_Y + CONTAINER_HUD_STAT_HEIGHT <= CONTAINER_HUD_PROGRESS_Y);
    assert!(
        CONTAINER_HUD_PROGRESS_Y + CONTAINER_HUD_PROGRESS_HEIGHT <= CONTAINER_HUD_CANVAS.y,
        "the fill bar stays inside the merged panel"
    );
    assert!(CONTAINER_HUD_READOUT_FONT < CONTAINER_HUD_READOUT_HEIGHT);
    assert!(CONTAINER_HUD_STAT_FONT < CONTAINER_HUD_STAT_HEIGHT);
    assert!(CONTAINER_PROMPT_FONT < CONTAINER_PROMPT_LINE_HEIGHT);
    assert!(
        CONTAINER_HUD_PROGRESS_FONT < CONTAINER_HUD_PROGRESS_HEIGHT
            && CONTAINER_HUD_PROGRESS_FONT > CONTAINER_HUD_PROGRESS_HEIGHT * 0.5
    );
    assert!(
        CONTAINER_HUD_PROGRESS_X
            >= CONTAINER_HUD_PROGRESS_LABEL_X + CONTAINER_HUD_PROGRESS_LABEL_WIDTH + 32.0,
        "the progress bar leaves the fill label a wide, uncluttered English-safe region"
    );
    assert!(CONTAINER_HUD_CANVAS.x > CONTAINER_HUD_PROGRESS_X);
}

#[test]
fn the_container_fill_bar_is_on_the_merged_panel_and_follows_the_inner_container() {
    let (mut world, _, panel) = world_with_score();
    world.resource_mut::<Game>().0.field.clear();
    update(&mut world, 0.0);

    let mut progress = world.get::<ProgressBar>(panel.progress).expect("fill bar");
    assert_eq!(progress.value, 0.0);
    assert_eq!(progress.max, CONTAINER_CAPACITY as f32);

    world
        .resource_mut::<Game>()
        .0
        .field
        .set(5, 5, 5, Entry::Block(Block { hp: 1 }));
    update(&mut world, 0.0);
    progress = world.get::<ProgressBar>(panel.progress).expect("fill bar");
    assert_eq!(progress.value, 1.0);

    world
        .resource_mut::<Game>()
        .0
        .field
        .set(0, 0, 0, Entry::Block(Block { hp: 1 }));
    update(&mut world, 0.0);
    progress = world.get::<ProgressBar>(panel.progress).expect("fill bar");
    assert_eq!(
        progress.value, 1.0,
        "the outer ball-flight layer does not count toward container fill"
    );

    for k in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for i in INNER_MIN..=INNER_MAX {
                world
                    .resource_mut::<Game>()
                    .0
                    .field
                    .set(i, j, k, Entry::Block(Block { hp: 1 }));
            }
        }
    }
    update(&mut world, 0.0);
    progress = world.get::<ProgressBar>(panel.progress).expect("fill bar");
    assert_eq!(progress.value, CONTAINER_CAPACITY as f32);
    assert_eq!(shown(&world, panel.progress_text), "100%");
}

#[test]
fn the_fill_bar_colour_turns_amber_at_sixty_and_red_at_eighty() {
    assert_eq!(progress_fill_color(0), CONTAINER_HUD_PROGRESS_FILL);
    assert_eq!(progress_fill_color(59), CONTAINER_HUD_PROGRESS_FILL);
    assert_eq!(progress_fill_color(60), CONTAINER_HUD_PROGRESS_WARNING);
    assert_eq!(progress_fill_color(79), CONTAINER_HUD_PROGRESS_WARNING);
    assert_eq!(progress_fill_color(80), CONTAINER_HUD_PROGRESS_DANGER);
    assert_eq!(progress_fill_color(100), CONTAINER_HUD_PROGRESS_DANGER);
    assert_ne!(
        CONTAINER_HUD_PROGRESS_WARNING,
        CONTAINER_HUD_PROGRESS_DANGER
    );
}

#[test]
fn the_progress_bar_applies_the_warning_colours_at_its_boundaries() {
    let (mut world, _, panel) = world_with_score();
    for (filled, expected) in [
        (599, CONTAINER_HUD_PROGRESS_FILL),
        (600, CONTAINER_HUD_PROGRESS_WARNING),
        (799, CONTAINER_HUD_PROGRESS_WARNING),
        (800, CONTAINER_HUD_PROGRESS_DANGER),
        (1000, CONTAINER_HUD_PROGRESS_DANGER),
    ] {
        {
            let field = &mut world.resource_mut::<Game>().0.field;
            field.clear();
            let mut left = filled;
            for k in INNER_MIN..=INNER_MAX {
                for j in INNER_MIN..=INNER_MAX {
                    for i in INNER_MIN..=INNER_MAX {
                        if left == 0 {
                            break;
                        }
                        field.set(i, j, k, Entry::Block(Block { hp: 1 }));
                        left -= 1;
                    }
                }
            }
            assert_eq!(left, 0, "the test filled every requested cell");
        }
        update(&mut world, 0.0);
        assert_eq!(
            world
                .get::<ProgressBar>(panel.progress)
                .expect("fill bar")
                .value_fill,
            Some(expected),
            "{filled} filled cells use the expected colour"
        );
    }
}

#[test]
fn the_run_and_operation_panels_sit_opposite_each_other_on_the_container_sphere() {
    let (mut world, container, panel) = world_with_score();
    assert!(
        (CONTAINER_PANEL_RADIUS - CUBE_HALF * 3.0_f32.sqrt()).abs() < 1e-5,
        "the panels sit on the cube's circumscribed sphere"
    );
    for root in [panel.hud_root, panel.prompt_root] {
        assert_eq!(
            world.get::<ChildOf>(root).map(|parent| parent.0),
            Some(container),
            "the container carries each panel when it moves"
        );
    }

    for pose in [
        CubePose::default(),
        CubePose {
            translation: Vec3::new(0.7, 1.2, -1.1),
            rotation: Quat::from_rotation_y(0.8) * Quat::from_rotation_x(-0.35),
            ..Default::default()
        },
    ] {
        world.insert_resource(pose);
        let eye = pose.to_world(Vec3::new(0.0, 1.5, 0.9));
        world.resource_mut::<Aim>().head = eye;
        update(&mut world, 0.0);

        let mut transforms = Vec::new();
        for root in [panel.hud_root, panel.prompt_root] {
            let transform = *world.get::<Transform>(root).expect("container panel");
            let at = pose.to_world(transform.translation);
            let played_rotation = pose.rotation * transform.rotation;
            let to_eye = (eye - at).normalize();
            let facing = (played_rotation * Vec3::Z).dot(to_eye);
            assert!(
                facing > 0.999,
                "the panel faces the camera: {facing} for {root:?}"
            );
            let panel_up = Vec3::Y;
            let upright = (panel_up - to_eye * panel_up.dot(to_eye)).normalize();
            assert!(
                (played_rotation * Vec3::Y).dot(upright) > 0.999,
                "the container's turn does not roll the panel"
            );
            transforms.push((at, played_rotation));
        }
        let (hud_at, _) = transforms[0];
        let (prompt_at, _) = transforms[1];
        let hud_from_container = hud_at - pose.translation;
        let prompt_from_container = prompt_at - pose.translation;
        assert!(
            (hud_from_container.length() - (CONTAINER_PANEL_RADIUS + CONTAINER_HUD_METERS.y * 0.5))
                .abs()
                < 1e-4,
            "the merged run panel is centred just outside the container sphere"
        );
        assert!(
            (prompt_from_container.length()
                - (CONTAINER_PANEL_RADIUS + CONTAINER_PROMPT_METERS.y * 0.5))
                .abs()
                < 1e-4,
            "the operation prompt is centred just outside the container sphere"
        );
        assert!(
            hud_from_container
                .normalize()
                .dot(prompt_from_container.normalize())
                < -0.999,
            "the operation prompt is below the container, opposite the run panel"
        );
    }
}

#[test]
fn both_container_panels_draw_above_world_depth() {
    let (world, _, panel) = world_with_score();

    for root in [panel.hud_root, panel.prompt_root] {
        let presenter = world
            .get::<UiPresenter>(root)
            .expect("a container panel presenter");
        assert_eq!(
            presenter.group,
            RenderGroup::overlay(CONTAINER_PANEL_RENDER_ORDER)
        );
        assert_eq!(presenter.group.depth, RenderGroupDepth::Clear);
        assert!(
            presenter.group.order > RenderGroup::WORLD.order,
            "the container interface draws above room geometry"
        );
        assert!(
            presenter.group.order < RenderGroup::SCREEN_UI.order,
            "screen UI and menus still draw over the container interface"
        );
    }
}
