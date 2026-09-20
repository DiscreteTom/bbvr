//! The shop panel: what it builds, what a click does, and what the ray hits.

use super::*;
use crate::game::components::Aim;
use draclyn::ecs::prelude::World;
use draclyn::{App, Camera, InputModule, SceneModule, UiEvents, UiModule, Vec3};

/// An app wired like the game's, with the real UI module so the shop's widgets
/// lay out and its buttons behave like the ones in a headset.
fn shop_app() -> App {
    let mut app = App::new_frame_loop();
    app.add_module(SceneModule);
    app.add_module(UiModule);
    app.add_module(InputModule);
    app.world.spawn((
        Camera::default_3d(),
        Transform {
            translation: Vec3::new(0.0, 1.6, 0.0),
            ..Default::default()
        },
    ));
    app.world.insert_resource(Game(Sim::new(1)));
    app.world.insert_resource(Views::default());
    app.world
        .insert_resource(crate::game::effects::Effects::default());
    app.world
        .insert_resource(crate::game::laser_fx::Lasers::default());
    app.world
        .insert_resource(crate::game::flight::Flights::default());
    app.world
        .insert_resource(crate::game::trail::Trails::default());
    app.world.insert_resource(Meta::default());
    app.world.insert_resource(Shop::default());
    app.world.insert_resource(Aim::default());
    app
}

fn click(world: &mut World, entity: Entity) {
    world.resource_mut::<UiEvents>().0.push(UiEvent::Pressed(entity));
    update(world);
}

#[test]
fn opening_the_shop_builds_a_panel_with_a_button_per_ball_and_a_play_button() {
    let mut app = shop_app();
    open(&mut app.world, 0, 0, 0);
    let shop = app.world.resource::<Shop>();
    assert!(shop.is_open());
    assert_eq!(shop.rows.len(), BallType::ALL.len());
    assert!(shop.play.is_some());
    assert!(shop.coins.is_some());
    assert!(shop.summary.is_some(), "the loss needs a summary to read");
    assert!(
        app.world.get::<UiPresenter>(shop.root.unwrap()).is_some(),
        "the shop is a panel in the world, not a screen overlay"
    );
}

#[test]
fn buying_a_ball_spends_coins_and_equips_it() {
    let mut app = shop_app();
    open(&mut app.world, 0, 0, 0);
    app.world.resource_mut::<Meta>().profile.coins = 500;
    let button = app
        .world
        .resource::<Shop>()
        .rows
        .iter()
        .find(|(_, ball)| *ball == BallType::Pebble)
        .map(|(button, _)| *button)
        .unwrap();

    click(&mut app.world, button);

    let meta = app.world.resource::<Meta>();
    assert!(meta.profile.owns(BallType::Pebble));
    assert_eq!(meta.profile.equipped, BallType::Pebble);
    assert_eq!(meta.profile.coins, 500 - BallType::Pebble.price());
}

#[test]
fn a_ball_that_costs_more_than_the_player_has_is_not_bought() {
    let mut app = shop_app();
    open(&mut app.world, 0, 0, 0);
    app.world.resource_mut::<Meta>().profile.coins = 1;
    let button = app
        .world
        .resource::<Shop>()
        .rows
        .iter()
        .find(|(_, ball)| *ball == BallType::Cannon)
        .map(|(button, _)| *button)
        .unwrap();

    click(&mut app.world, button);

    let meta = app.world.resource::<Meta>();
    assert!(!meta.profile.owns(BallType::Cannon));
    assert_eq!(meta.profile.coins, 1);
}

#[test]
fn play_again_closes_the_shop_and_starts_a_run_with_the_equipped_ball() {
    let mut app = shop_app();
    open(&mut app.world, 0, 0, 0);
    {
        let mut meta = app.world.resource_mut::<Meta>();
        meta.profile.coins = 500;
        meta.profile.buy(BallType::Dart);
    }
    let play = app.world.resource::<Shop>().play.unwrap();

    click(&mut app.world, play);

    assert!(!app.world.resource::<Shop>().is_open());
    let game = app.world.resource::<Game>();
    assert_eq!(game.0.ball, BallType::Dart);
    assert_eq!(game.0.state, crate::sim::State::Ready);
    assert_eq!(game.0.round, 1);
}

#[test]
fn a_run_ending_banks_its_coins_pays_for_the_rounds_and_opens_the_shop() {
    let mut app = shop_app();
    {
        let mut game = app.world.resource_mut::<Game>();
        game.0.coins = 7;
        game.0.score = 1234;
        game.0.best_round_damage = 88;
        // The run ended at the start of round 11, so ten rounds were played.
        game.0.round = 11;
    }
    on_run_lost(&mut app.world);
    let meta = app.world.resource::<Meta>();
    assert_eq!(meta.profile.coins, 7 + 10);
    assert_eq!(
        meta.profile.best_round, 10,
        "the summary counts rounds survived, not the round the run ended on"
    );
    assert_eq!(meta.profile.best_score, 1234);
    assert!(app.world.resource::<Shop>().is_open());
}

#[test]
fn the_summary_leads_with_the_rounds_and_the_best_round() {
    let mut app = shop_app();
    {
        let mut game = app.world.resource_mut::<Game>();
        game.0.round = 13;
        game.0.best_round_damage = 148;
        game.0.score = 4200;
    }
    on_run_lost(&mut app.world);
    let summary = {
        let shop = app.world.resource::<Shop>();
        let entity = shop.summary.expect("the summary exists");
        app.world.get::<UiText>(entity).map(|text| text.content.clone())
    }
    .expect("the summary is a label");
    assert!(summary.contains("12 ROUNDS"), "{summary}");
    assert!(summary.contains("BEST ROUND 148"), "{summary}");
}

#[test]
fn the_shop_only_opens_once_per_run_end() {
    let mut app = shop_app();
    on_run_lost(&mut app.world);
    let first = app.world.resource::<Shop>().root;
    on_run_lost(&mut app.world);
    assert_eq!(first, app.world.resource::<Shop>().root);
}
