//! The leaderboard: the panel lists the profile's best runs, high to low, in
//! the order they are read off the machine, and says so when there are none.

use super::*;
use crate::game::components::{Aim, CubePose};
use crate::game::i18n::Key;
use crate::sim::options::Language;
use crate::sim::Profile;
use draclyn::ecs::prelude::{Entity, QueryState, World};
use draclyn::{
    App, Camera, I18nKey, I18nModule, InputModule, SceneModule, Transform, UiModule, UiNode,
    UiPointers, Vec3,
};

fn leaderboard_app(leaderboard: Vec<u64>) -> App {
    let mut app = App::new_frame_loop();
    app.add_module(SceneModule);
    app.add_module(UiModule);
    app.add_module(InputModule);
    app.add_module(I18nModule::<Key, Language>::default());
    app.world.spawn((
        Camera::default_3d(),
        Transform {
            translation: Vec3::new(0.0, 1.6, 0.0),
            ..Default::default()
        },
    ));
    app.world.insert_resource(Leaderboard::default());
    app.world.insert_resource(Meta {
        profile: Profile {
            leaderboard,
            ..Default::default()
        },
        dirty: false,
        runs: [None, None],
    });
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(CubePose::default());
    app.world.insert_resource(UiPointers::default());
    app
}

fn panel_text(world: &mut World) -> Vec<String> {
    let mut query = QueryState::<&draclyn::UiText>::new(world);
    query
        .iter(world)
        .map(|text| text.content.clone())
        .filter(|text| !text.is_empty())
        .collect()
}

fn camera_of(world: &mut World) -> Entity {
    let mut query = QueryState::<(Entity, &Camera)>::new(world);
    query
        .iter(world)
        .map(|(entity, _)| entity)
        .next()
        .expect("the app has a camera")
}

#[test]
fn the_panel_lists_the_best_runs_high_to_low() {
    let mut app = leaderboard_app(vec![4137, 2626, 900]);

    open(&mut app.world);

    assert!(is_open(&app.world));
    let worn = panel_text(&mut app.world);
    for (rank, score) in [(1, 4137), (2, 2626), (3, 900)] {
        let line = Key::LeaderboardRow { rank, score }.tr(Language::En);
        assert!(
            worn.iter().any(|text| text == &line),
            "the board shows rank {rank} ({score}): {worn:?}"
        );
    }
    assert!(
        worn.iter()
            .any(|text| text == &Key::Leaderboard.tr(Language::En)),
        "under its own heading: {worn:?}"
    );
    assert!(
        app.world.resource::<Leaderboard>().back.is_some(),
        "and there is a way out"
    );
    assert!(
        app.world
            .get::<crate::game::block_ui::BlockButton>(
                app.world.resource::<Leaderboard>().back.expect("a way out"),
            )
            .is_some(),
        "the way out is a one-hit-point cube"
    );
}

#[test]
fn an_empty_board_says_there_is_nothing_yet() {
    let mut app = leaderboard_app(Vec::new());

    open(&mut app.world);

    let worn = panel_text(&mut app.world);
    assert!(
        worn.iter()
            .any(|text| text == &Key::LeaderboardEmpty.tr(Language::En)),
        "an empty board says so: {worn:?}"
    );
}

#[test]
fn scores_read_from_the_left_and_back_sits_in_the_bottom_right() {
    let mut app = leaderboard_app(vec![4137]);
    open(&mut app.world);
    let first = Key::LeaderboardRow {
        rank: 1,
        score: 4137,
    }
    .tr(Language::En);
    let mut texts = QueryState::<(Entity, &draclyn::UiText)>::new(&mut app.world);
    let score = texts
        .iter(&app.world)
        .find(|(_, text)| text.content == first)
        .map(|(entity, _)| entity)
        .expect("the first score");
    let score_layout = app.world.get::<UiNode>(score).expect("the score layout");
    assert!(
        score_layout.offset_max.x <= CANVAS.x * 0.5,
        "the score column stays on the left half: {score_layout:?}"
    );

    let back = app.world.resource::<Leaderboard>().back.expect("a way out");
    let back_at = app
        .world
        .get::<Transform>(back)
        .expect("the back cube is placed")
        .translation;
    assert!(
        back_at.x > 0.5 && back_at.y < -0.25,
        "back sits in the bottom-right corner: {back_at:?}"
    );
}

#[test]
fn the_board_keeps_its_place_as_the_head_turns() {
    let mut app = leaderboard_app(vec![4137]);
    open(&mut app.world);
    let root = app.world.resource::<Leaderboard>().root.expect("a panel");
    let placed = *app.world.get::<Transform>(root).expect("the panel");

    // The player looks somewhere else.
    let camera = camera_of(&mut app.world);
    *app.world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: Vec3::new(1.1, 1.5, 0.4),
        rotation: draclyn::Quat::from_rotation_y(-1.0),
        ..Default::default()
    };
    update(&mut app.world);

    let after = *app.world.get::<Transform>(root).expect("the panel");
    assert_eq!(
        (after.translation, after.rotation),
        (placed.translation, placed.rotation),
        "the panel is fixed in the world, not carried along by the head"
    );
}

#[test]
fn back_closes_the_leaderboard() {
    let mut app = leaderboard_app(vec![4137]);
    open(&mut app.world);
    let back = app.world.resource::<Leaderboard>().back.expect("a way out");

    crate::game::block_ui::press_for_test(&mut app.world, back);
    update(&mut app.world);

    assert!(!is_open(&app.world), "the board is gone");
}

#[cfg(feature = "steam-runtime")]
#[test]
fn steam_builds_add_a_second_column_for_the_global_board() {
    let mut app = leaderboard_app(vec![4137]);

    open(&mut app.world);

    let worn = panel_text(&mut app.world);
    for key in [
        Key::LeaderboardNoteSteam,
        Key::LeaderboardLocalHeading,
        Key::LeaderboardSteamHeading,
        Key::LeaderboardSteamUnavailable,
    ] {
        let text = key.tr(Language::En);
        assert!(
            worn.iter().any(|worn| worn == &text),
            "the Steam build shows {text}: {worn:?}"
        );
    }
}

#[cfg(feature = "steam-runtime")]
#[test]
fn a_long_steam_name_is_shortened_to_fit_the_right_column() {
    let entry = crate::game::steam_leaderboard::Entry {
        rank: 7,
        name: "A very long Steam persona name that cannot fit".to_string(),
        score: 12_345,
    };

    let line = crate::game::steam_leaderboard::steam_line(&entry);

    assert!(line.starts_with("7.  A very long Steam person…"), "{line}");
    assert!(line.ends_with("12345"), "{line}");
}
