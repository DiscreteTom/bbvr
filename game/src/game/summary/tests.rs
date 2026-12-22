use super::*;
use draclyn::ecs::prelude::QueryState;
use draclyn::{Camera, Quat, Time, UiEvents, UiPointers, UiPresenter, Vec3};

use crate::game::components::{Aim, CubePose, Game};
use crate::sim::Sim;

/// A world with a camera and an open summary whose root is already placed,
/// plus the resources `update` reads. Nothing else is set up: the test is
/// about where the panel is, not what is written on it.
fn world_with_open_summary() -> (World, Entity, Entity) {
    let mut world = World::default();
    world.init_resource::<Time>();
    let camera = world
        .spawn((
            Camera::default_3d(),
            Transform {
                translation: Vec3::new(0.0, 1.6, 0.0),
                ..Default::default()
            },
        ))
        .id();
    let root = world
        .spawn((
            UiPresenter::panel(CANVAS, METERS),
            Transform {
                translation: Vec3::new(0.2, 1.4, -1.3),
                rotation: Quat::from_rotation_y(0.6),
                ..Default::default()
            },
        ))
        .id();
    world.insert_resource(Summary {
        root: Some(root),
        ..Default::default()
    });
    world.insert_resource(Meta::default());
    world.insert_resource(UiEvents::default());
    world.insert_resource(UiPointers::default());
    world.insert_resource(Aim::default());
    world.insert_resource(CubePose::default());
    (world, camera, root)
}

/// The panel is a thing standing in the world, not a label on the player's
/// face. A frame that follows the head would be carried along by every turn;
/// the design's own rule is that nothing the player has to read follows
/// their head, so the panel holds the place it was put.
#[test]
fn an_open_summary_holds_its_place_as_the_head_turns() {
    let (mut world, camera, root) = world_with_open_summary();
    let placed = *world.get::<Transform>(root).expect("the panel");

    // The player looks somewhere else and steps aside.
    *world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: Vec3::new(1.1, 1.5, 0.4),
        rotation: Quat::from_rotation_y(-1.0),
        ..Default::default()
    };
    update(&mut world);

    let after = *world.get::<Transform>(root).expect("the panel");
    assert_eq!(
        (after.translation, after.rotation),
        (placed.translation, placed.rotation),
        "the panel is fixed in the world"
    );
}

/// A recentred play space moves the player out from under a panel that is
/// standing in the world, so the open summary goes back in front of them.
#[test]
fn a_recentred_play_space_puts_the_open_summary_back_in_front() {
    let (mut world, _camera, root) = world_with_open_summary();
    // Somewhere off to the side and behind, where a recentre can leave a
    // panel that was in front of the player a moment ago.
    *world.get_mut::<Transform>(root).expect("the panel") = Transform {
        translation: Vec3::new(3.0, 1.0, 2.0),
        rotation: Quat::from_rotation_y(1.0),
        ..Default::default()
    };
    world.insert_resource(crate::game::recenter::test_support::recentred_play_space(
        Some(crate::game::recenter::test_support::standing_at_the_origin()),
    ));

    crate::game::recenter::follow(&mut world);

    let placed = *world.get::<Transform>(root).expect("the panel");
    let ahead = Vec3::new(0.0, 1.6 + panel::HEIGHT, -panel::DISTANCE);
    assert!(
        (placed.translation - ahead).length() < 1e-3,
        "the panel is back in front of the camera at {:?}",
        placed.translation
    );
}

/// The run is banked *before* the summary is drawn, so the board the player
/// reads is the one their run has just landed on — and it names their score.
#[test]
fn a_finished_run_is_banked_and_shown_on_the_leaderboard() {
    let mut world = World::default();
    world.init_resource::<Time>();
    world.spawn((Camera::default_3d(), Transform::default()));
    world.insert_resource(Summary::default());
    world.insert_resource(Meta::default());
    world.insert_resource(UiEvents::default());
    world.insert_resource(UiPointers::default());
    world.insert_resource(crate::game::flow::Run::default());
    let mut sim = Sim::new(7);
    sim.score = 4137;
    world.insert_resource(Game(sim));

    on_run_lost(&mut world);

    assert!(world.resource::<Summary>().is_open(), "the summary is up");
    assert_eq!(
        world.resource::<Meta>().profile.leaderboard,
        vec![4137],
        "the run went on the board"
    );
    assert!(
        world
            .resource::<Meta>()
            .profile
            .ball_unlocked(crate::sim::BallType::Drift),
        "the first arcade results screen unlocks the Drift ball"
    );
    assert_eq!(
        world.resource::<crate::game::notice::NoticeHud>().queued(),
        1,
        "the Drift unlock is queued for the results screen"
    );
    let mut query = QueryState::<&draclyn::UiText>::new(&mut world);
    let shown: Vec<String> = query
        .iter(&world)
        .map(|text| text.content.clone())
        .collect();
    assert!(
        shown.iter().any(|text| text.contains("4137")),
        "the board on the panel names the run: {shown:?}"
    );
    let mut buttons = QueryState::<&crate::game::block_ui::BlockButton>::new(&mut world);
    assert_eq!(
        buttons.iter(&world).count(),
        2,
        "play again and main menu are one-hit-point cubes"
    );
    let play = world
        .get::<Transform>(world.resource::<Summary>().play.expect("play again"))
        .expect("the play-again cube is placed")
        .translation;
    let menu = world
        .get::<Transform>(world.resource::<Summary>().menu.expect("main menu"))
        .expect("the main-menu cube is placed")
        .translation;
    assert!(
        (play.y - menu.y).abs() < 1e-6,
        "the summary actions share a horizontal row: {play:?} vs {menu:?}"
    );
    assert!(
        play.x < menu.x && play.x >= -panel::METERS.x * 0.5 && menu.x <= panel::METERS.x * 0.5,
        "both summary actions stay in reading order inside the panel: {play:?} vs {menu:?}"
    );
    #[cfg(feature = "steam-runtime")]
    assert!(
        play.x < 0.0 && menu.x > 0.0,
        "the Steam summary centers its actions below three columns: {play:?} vs {menu:?}"
    );
}

/// Button words are separate world panels from the summary backdrop. Their
/// depth order can flip as the player's eye moves, so they use a later named
/// canvas band and always compose after the dark panel.
#[test]
fn summary_button_words_compose_after_the_backdrop_at_any_head_pose() {
    let mut world = World::default();
    world.init_resource::<Time>();
    world.spawn((Camera::default_3d(), Transform::default()));
    world.insert_resource(Summary::default());
    world.insert_resource(Meta::default());
    world.insert_resource(UiEvents::default());
    world.insert_resource(UiPointers::default());
    world.insert_resource(crate::game::flow::Run::default());
    world.insert_resource(Game(Sim::new(7)));

    on_run_lost(&mut world);

    let root = world.resource::<Summary>().root.expect("the summary root");
    let backdrop = panel_layer(&world, root);
    let mut buttons = QueryState::<&crate::game::block_ui::BlockButton>::new(&mut world);
    let labels: Vec<Entity> = buttons.iter(&world).map(|button| button.0.label).collect();
    assert_eq!(
        labels.len(),
        2,
        "play again and main menu are both labelled"
    );
    for label in labels {
        assert!(
            panel_layer(&world, label) > backdrop,
            "every action word uses a later named band than the summary backdrop"
        );
    }
}

#[cfg(feature = "steam-runtime")]
#[test]
fn steam_builds_show_both_leaderboards_inside_the_summary_panel() {
    let mut world = World::default();
    world.init_resource::<Time>();
    world.spawn((Camera::default_3d(), Transform::default()));
    world.insert_resource(Summary::default());
    world.insert_resource(Meta::default());
    world.insert_resource(UiEvents::default());
    world.insert_resource(UiPointers::default());
    world.insert_resource(crate::game::flow::Run::default());
    world.insert_resource(Game(Sim::new(7)));

    on_run_lost(&mut world);

    let shown: Vec<String> = {
        let mut texts = QueryState::<&draclyn::UiText>::new(&mut world);
        texts
            .iter(&world)
            .map(|text| text.content.clone())
            .collect()
    };
    for key in [
        Key::LeaderboardLocalHeading,
        Key::LeaderboardSteamHeading,
        Key::LeaderboardSteamUnavailable,
    ] {
        let text = key.tr(crate::sim::options::Language::En);
        assert!(
            shown.iter().any(|line| line == &text),
            "the summary shows {text}: {shown:?}"
        );
    }

    let rows = world.resource::<Summary>().steam_rows.clone();
    assert_eq!(
        rows.len(),
        crate::game::steam_leaderboard::ENTRIES,
        "the summary reserves all ten Steam rows"
    );
    for row in rows {
        let node = world.get::<UiNode>(row).expect("a Steam row layout");
        assert!(
            node.offset_min.x >= 0.0
                && node.offset_min.y >= 0.0
                && node.offset_max.x <= CANVAS.x
                && node.offset_max.y <= CANVAS.y,
            "every Steam row stays inside the summary panel: {node:?}"
        );
    }
}

fn panel_layer(world: &World, entity: Entity) -> draclyn::SortingLayer {
    world
        .get::<UiPresenter>(entity)
        .expect("a world panel presenter")
        .layer
}
