use super::*;
use crate::game::components::{Aim, CubePose};
use crate::game::tuning::*;
use crate::sim::save::RunSave;
use crate::sim::tuning::{CUBE_HALF, INNER_MAX, INNER_MIN, ROOM_CAPACITY};
use crate::sim::{BallType, Block, Entry, GameMode, Sim, State};
use draclyn::ecs::prelude::ChildOf;
use draclyn::{I18nKey, Quat, Transform, Translated, UiText};

fn world_with_sim(sim: Sim) -> (World, Entity, RoomScore) {
    let mut world = World::new();
    let room = world.spawn(Transform::default()).id();
    world.insert_resource(Game(sim));
    world.insert_resource(Aim::default());
    world.insert_resource(CubePose::default());
    let panel = spawn(&mut world, room);
    world.insert_resource(panel);
    (world, room, panel)
}

fn world_with_score() -> (World, Entity, RoomScore) {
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

    assert_eq!(shown(&world, panel.readout), "ROUND 4    TIME 12:34");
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
fn a_refused_trigger_warns_on_the_operation_panel_without_touching_the_run_values() {
    let (mut world, _, panel) = world_with_score();
    world.resource_mut::<Game>().0.score = 12;
    world.resource_mut::<Game>().0.blocks_smashed = 3;
    world.resource_mut::<Game>().0.state = State::Resolving;
    update(&mut world, 0.0);
    let stats = [
        shown(&world, panel.score_text),
        shown(&world, panel.score_gain_text),
        shown(&world, panel.smashed_text),
        shown(&world, panel.smashed_gain_text),
    ];
    let readout = shown(&world, panel.readout);

    on_events(
        &mut world,
        &[Event::Refused {
            reason: Refusal::Inside,
        }],
    );
    update(&mut world, 1.0 / 60.0);

    let warning = world.get::<UiText>(panel.controls).expect("warning");
    assert_eq!(warning.content, Key::RefusedInside.tr(Language::En));
    assert_eq!(warning.color, Some(ROOM_PROMPT_NOTICE_COLOR));
    assert_eq!(
        [
            shown(&world, panel.score_text),
            shown(&world, panel.score_gain_text),
            shown(&world, panel.smashed_text),
            shown(&world, panel.smashed_gain_text),
        ],
        stats,
        "the refusal leaves the merged run panel's values alone"
    );
    assert_eq!(shown(&world, panel.readout), readout);

    update(&mut world, ROOM_PROMPT_NOTICE_SECS);
    let restored = world.get::<UiText>(panel.controls).expect("restored text");
    assert_eq!(restored.content, Key::Controls.tr(Language::En));
    assert_eq!(restored.color, Some(ROOM_PROMPT_COLOR));
}

#[test]
fn the_run_line_and_stats_use_the_requested_format_in_every_language() {
    let mut sim = Sim::new(1);
    sim.score = 223;
    sim.blocks_smashed = 13;
    sim.run_secs = 754.0;
    sim.state = State::Resolving;

    assert_eq!(readout(&sim, Language::En), "ROUND 1    TIME 12:34");
    assert_eq!(readout(&sim, Language::Zh), "回合 1    时间 12:34");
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
fn the_run_panel_keeps_every_value_in_one_compact_layout() {
    for (canvas, meters, name) in [
        (ROOM_HUD_CANVAS, ROOM_HUD_METERS, "run"),
        (ROOM_PROMPT_CANVAS, ROOM_PROMPT_METERS, "operation"),
    ] {
        let canvas_aspect = canvas.x / canvas.y;
        let physical_aspect = meters.x / meters.y;
        assert!(
            (canvas_aspect - physical_aspect).abs() < 1e-4,
            "the {name} panel must not stretch: {canvas_aspect} vs {physical_aspect}"
        );
    }
    assert!(
        ROOM_HUD_METERS.y > ROOM_PROMPT_METERS.y,
        "the merged run panel is taller than the operation prompt"
    );
    assert!(
        ROOM_HUD_SCORE_GAIN_X + ROOM_HUD_GAIN_WIDTH <= ROOM_HUD_SMASHED_X,
        "score and smashed blocks use separate columns on one line"
    );
    assert!(
        ROOM_HUD_SMASHED_GAIN_X + ROOM_HUD_GAIN_WIDTH <= ROOM_HUD_CANVAS.x,
        "the smashed-block column stays inside the merged panel"
    );
    assert!(
        ROOM_HUD_SCORE_X + ROOM_HUD_TOTAL_WIDTH <= ROOM_HUD_SCORE_GAIN_X,
        "the score total and its gain are separate labels"
    );
    assert!(
        ROOM_HUD_SMASHED_X + ROOM_HUD_TOTAL_WIDTH <= ROOM_HUD_SMASHED_GAIN_X,
        "the smashed total and its gain are separate labels"
    );
    assert!(ROOM_HUD_READOUT_Y + ROOM_HUD_READOUT_HEIGHT <= ROOM_HUD_STAT_Y);
    assert!(ROOM_HUD_STAT_Y + ROOM_HUD_STAT_HEIGHT <= ROOM_HUD_PROGRESS_Y);
    assert!(
        ROOM_HUD_PROGRESS_Y + ROOM_HUD_PROGRESS_HEIGHT <= ROOM_HUD_CANVAS.y,
        "the fill bar stays inside the merged panel"
    );
    assert!(ROOM_HUD_READOUT_FONT < ROOM_HUD_READOUT_HEIGHT);
    assert!(ROOM_HUD_STAT_FONT < ROOM_HUD_STAT_HEIGHT);
    assert!(ROOM_PROMPT_FONT < ROOM_PROMPT_LINE_HEIGHT);
    assert!(
        ROOM_HUD_PROGRESS_FONT < ROOM_HUD_PROGRESS_HEIGHT
            && ROOM_HUD_PROGRESS_FONT > ROOM_HUD_PROGRESS_HEIGHT * 0.5
    );
    assert!(ROOM_HUD_CANVAS.x > ROOM_HUD_PROGRESS_X);
}

#[test]
fn the_room_fill_bar_is_on_the_merged_panel_and_follows_the_inner_room() {
    let (mut world, _, panel) = world_with_score();
    world.resource_mut::<Game>().0.field.clear();
    update(&mut world, 0.0);

    let mut progress = world.get::<ProgressBar>(panel.progress).expect("fill bar");
    assert_eq!(progress.value, 0.0);
    assert_eq!(progress.max, ROOM_CAPACITY as f32);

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
        "the outer ball-flight layer does not count toward room fill"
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
    assert_eq!(progress.value, ROOM_CAPACITY as f32);
    assert_eq!(shown(&world, panel.progress_text), "100%");
}

#[test]
fn the_run_and_operation_panels_sit_opposite_each_other_on_the_room_sphere() {
    let (mut world, room, panel) = world_with_score();
    assert!(
        (ROOM_PANEL_RADIUS - CUBE_HALF * 3.0_f32.sqrt()).abs() < 1e-5,
        "the panels sit on the cube's circumscribed sphere"
    );
    for root in [panel.hud_root, panel.prompt_root] {
        assert_eq!(
            world.get::<ChildOf>(root).map(|parent| parent.0),
            Some(room),
            "the room carries each panel when it moves"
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
            let transform = *world.get::<Transform>(root).expect("room panel");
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
                "the room's turn does not roll the panel"
            );
            transforms.push((at, played_rotation));
        }
        let (hud_at, _) = transforms[0];
        let (prompt_at, _) = transforms[1];
        let hud_from_room = hud_at - pose.translation;
        let prompt_from_room = prompt_at - pose.translation;
        assert!(
            (hud_from_room.length() - (ROOM_PANEL_RADIUS + ROOM_HUD_METERS.y * 0.5)).abs() < 1e-4,
            "the merged run panel is centred just outside the room sphere"
        );
        assert!(
            (prompt_from_room.length() - (ROOM_PANEL_RADIUS + ROOM_PROMPT_METERS.y * 0.5)).abs()
                < 1e-4,
            "the operation prompt is centred just outside the room sphere"
        );
        assert!(
            hud_from_room.normalize().dot(prompt_from_room.normalize()) < -0.999,
            "the operation prompt is below the room, opposite the run panel"
        );
    }
}
