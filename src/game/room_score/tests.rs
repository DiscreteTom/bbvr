use super::*;
use crate::game::tuning::{ROOM_SCORE_METERS, ROOM_SCORE_RADIUS};
use crate::sim::tuning::{CUBE_HALF, INNER_MAX, INNER_MIN, ROOM_CAPACITY};
use crate::sim::{Block, Entry, Sim};
use draclyn::{Quat, UiText};

fn world_with_score() -> World {
    let mut world = World::new();
    let room = world.spawn(Transform::default()).id();
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(Aim::default());
    world.insert_resource(CubePose::default());
    let score = spawn(&mut world, room);
    world.insert_resource(score);
    world
}

#[test]
fn the_scoreboard_shows_the_standing_score_and_the_current_round_gain() {
    let mut world = world_with_score();
    world.resource_mut::<Game>().0.score = 123;
    update(&mut world, 0.0);

    let score = *world.resource::<RoomScore>();
    assert_eq!(
        world.get::<UiText>(score.text).expect("score text").content,
        "ROUND 1    SCORE 0 +123    TIME 0:00"
    );
}

#[test]
fn the_room_panel_omits_a_zero_round_gain() {
    let mut world = world_with_score();
    update(&mut world, 0.0);

    let score = *world.resource::<RoomScore>();
    assert_eq!(
        world.get::<UiText>(score.text).expect("run text").content,
        "ROUND 1    SCORE 0    TIME 0:00",
        "a score with no current-round gain does not wear a +0 suffix"
    );
}

#[test]
fn the_room_panel_carries_the_controls_too() {
    let world = world_with_score();
    let panel = *world.resource::<RoomScore>();

    assert_eq!(
        world
            .get::<UiText>(panel.controls)
            .expect("control text")
            .content,
        Key::Controls.tr(Language::En)
    );
    assert!(
        world.get::<Translated<Key>>(panel.controls).is_some(),
        "the controls stay translated when the player changes language"
    );
}

#[test]
fn a_refused_trigger_warns_on_the_room_panel_and_then_the_numbers_come_back() {
    let mut world = world_with_score();
    update(&mut world, 0.0);
    let panel = *world.resource::<RoomScore>();
    let numbers = world
        .get::<UiText>(panel.text)
        .expect("run text")
        .content
        .clone();

    on_events(
        &mut world,
        &[Event::Refused {
            reason: Refusal::Inside,
        }],
    );
    update(&mut world, 1.0 / 60.0);

    let warning = world.get::<UiText>(panel.text).expect("warning");
    assert_eq!(warning.content, Key::RefusedInside.tr(Language::En));
    assert_eq!(warning.color, Some(ROOM_SCORE_NOTICE_COLOR));
    assert_eq!(
        world
            .get::<UiText>(panel.controls)
            .expect("control text")
            .content,
        Key::Controls.tr(Language::En),
        "the warning replaces the numbers, not the controls"
    );

    update(&mut world, ROOM_SCORE_NOTICE_SECS);
    let restored = world.get::<UiText>(panel.text).expect("restored text");
    assert_eq!(restored.content, numbers);
    assert_eq!(restored.color, Some(ROOM_SCORE_TEXT_COLOR));
}

#[test]
fn the_run_line_uses_the_room_score_format_in_every_language() {
    let mut sim = Sim::new(1);
    sim.score = 223;
    sim.run_secs = 754.0;

    assert_eq!(
        text(&sim, sim.score, Language::En),
        "ROUND 1    SCORE 0 +223    TIME 12:34"
    );
    assert_eq!(
        text(&sim, sim.score, Language::Zh),
        "回合 1    得分 0 +223    时间 12:34"
    );
}

#[test]
fn the_run_line_uses_the_room_score_item_without_drifting() {
    let mut sim = Sim::new(1);
    sim.score = 223;

    for shown in [0, 37, 123, 223] {
        let line = text(&sim, shown, Language::En);
        assert!(
            line.contains(&format!("SCORE {}", sim.room_score_text_for(shown))),
            "the panel's score item is the room scoreboard's own line at {shown}: {line}"
        );
    }
}

#[test]
fn the_enlarged_panel_keeps_its_aspect_and_fits_every_row() {
    let canvas_aspect = ROOM_SCORE_CANVAS.x / ROOM_SCORE_CANVAS.y;
    let physical_aspect = ROOM_SCORE_METERS.x / ROOM_SCORE_METERS.y;
    assert!(
        (canvas_aspect - physical_aspect).abs() < 1e-4,
        "the enlarged canvas must not stretch: {canvas_aspect} vs {physical_aspect}"
    );
    assert!(
        ROOM_SCORE_LINE_Y + ROOM_SCORE_LINE_HEIGHT <= ROOM_SCORE_PROGRESS_Y,
        "the run line and room-fill row must not overlap"
    );
    assert!(
        ROOM_SCORE_PROGRESS_Y + ROOM_SCORE_PROGRESS_HEIGHT <= ROOM_SCORE_HINT_Y,
        "the room-fill row and controls must not overlap"
    );
    assert!(
        ROOM_SCORE_HINT_Y + ROOM_SCORE_HINT_HEIGHT <= ROOM_SCORE_CANVAS.y,
        "the controls must stay inside the enlarged panel"
    );
    assert!(ROOM_SCORE_FONT < ROOM_SCORE_LINE_HEIGHT);
    assert!(ROOM_SCORE_HINT_FONT < ROOM_SCORE_HINT_HEIGHT);
    assert!(ROOM_SCORE_CANVAS.x > ROOM_SCORE_PROGRESS_X);
}

#[test]
fn the_room_fill_bar_follows_the_occupied_inner_cells() {
    let mut world = world_with_score();
    world.resource_mut::<Game>().0.field.clear();
    update(&mut world, 0.0);

    let panel = *world.resource::<RoomScore>();
    let mut progress = world.get::<ProgressBar>(panel.progress).expect("fill bar");
    assert_eq!(progress.value, 0.0);
    assert_eq!(progress.max, ROOM_CAPACITY as f32);
    let progress_text = world
        .get::<UiText>(panel.progress_text)
        .expect("fill percentage");
    assert_eq!(progress_text.content, "0%");
    assert_eq!(
        progress_text.font_size,
        Some(ROOM_SCORE_PROGRESS_FONT),
        "the percentage uses the panel's readable text size"
    );
    assert_eq!(
        ROOM_SCORE_PROGRESS_FONT, ROOM_SCORE_HINT_FONT,
        "the fill row and controls share one text size"
    );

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
    assert_eq!(
        world
            .get::<UiText>(panel.progress_text)
            .expect("fill percentage")
            .content,
        "100%"
    );
}

#[test]
fn the_scoreboard_stays_world_up_above_the_room_as_it_rotates() {
    let mut world = world_with_score();
    let score = *world.resource::<RoomScore>();
    assert!(
        (ROOM_SCORE_RADIUS - CUBE_HALF * 3.0_f32.sqrt()).abs() < 1e-5,
        "the panel sits on the cube's circumscribed sphere"
    );
    assert!(
        world.get::<ChildOf>(score.root).is_some(),
        "the room carries the panel when it moves"
    );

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

        let panel = *world.get::<Transform>(score.root).expect("score panel");
        let panel_at = pose.to_world(panel.translation);
        let wanted = pose.translation + Vec3::Y * ROOM_SCORE_RADIUS;
        let played_rotation = pose.rotation * panel.rotation;
        let panel_bottom = panel_at - played_rotation * Vec3::Y * (ROOM_SCORE_METERS.y * 0.5);
        assert!(
            (panel_bottom - wanted).length() < 1e-4,
            "the panel's bottom-centre stays on the world-space vertical above the \
             room centre: {panel_bottom:?} vs {wanted:?}"
        );

        let to_eye = (eye - panel_at).normalize();
        assert!(
            (played_rotation * Vec3::Z).dot(to_eye) > 0.999,
            "the panel faces the camera"
        );
        let upright = (Vec3::Y - to_eye * Vec3::Y.dot(to_eye)).normalize();
        assert!(
            (played_rotation * Vec3::Y).dot(upright) > 0.999,
            "the room's turn does not roll the scoreboard"
        );
    }
}
