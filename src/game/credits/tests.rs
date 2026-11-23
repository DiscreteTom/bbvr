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
fn three_strikes_on_the_engine_name_unlock_the_hidden_ball() {
    let mut app = credits_app();
    open(&mut app.world);
    let engine = app
        .world
        .resource::<Credits>()
        .engine
        .expect("engine control");
    assert_eq!(
        app.world
            .get::<draclyn::UiText>(
                app.world
                    .get::<crate::game::block_ui::BlockButton>(engine)
                    .expect("a shootable engine name")
                    .0
                    .label_text
            )
            .expect("the engine word")
            .content,
        "DRACLYN ENGINE"
    );

    for expected in 1..=3 {
        crate::game::block_ui::press_for_test(&mut app.world, engine);
        update(&mut app.world);
        assert_eq!(
            app.world.resource::<Meta>().profile.draclyn_clicks,
            expected
        );
    }

    assert!(
        app.world
            .resource::<Meta>()
            .profile
            .ball_unlocked(BallType::Draclyn),
        "the third strike completes the hidden credits condition"
    );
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
