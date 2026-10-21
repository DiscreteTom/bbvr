//! The main menu: the entries it offers, what each one does, and that *continue*
//! is only there to be used once there is a run to resume.

use super::*;
use crate::game::components::{Aim, CubePose, Game, Views};
use crate::game::flow::get;
use crate::game::i18n::Key;
use crate::game::panel::{DISTANCE, HEIGHT};
use crate::sim::options::Language;
use crate::sim::{RunSave, Sim};
use draclyn::ecs::prelude::{QueryState, World};
use draclyn::{
    App, Camera, ChildOf, I18nModule, InputModule, InputState, KeyCode, Modulate, Quat,
    SceneModule, UiEvents, UiModule, UiPointers, Vec3, XrOrigin, XrPose,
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
    app.world.insert_resource(panel::Interface::default());
    app.world.insert_resource(Run::default());
    app.world
        .insert_resource(crate::game::settings::Settings::default());
    app.world
        .insert_resource(crate::game::settings::SettingsPanel::default());
    app.world
        .insert_resource(crate::game::help::Help::default());
    app.world
        .insert_resource(crate::game::credits::Credits::default());
    app.world
        .insert_resource(crate::game::leaderboard::Leaderboard::default());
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

/// A run saved a few rounds in: the run a menu with something to continue is
/// offering, and the one a test picks back up.
fn saved_run(round: u32, score: u64, magazine: u32) -> RunSave {
    let mut sim = Sim::new(3);
    sim.round = round;
    sim.score = score;
    sim.magazine = magazine;
    sim.save()
}

fn a_saved_run() -> RunSave {
    saved_run(4, 700, 3)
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

/// The panel standing in the world, whichever screen of the interface it is:
/// there is never more than one, so this is whichever one took the last one's
/// place.
fn standing_panel(world: &mut World) -> Entity {
    let mut panels = QueryState::<(Entity, &UiPresenter)>::new(world);
    panels
        .iter(world)
        .map(|(entity, _)| entity)
        .next()
        .expect("a panel stands in the world")
}

/// A menu app whose camera hangs under the play-space rig, the way a headset has
/// it: the rig is what carries the player, so moving the room after a recentre
/// moves the player out from under a world-fixed panel through it. The camera's
/// own transform is the head's pose in the play space, exactly where the engine
/// leaves it.
fn rigged_menu_app() -> App {
    let mut app = menu_app();
    let camera = camera_of(&mut app.world);
    let origin = app
        .world
        .spawn((XrOrigin::default(), Transform::default()))
        .id();
    app.world.entity_mut(camera).insert(ChildOf(origin));
    let anchor = app.world.spawn(Transform::default()).id();
    let face = || crate::game::spawn::FaceParts {
        glass: anchor,
        frame: Vec::new(),
        ribs: Vec::new(),
    };
    app.world.insert_resource(crate::game::components::RigRefs {
        origin,
        camera,
        gun: anchor,
        aim_line: Vec::new(),
        barrel: anchor,
        cube: crate::game::spawn::CubeParts {
            root: anchor,
            faces: [face(), face(), face(), face(), face(), face()],
        },
        cage: crate::game::physics::RoomCage { faces: [anchor; 6] },
        light: anchor,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    });
    app.world
        .insert_resource(crate::game::components::RoomMotion::default());
    app
}

/// Where the player's eye really is, in the world the panels stand in: the rig
/// the room wears, applied to the camera's own play-space pose.
fn eye_in_world(world: &World) -> (Vec3, Quat) {
    let refs = world.resource::<crate::game::components::RigRefs>().clone();
    let rig = *world.get::<Transform>(refs.origin).expect("the rig");
    let head = *world.get::<Transform>(refs.camera).expect("the camera");
    (
        rig.translation + rig.rotation * head.translation,
        rig.rotation * head.rotation,
    )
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
fn the_menu_offers_start_game_and_the_six_that_follow_it_with_nothing_to_continue() {
    let mut app = menu_app();

    update(&mut app.world);

    let panel = app.world.resource::<MainMenu>();
    assert!(panel.is_open());
    let items: Vec<Item> = panel.items.iter().map(|(_, item)| *item).collect();
    assert_eq!(
        items,
        vec![
            Item::Start,
            Item::Help,
            Item::Leaderboard,
            Item::Settings,
            Item::Credits,
            Item::Quit,
        ],
        "a game with no run behind it opens on *start new game*"
    );
}

#[test]
fn the_menu_says_continue_first_once_there_is_a_run_to_pick_back_up() {
    let mut app = menu_app();
    app.world.resource_mut::<Meta>().run = Some(a_saved_run());

    update(&mut app.world);

    let items: Vec<Item> = app
        .world
        .resource::<MainMenu>()
        .items
        .iter()
        .map(|(_, item)| *item)
        .collect();
    assert_eq!(
        items,
        vec![
            Item::Continue,
            Item::Start,
            Item::Help,
            Item::Leaderboard,
            Item::Settings,
            Item::Credits,
            Item::Quit,
        ],
        "the run comes before the run to be started"
    );
}

/// A save that has arrived while the menu is standing — the entry it puts on
/// the menu brings it up where it stands rather than leaving it a row short.
#[test]
fn a_save_that_arrives_while_the_menu_is_up_puts_continue_on_it() {
    let mut app = menu_app();
    update(&mut app.world);
    assert!(!app
        .world
        .resource::<MainMenu>()
        .items
        .iter()
        .any(|(_, item)| *item == Item::Continue));
    let standing = standing_panel(&mut app.world);
    let placed = *app.world.get::<Transform>(standing).expect("the panel");

    app.world.resource_mut::<Meta>().run = Some(a_saved_run());
    update(&mut app.world);

    let items: Vec<Item> = app
        .world
        .resource::<MainMenu>()
        .items
        .iter()
        .map(|(_, item)| *item)
        .collect();
    assert_eq!(
        items.first(),
        Some(&Item::Continue),
        "the run is offered: {items:?}"
    );
    let panel = standing_panel(&mut app.world);
    assert_eq!(
        *app.world.get::<Transform>(panel).expect("the panel"),
        placed,
        "and the menu is put up again where it stood, not in front of the player"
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

/// Starting a run does not blink the menu out of the frame: the run starts
/// first, and the menu is left standing to be faded out of it, wearing the part
/// of the frame the run has not taken (see [`crate::game::fade`]).
#[test]
fn starting_a_run_leaves_the_menu_standing_to_fade_out_of_it() {
    let mut app = menu_app();
    let fade = crate::game::fade::Fade::settled(&app.world);
    app.world.insert_resource(fade);
    update(&mut app.world);
    let menu = app
        .world
        .resource::<MainMenu>()
        .root
        .expect("the menu is up");
    let start = button_for(&app, Item::Start);

    click(&mut app.world, start);

    assert_eq!(get(&app.world), Run::Playing, "the run starts");
    assert!(!is_open(&app.world), "and the menu is out of the interface");
    assert!(
        app.world.get_entity(menu).is_ok(),
        "but it is still standing there, to be faded out of the run's frame"
    );

    // One frame of the fade, and the menu is on its way out with the run still
    // nowhere: the two are never drawn together (see [`crate::game::fade`]).
    crate::game::fade::update(&mut app.world, 1.0 / 90.0);
    let menu_share = crate::game::fade::panel_alpha(&app.world);
    assert!(
        menu_share > 0.0 && menu_share < 1.0,
        "the menu is fading out of the frame: {menu_share}"
    );
    assert_eq!(
        app.world.get::<Modulate>(menu),
        Some(&Modulate::alpha(menu_share)),
        "and it is drawn at the share of the frame it has left"
    );
    assert_eq!(
        crate::game::fade::run_alpha(&app.world),
        0.0,
        "with the run not drawn beside it while it goes"
    );
}

/// The run the last session left is picked back up: its own numbers, its own
/// room, and the round it stopped at.
#[test]
fn continue_at_the_title_picks_the_saved_run_back_up() {
    let mut app = menu_app();
    let saved = saved_run(4, 700, 3);
    app.world.resource_mut::<Meta>().run = Some(saved.clone());
    update(&mut app.world);
    let continue_button = button_for(&app, Item::Continue);

    click(&mut app.world, continue_button);

    assert_eq!(
        get(&app.world),
        Run::Playing,
        "the saved run is being played"
    );
    assert!(!is_open(&app.world), "and the menu goes");
    let game = app.world.resource::<Game>();
    assert_eq!(game.0.round, 4, "the round it was saved on");
    assert_eq!(game.0.score, 700);
    assert_eq!(game.0.magazine, 3, "with the balls that were in the gun");
    assert_eq!(
        game.0.field.entries(),
        Sim::restore(&saved, crate::sim::BallType::Standard)
            .field
            .entries(),
        "and the room it was saved with"
    );
}

/// With nothing to continue, the menu simply has no *continue* on it: there is
/// no run to pick up and no run held under a pause.
#[test]
fn there_is_no_continue_on_a_menu_with_nothing_behind_it() {
    let mut app = menu_app();
    update(&mut app.world);

    assert!(
        !app.world
            .resource::<MainMenu>()
            .items
            .iter()
            .any(|(_, item)| *item == Item::Continue),
        "nothing is offered"
    );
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
fn help_opens_in_place_of_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    let help = button_for(&app, Item::Help);

    click(&mut app.world, help);

    assert!(
        crate::game::help::is_open(&app.world),
        "the help panel is up"
    );
    assert!(
        !is_open(&app.world),
        "and it is drawn instead of the menu, not over it"
    );
}

#[test]
fn closing_help_puts_the_menu_back() {
    let mut app = menu_app();
    update(&mut app.world);
    let help = button_for(&app, Item::Help);
    click(&mut app.world, help);

    crate::game::help::close(&mut app.world);
    update(&mut app.world);

    assert!(
        is_open(&app.world),
        "the menu comes back where help was opened from"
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
fn leaderboard_opens_in_place_of_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    let leaderboard = button_for(&app, Item::Leaderboard);

    click(&mut app.world, leaderboard);

    assert!(
        crate::game::leaderboard::is_open(&app.world),
        "the leaderboard panel is up"
    );
    assert!(
        !is_open(&app.world),
        "and it is drawn instead of the menu, not over it"
    );
}

#[test]
fn closing_the_leaderboard_puts_the_menu_back() {
    let mut app = menu_app();
    update(&mut app.world);
    let leaderboard = button_for(&app, Item::Leaderboard);
    click(&mut app.world, leaderboard);

    crate::game::leaderboard::close(&mut app.world);
    update(&mut app.world);

    assert!(
        is_open(&app.world),
        "the menu comes back where the leaderboard was opened from"
    );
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
    assert!(
        !is_open(&app.world),
        "and the menu stays down: a paused run has the pause menu over it \
         instead (see [`crate::game::pause`])"
    );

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

#[test]
fn the_menu_button_closes_help_back_to_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    let help = button_for(&app, Item::Help);
    click(&mut app.world, help);
    assert!(crate::game::help::is_open(&app.world));

    let mut input = InputState::default();
    input.keyboard.press(KeyCode::KeyO);
    app.world.insert_resource(input);
    toggle(&mut app.world);

    assert!(
        !crate::game::help::is_open(&app.world),
        "the menu button backs out of help"
    );
    update(&mut app.world);
    assert!(is_open(&app.world), "and lands back on the menu");
}

#[test]
fn the_menu_button_closes_the_leaderboard_back_to_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    let leaderboard = button_for(&app, Item::Leaderboard);
    click(&mut app.world, leaderboard);
    assert!(crate::game::leaderboard::is_open(&app.world));

    let mut input = InputState::default();
    input.keyboard.press(KeyCode::KeyO);
    app.world.insert_resource(input);
    toggle(&mut app.world);

    assert!(
        !crate::game::leaderboard::is_open(&app.world),
        "the button backs out of the leaderboard"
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

/// The menu and the screens opened from it are one interface standing in one
/// place: opening the credits, and coming back, never moves the panel the
/// player is reading, however far they have since turned or walked.
#[test]
fn switching_screens_leaves_the_interface_where_it_stands() {
    let mut app = menu_app();
    update(&mut app.world);
    let menu = app.world.resource::<MainMenu>().root.expect("a panel");
    let standing = *app.world.get::<Transform>(menu).expect("the panel");

    // The player turns away and steps aside while the menu is up: the menu
    // holds its place, and the credits are to stand in exactly that place.
    let camera = camera_of(&mut app.world);
    *app.world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: Vec3::new(0.8, 1.5, 0.5),
        rotation: Quat::from_rotation_y(-1.2),
        ..Default::default()
    };

    let credits = button_for(&app, Item::Credits);
    click(&mut app.world, credits);
    assert!(
        crate::game::credits::is_open(&app.world),
        "the credits took the menu's place"
    );
    let panel = standing_panel(&mut app.world);
    assert_eq!(
        *app.world.get::<Transform>(panel).expect("the panel"),
        standing,
        "the credits stand where the menu stood instead of jumping in front of the player"
    );

    // And the way back leaves the interface there too.
    crate::game::credits::close(&mut app.world);
    update(&mut app.world);
    let menu = app.world.resource::<MainMenu>().root.expect("the panel");
    assert_eq!(
        *app.world.get::<Transform>(menu).expect("the panel"),
        standing,
        "and the menu comes back to the very same place"
    );
}

/// A run being played has no panel over it and lets the interface's place go, so
/// coming back to the title summons the menu in front of the player again rather
/// than leaving it where the last panel stood. This is where leaving a run from
/// the pause menu lands.
#[test]
fn the_menu_comes_back_in_front_of_the_player_after_a_run() {
    let mut app = menu_app();
    update(&mut app.world);
    let menu = app.world.resource::<MainMenu>().root.expect("a panel");
    let at_the_title = *app.world.get::<Transform>(menu).expect("the panel");

    // A run starts, and is left from somewhere else entirely: the player has
    // walked aside and turned around since the title's own menu was put up.
    flow::set(&mut app.world, Run::Playing);
    update(&mut app.world);
    assert!(!is_open(&app.world), "the run takes the interface down");
    let camera = camera_of(&mut app.world);
    let head = Transform {
        translation: Vec3::new(-0.9, 1.45, 0.6),
        rotation: Quat::from_rotation_y(1.1),
        ..Default::default()
    };
    *app.world.get_mut::<Transform>(camera).expect("the camera") = head;
    flow::set(&mut app.world, Run::Title);
    update(&mut app.world);

    let menu = app.world.resource::<MainMenu>().root.expect("the panel");
    let placed = *app.world.get::<Transform>(menu).expect("the panel");
    let ahead = head.translation + head.rotation * Vec3::new(0.0, HEIGHT, -DISTANCE);
    assert!(
        (placed.translation - ahead).length() < 1e-3,
        "the title puts the menu in front of the player: {:?} vs {ahead:?}",
        placed.translation
    );
    assert!(
        (placed.translation - at_the_title.translation).length() > 0.5,
        "and not back where the title's own menu was left"
    );
}

/// The menu is a wall the player reads, not a label on their face, so it stands
/// **level with the ground**: a look up or down, or a head cocked over, never
/// leaves it hanging crooked. The room's own turn stays in, because that is the
/// ground the player is standing on rather than a tilt of their head.
#[test]
fn the_menu_stands_level_with_the_ground_however_the_head_is_held() {
    let mut app = rigged_menu_app();
    // A room the player has tipped back and turned: it is the ground the panel
    // has to be level with, so nothing about the room's own turn is dropped.
    app.world.resource_mut::<CubePose>().rotation =
        Quat::from_rotation_y(0.8) * Quat::from_rotation_x(0.5);
    let camera = camera_of(&mut app.world);
    // The player's head, tipped back, rolled over, and turned.
    let head = Transform {
        translation: Vec3::new(0.2, 1.55, -0.1),
        rotation: Quat::from_rotation_y(0.9)
            * Quat::from_rotation_x(-0.6)
            * Quat::from_rotation_z(0.35),
        ..Default::default()
    };
    *app.world.get_mut::<Transform>(camera).expect("the camera") = head;
    crate::game::cube::update(&mut app.world);
    update(&mut app.world);

    let root = app.world.resource::<MainMenu>().root.expect("a panel");
    let placed = *app.world.get::<Transform>(root).expect("the panel");
    // The ground, in the world the panel stands in: the rig the room wears.
    let (_, rig) = app.world.resource::<CubePose>().rig();
    let up = placed.rotation * Vec3::Y;
    assert!(
        up.dot(rig * Vec3::Y) > 0.9999,
        "the panel's up is the ground's up, not the head's: {up:?} against {:?}",
        rig * Vec3::Y
    );
    // And it faces the way the player is turned about the vertical, with the
    // head's own pitch and roll dropped with it.
    let facing = rig * Quat::from_rotation_y(crate::game::cube::yaw_of(head.rotation));
    let ahead = placed.rotation * Vec3::NEG_Z;
    assert!(
        ahead.dot(facing * Vec3::NEG_Z) > 0.9999,
        "the panel faces the player's own level facing: {ahead:?} against {:?}",
        facing * Vec3::NEG_Z
    );
    // The head has to be tilted for any of this to say anything.
    assert!(
        (head.rotation * Vec3::Y).dot(rig * Vec3::Y).abs() < 0.9,
        "the test's head is not tilted enough to tell the two apart"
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
    let ahead = Vec3::new(0.0, 1.6 + HEIGHT, -DISTANCE);
    assert!(
        (placed.translation - ahead).length() < 1e-3,
        "the menu is back in front of the camera at {:?}",
        placed.translation
    );
}

/// A recentre puts the menu in front of where the player *ends up*, not in front
/// of the stale rig an earlier system left behind.
///
/// The play space recentring moves the player, so the room — and the rig that
/// carries the player around it — is re-placed in the very same frame. The menu
/// is a thing standing in the world, so putting it back in front has to read the
/// rig the room has just been given; a rig left a frame stale places the menu a
/// play space's worth of offset away, which reads as the offset applied twice.
#[test]
fn a_recentre_puts_the_open_menu_in_front_of_where_the_player_ends_up() {
    let mut app = rigged_menu_app();
    let camera = camera_of(&mut app.world);
    // A frame at the title, standing at the play space's origin: the room is
    // placed, the rig wears it, and the menu opens in front of the eye.
    *app.world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: Vec3::new(0.0, 1.6, 0.0),
        ..Default::default()
    };
    crate::game::cube::update(&mut app.world);
    update(&mut app.world);
    let root = app.world.resource::<MainMenu>().root.expect("a panel");

    // The headset recentred: the runtime hands back the player's pose in the new
    // play space, and the camera's own transform follows it.
    let head = XrPose {
        translation: Vec3::new(0.9, 1.45, -0.8),
        rotation: Quat::from_rotation_y(0.8),
    };
    *app.world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: head.translation,
        rotation: head.rotation,
        ..Default::default()
    };
    app.world
        .insert_resource(crate::game::recenter::test_support::recentred_play_space(
            Some(head),
        ));

    // The recentre frame, then the frame the room settles on.
    crate::game::cube::update(&mut app.world);
    crate::game::recenter::follow(&mut app.world);
    crate::game::cube::update(&mut app.world);

    let (eye, turned) = eye_in_world(&app.world);
    let ahead = eye + turned * Vec3::new(0.0, HEIGHT, -DISTANCE);
    let placed = *app.world.get::<Transform>(root).expect("the panel");
    assert!(
        (placed.translation - ahead).length() < 1e-3,
        "the menu sits in front of the settled eye: {:?} vs {ahead:?}",
        placed.translation
    );
}

/// The app opens in front of the player it opened *for*: the menu is summoned
/// on the frame the game starts, when a session has not reported a head yet, and
/// the game's own opening brings it to the player once one arrives — the same
/// place the system button's long press would leave it.
#[test]
fn the_game_opens_with_the_menu_in_front_of_the_player() {
    let mut app = rigged_menu_app();
    app.world
        .insert_resource(crate::game::recenter::Opening::default());
    // The first frame: the menu is the interface before the session has a head
    // to be summoned in front of, so it is put up against the vantage the app
    // starts with.
    update(&mut app.world);
    let root = app.world.resource::<MainMenu>().root.expect("a panel");

    // The session comes up with the player off the play space's own base, turned
    // away from it, and the engine leaves the camera at the pose it reports.
    let head = XrPose {
        translation: Vec3::new(1.1, 1.5, 0.7),
        rotation: Quat::from_rotation_y(2.2),
    };
    let camera = camera_of(&mut app.world);
    *app.world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: head.translation,
        rotation: head.rotation,
        ..Default::default()
    };
    app.world
        .insert_resource(crate::game::recenter::test_support::tracking(Some(head)));

    crate::game::cube::update(&mut app.world);
    crate::game::recenter::settle_in(&mut app.world);

    let (eye, turned) = eye_in_world(&app.world);
    let ahead = eye + turned * Vec3::new(0.0, HEIGHT, -DISTANCE);
    let placed = *app.world.get::<Transform>(root).expect("the panel");
    assert!(
        (placed.translation - ahead).length() < 1e-3,
        "the menu is in front of the player who launched the app: {:?} vs {ahead:?}",
        placed.translation
    );
    assert!(
        app.world.resource::<crate::game::recenter::Opening>().0,
        "and the game has opened on them"
    );
}
