//! The main menu: the entries it offers, what each one does, and that *continue*
//! is only there to be used once there is a run to resume.

use super::*;
use crate::game::components::{Aim, CubePose, Game, Views};
use crate::game::flow::get;
use crate::game::i18n::Key;
use crate::sim::options::Language;
use crate::sim::Sim;
use draclyn::ecs::prelude::{QueryState, World};
use draclyn::{
    App, Camera, I18nModule, InputModule, InputState, KeyCode, Quat, SceneModule, UiEvents,
    UiModule, UiPointers, Vec3,
};

/// A world with a camera and everything the menu reads, and nothing that draws a
/// frame: enough to open the menu and press its buttons.
fn menu_app() -> App {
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
    app.world.insert_resource(MainMenu::default());
    app.world.insert_resource(Run::default());
    app.world
        .insert_resource(crate::game::settings::Settings::default());
    app.world
        .insert_resource(crate::game::settings::SettingsPanel::default());
    app.world
        .insert_resource(crate::game::credits::Credits::default());
    app.world
        .insert_resource(crate::game::meta::Meta::default());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(CubePose::default());
    app.world.insert_resource(Game(Sim::new(1)));
    app.world.insert_resource(Views::default());
    app.world
        .insert_resource(crate::game::balls::Balls::default());
    app.world.insert_resource(UiPointers::default());
    app
}

fn click(world: &mut World, entity: Entity) {
    world
        .resource_mut::<UiEvents>()
        .0
        .push(UiEvent::Pressed(entity));
    update(world);
}

fn button_for(app: &App, wanted: Item) -> Entity {
    app.world
        .resource::<MainMenu>()
        .items
        .iter()
        .find(|(_, item)| *item == wanted)
        .map(|(button, _)| *button)
        .expect("the menu offers this entry")
}

fn camera_of(world: &mut World) -> Entity {
    let mut cameras = QueryState::<(Entity, &Camera)>::new(world);
    cameras
        .iter(world)
        .map(|(entity, _)| entity)
        .next()
        .expect("the app has a camera")
}

#[test]
fn the_app_opens_on_the_title_screen_with_the_menu_up() {
    let mut app = menu_app();

    update(&mut app.world);

    assert!(
        is_open(&app.world),
        "the menu is the interface at the title"
    );
    assert_eq!(get(&app.world), Run::Title, "and no run has started");
}

#[test]
fn the_menu_offers_every_entry_a_menu_this_size_wants() {
    let mut app = menu_app();

    update(&mut app.world);

    let panel = app.world.resource::<MainMenu>();
    assert!(panel.is_open());
    let items: Vec<Item> = panel.items.iter().map(|(_, item)| *item).collect();
    assert_eq!(
        items,
        vec![
            Item::Start,
            Item::Continue,
            Item::Settings,
            Item::Credits,
            Item::Quit,
        ]
    );
}

#[test]
fn start_game_begins_a_run_and_takes_the_menu_down() {
    let mut app = menu_app();
    update(&mut app.world);
    let start = button_for(&app, Item::Start);
    app.world.resource_mut::<Game>().0.score = 500;

    click(&mut app.world, start);

    assert_eq!(get(&app.world), Run::Playing, "a fresh run is playing");
    assert!(!is_open(&app.world), "and the menu is out of the way");
    assert_eq!(app.world.resource::<Game>().0.score, 0, "a fresh run");
}

#[test]
fn continue_is_dimmed_until_there_is_a_run_to_resume() {
    let mut app = menu_app();

    // The title screen: nothing behind the menu to go back to.
    update(&mut app.world);
    let continue_button = button_for(&app, Item::Continue);
    assert!(
        app.world.get::<Disabled>(continue_button).is_some(),
        "there is nothing to continue yet"
    );

    // A run in progress, paused: now there is.
    flow::set(&mut app.world, Run::Paused);
    update(&mut app.world);
    assert!(
        app.world.get::<Disabled>(continue_button).is_none(),
        "the run can be resumed"
    );
}

#[test]
fn continue_resumes_the_paused_run() {
    let mut app = menu_app();
    flow::set(&mut app.world, Run::Paused);
    update(&mut app.world);
    let continue_button = button_for(&app, Item::Continue);

    click(&mut app.world, continue_button);

    assert_eq!(get(&app.world), Run::Playing, "the run resumes");
    assert!(!is_open(&app.world), "and the menu goes");
}

#[test]
fn pressing_continue_with_nothing_to_resume_does_nothing() {
    let mut app = menu_app();
    update(&mut app.world);
    let continue_button = button_for(&app, Item::Continue);

    click(&mut app.world, continue_button);

    assert_eq!(get(&app.world), Run::Title, "still at the title");
    assert!(is_open(&app.world), "and still at the menu");
}

#[test]
fn settings_opens_in_place_of_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    let settings = button_for(&app, Item::Settings);

    click(&mut app.world, settings);

    assert!(
        crate::game::settings::is_open(&app.world),
        "the settings panel is up"
    );
    assert!(
        !is_open(&app.world),
        "and it is drawn instead of the menu, not over it"
    );
}

#[test]
fn closing_the_settings_puts_the_menu_back() {
    let mut app = menu_app();
    update(&mut app.world);
    let settings = button_for(&app, Item::Settings);
    click(&mut app.world, settings);

    crate::game::settings::close(&mut app.world);
    update(&mut app.world);

    assert!(
        is_open(&app.world),
        "the menu comes back where the settings were opened from"
    );
}

#[test]
fn credits_opens_in_place_of_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    let credits = button_for(&app, Item::Credits);

    click(&mut app.world, credits);

    assert!(crate::game::credits::is_open(&app.world));
    assert!(!is_open(&app.world));
}

#[test]
fn quit_asks_the_app_to_stop() {
    let mut app = menu_app();
    app.world.insert_resource(draclyn::AppExit::default());
    update(&mut app.world);
    let quit = button_for(&app, Item::Quit);

    click(&mut app.world, quit);

    assert!(app.world.resource::<draclyn::AppExit>().has_requested_exit);
}

#[test]
fn the_menu_button_pauses_a_run_and_resumes_it() {
    let mut app = menu_app();
    flow::set(&mut app.world, Run::Playing);

    let mut input = InputState::default();
    input.keyboard.press(KeyCode::KeyO);
    app.world.insert_resource(input);
    toggle(&mut app.world);
    assert_eq!(get(&app.world), Run::Paused, "the menu button pauses");
    update(&mut app.world);
    assert!(is_open(&app.world), "and the menu comes up");

    let mut input = InputState::default();
    input.keyboard.press(KeyCode::KeyO);
    app.world.insert_resource(input);
    toggle(&mut app.world);
    assert_eq!(get(&app.world), Run::Playing, "and the same press resumes");
}

#[test]
fn the_menu_button_closes_a_screen_opened_from_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    let credits = button_for(&app, Item::Credits);
    click(&mut app.world, credits);
    assert!(crate::game::credits::is_open(&app.world));

    let mut input = InputState::default();
    input.keyboard.press(KeyCode::KeyO);
    app.world.insert_resource(input);
    toggle(&mut app.world);

    assert!(
        !crate::game::credits::is_open(&app.world),
        "the button backs out of the credits"
    );
    update(&mut app.world);
    assert!(is_open(&app.world), "and lands back on the menu");
}

/// The menu is a thing standing in the world, not a label on the player's face:
/// it holds the place it was summoned to while the player looks around.
#[test]
fn an_open_menu_holds_its_place_as_the_head_turns() {
    let mut app = menu_app();
    update(&mut app.world);
    let root = app.world.resource::<MainMenu>().root.expect("a panel");
    let placed = *app.world.get::<Transform>(root).expect("the panel");

    // The player looks somewhere else and steps aside.
    let camera = camera_of(&mut app.world);
    *app.world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: Vec3::new(1.1, 1.5, 0.4),
        rotation: Quat::from_rotation_y(-1.0),
        ..Default::default()
    };
    update(&mut app.world);

    let after = *app.world.get::<Transform>(root).expect("the panel");
    assert_eq!(
        (after.translation, after.rotation),
        (placed.translation, placed.rotation),
        "the menu is fixed in the world, not carried along by the head"
    );
}

/// Only something that moves the player out from under the panel — a recentred
/// play space, or the desktop stand-in's reset key — puts it back in front.
#[test]
fn a_reset_puts_the_open_menu_back_in_front() {
    let mut app = menu_app();
    update(&mut app.world);
    let root = app.world.resource::<MainMenu>().root.expect("a panel");
    *app.world.get_mut::<Transform>(root).expect("the panel") = Transform {
        translation: Vec3::new(3.0, 1.0, 2.0),
        rotation: Quat::from_rotation_y(1.0),
        ..Default::default()
    };

    replace_in_front(&mut app.world);

    let placed = *app.world.get::<Transform>(root).expect("the panel");
    assert!(
        (placed.translation - Vec3::new(0.0, 1.5, -1.4)).length() < 1e-3,
        "the menu is back in front of the camera at {:?}",
        placed.translation
    );
}
