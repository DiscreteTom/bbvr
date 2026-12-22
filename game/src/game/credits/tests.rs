//! The credits: who made the game, and the one way back out.

use super::*;
use crate::game::components::{Aim, CubePose};
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::sim::options::Language;
use crate::sim::BallType;
use draclyn::ecs::prelude::{QueryState, World};
use draclyn::{
    App, Camera, I18nKey, I18nModule, InputModule, SceneModule, UiModule, UiPointers, Vec3,
};

fn credits_app() -> App {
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
    app.world.insert_resource(Credits::default());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(CubePose::default());
    app.world.insert_resource(Meta::default());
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

#[test]
fn the_credits_say_who_made_the_game_and_offer_a_way_back() {
    let mut app = credits_app();

    open(&mut app.world);

    assert!(is_open(&app.world));
    assert!(
        app.world.resource::<Credits>().back.is_some(),
        "there is a way out of the credits"
    );
    assert!(
        app.world
            .get::<crate::game::block_ui::BlockButton>(
                app.world.resource::<Credits>().back.expect("a way out"),
            )
            .is_some(),
        "the way out is a one-hit-point cube"
    );
    let worn = panel_text(&mut app.world);
    assert!(
        worn.iter()
            .any(|text| text == &Key::CreditsBody.tr(Language::En)),
        "the panel says who made the game: {worn:?}"
    );
    assert!(
        worn.iter().any(|text| text == &Key::Back.tr(Language::En)),
        "and offers the way back: {worn:?}"
    );
}

#[test]
fn back_closes_the_credits() {
    let mut app = credits_app();
    open(&mut app.world);
    let back = app.world.resource::<Credits>().back.expect("a way out");

    crate::game::block_ui::press_for_test(&mut app.world, back);
    update(&mut app.world);

    assert!(!is_open(&app.world), "the credits are gone");
}

/// The music is not the game's own hands: the credits name the track and how it
/// was made, so an AI-generated piece is attributed rather than passed off.
#[test]
fn the_credits_name_the_background_music_and_its_source() {
    let mut app = credits_app();

    open(&mut app.world);

    let body = Key::CreditsBody.tr(Language::En);
    assert!(body.contains("SHANGHAI NIGHTS"), "{body}");
    assert!(body.contains("MINIMAX MUSIC-3.0"), "{body}");
    let worn = panel_text(&mut app.world);
    assert!(
        worn.iter().any(|text| text == &body),
        "and the panel wears it: {worn:?}"
    );
    assert!(
        worn.iter()
            .any(|text| text == &Key::CreditsEngineLine.tr(Language::En)),
        "the engine credit has its own paragraph: {worn:?}"
    );
}

/// The build number belongs to the title screen, not to the credits.
#[test]
fn the_credits_do_not_show_the_version_of_the_build() {
    let mut app = credits_app();
    let version = format!("v{}", env!("CARGO_PKG_VERSION"));

    open(&mut app.world);

    let worn = panel_text(&mut app.world);
    assert!(
        worn.iter().all(|text| text != &version),
        "the credits leave the build number to the title: {worn:?}"
    );
}

#[test]
fn three_hits_on_the_engine_block_unlock_the_hidden_ball() {
    let mut app = credits_app();
    open(&mut app.world);
    let engine = app
        .world
        .resource::<Credits>()
        .engine
        .as_ref()
        .expect("engine block");
    let block = engine.button.cube;
    assert_eq!(
        app.world
            .get::<crate::game::block_ui::ControlHits>(block)
            .expect("the engine block has hit points"),
        &crate::game::block_ui::ControlHits(3)
    );

    for remaining in [2, 1] {
        crate::game::block_ui::press_for_test(&mut app.world, block);
        update(&mut app.world);
        assert_eq!(
            app.world
                .get::<crate::game::block_ui::ControlHits>(block)
                .expect("the block survives"),
            &crate::game::block_ui::ControlHits(remaining)
        );
        let visual = app
            .world
            .get::<crate::game::block_ui::BlockButton>(block)
            .expect("the block stays shootable")
            .0;
        let number = crate::game::digits::NumberPage::up_to(3).tile(remaining as i32);
        for face in visual.hp {
            assert_eq!(
                app.world
                    .get::<draclyn::Mesh3D>(face)
                    .expect("a hit-point face")
                    .texture
                    .as_ref(),
                Some(&number),
                "the faces read {remaining}"
            );
        }
        assert!(app.world.get_entity(block).is_ok());
        assert!(!app
            .world
            .resource::<Meta>()
            .profile
            .ball_unlocked(BallType::Draclyn));
    }

    crate::game::block_ui::press_for_test(&mut app.world, block);
    update(&mut app.world);

    assert!(
        app.world.get_entity(block).is_err(),
        "the broken block is gone"
    );
    assert!(app.world.resource::<Credits>().engine.is_none());
    assert!(
        app.world
            .resource::<Meta>()
            .profile
            .ball_unlocked(BallType::Draclyn),
        "the third strike completes the hidden credits condition"
    );
}

#[test]
fn the_credits_are_two_columns_and_return_at_the_bottom_center() {
    let mut app = credits_app();
    open(&mut app.world);
    let credits = app.world.resource::<Credits>();
    let info = credits.info.expect("the left column");
    let engine_line = credits.engine_line.expect("the engine paragraph");
    let engine = credits.engine.as_ref().expect("the engine block");
    let back = credits.back.expect("the way out");

    let info_node = app.world.get::<UiNode>(info).expect("the info layout");
    let engine_node = app
        .world
        .get::<UiNode>(engine_line)
        .expect("the engine layout");
    let info_center = (info_node.offset_min + info_node.offset_max) * 0.5;
    let engine_center = (engine_node.offset_min + engine_node.offset_max) * 0.5;
    assert!(
        info_center.x < CANVAS.x * 0.5 && engine_center.x > CANVAS.x * 0.5,
        "the information and engine credit sit in opposite columns"
    );

    let pixel = |entity| {
        let at = app
            .world
            .get::<Transform>(entity)
            .expect("a placed cube")
            .translation;
        Vec2::new(
            (at.x / METERS.x + 0.5) * CANVAS.x,
            (0.5 - at.y / METERS.y) * CANVAS.y,
        )
    };
    let block = pixel(engine.button.cube);
    assert!(
        block.x > engine_center.x,
        "the 3-HP block sits beside the engine paragraph"
    );
    assert!(
        (block.y - engine_center.y).abs() < 1.0,
        "the block and engine paragraph share a line"
    );
    let back = pixel(back);
    assert!(
        (back.x - CANVAS.x * 0.5).abs() < 1e-5 && back.y > CANVAS.y * 0.8,
        "back is centered at the bottom: {back:?}"
    );
}

#[test]
fn an_unlocked_draclyn_ball_leaves_no_engine_block_in_the_credits() {
    let mut app = credits_app();
    app.world.resource_mut::<Meta>().profile.draclyn_clicks =
        crate::sim::profile::DRACLYN_CREDITS_CLICKS;

    open(&mut app.world);

    assert!(app.world.resource::<Credits>().engine.is_none());
}

#[test]
fn opening_the_credits_twice_does_nothing_the_second_time() {
    let mut app = credits_app();

    open(&mut app.world);
    let held = app.world.resource::<Credits>().root.expect("a panel");
    open(&mut app.world);

    assert_eq!(
        app.world.resource::<Credits>().root,
        Some(held),
        "the panel that was already up is the one that stays"
    );
}
