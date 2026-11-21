//! The pause menu: that it is what stands over a stopped run rather than the
//! main menu, what its two entries do, and where it stands.

use super::*;
use crate::game::components::{Aim, CubePose};
use crate::game::flow::get;
use crate::game::i18n::Key;
use crate::game::menu;
use crate::game::panel::{DISTANCE, HEIGHT, METERS};
use crate::sim::options::Language;
use draclyn::ecs::prelude::QueryState;
use draclyn::{
    App, Camera, I18nKey, I18nModule, InputModule, Quat, SceneModule, UiModule, UiTarget, Vec3,
    XrControllerButton, XrControllerInput, XrFrame, XrHand, XrRuntime, XrSessionState, XrTracker,
};

/// A world with a camera and everything the pause menu reads, and nothing that
/// draws a frame: enough to put the panel up and press its buttons.
fn pause_app() -> App {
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
    app.world.insert_resource(Pause::default());
    app.world.insert_resource(menu::MainMenu::default());
    let fade = crate::game::fade::Fade::settled(&app.world);
    app.world.insert_resource(fade);
    app.world
        .insert_resource(crate::game::leaderboard::Leaderboard::default());
    app.world
        .insert_resource(crate::game::settings::SettingsPanel::default());
    app.world
        .insert_resource(crate::game::credits::Credits::default());
    app.world.insert_resource(panel::Interface::default());
    app.world.insert_resource(Run::default());
    app.world
        .insert_resource(crate::game::meta::Meta::default());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(CubePose::default());
    app
}

fn click(world: &mut World, entity: Entity) {
    crate::game::block_ui::press_for_test(world, entity);
    update(world);
}

/// The left controller's menu button, pressed this frame.
fn press_the_menu_button(world: &mut World) {
    let mut input = XrControllerInput::default();
    input.buttons.insert(XrControllerButton::Menu, true);
    let mut frame = XrFrame::default();
    frame
        .controller_input
        .insert(XrTracker::Hand(XrHand::Left), input);
    let mut runtime = XrRuntime::default();
    runtime.state = XrSessionState::Focused;
    runtime.frame = Some(frame);
    world.insert_resource(runtime);
    menu::toggle(world);
}

/// Every word the panel itself wears, in no particular order.
///
/// It is the panel's own subtree that is walked rather than every text in the
/// world: the engine's own furniture — the frame meter's label, which every app
/// with a UI carries — is not one of the panel's words.
fn words(world: &World, root: Entity) -> Vec<String> {
    let mut worn = Vec::new();
    let mut pending = vec![root];
    while let Some(entity) = pending.pop() {
        if let Some(text) = world.get::<draclyn::UiText>(entity) {
            worn.push(text.content.clone());
        }
        if let Some(children) = world.get::<draclyn::Children>(entity) {
            pending.extend(children.iter().copied());
        }
    }
    worn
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

/// The run is stopped by the menu button, and what comes up over it is the pause
/// menu — two words, and not the main menu's six entries.
#[test]
fn the_menu_button_stops_the_run_under_a_pause_menu() {
    let mut app = pause_app();
    flow::set(&mut app.world, Run::Playing);

    press_the_menu_button(&mut app.world);
    update(&mut app.world);

    assert_eq!(get(&app.world), Run::Paused, "the run is held");
    assert!(is_open(&app.world), "and the pause menu is up over it");
    assert!(
        !menu::is_open(&app.world),
        "the main menu is not: a pause is not the title screen"
    );
    let root = app.world.resource::<Pause>().root.expect("the panel");
    let resume = app.world.resource::<Pause>().resume.expect("continue");
    let menu = app.world.resource::<Pause>().menu.expect("main menu");
    assert!(
        app.world
            .get::<crate::game::block_ui::BlockButton>(resume)
            .is_some()
            && app
                .world
                .get::<crate::game::block_ui::BlockButton>(menu)
                .is_some(),
        "both pause actions are one-hit-point cubes"
    );
    let resume_at = *app.world.get::<Transform>(resume).expect("continue cube");
    let menu_at = *app.world.get::<Transform>(menu).expect("main-menu cube");
    assert!(
        resume_at.translation.x < menu_at.translation.x
            && (resume_at.translation.y - menu_at.translation.y).abs() < 1e-6,
        "the two choices stand in one horizontal row: {resume_at:?}, {menu_at:?}"
    );
    assert_eq!(
        app.world
            .get::<draclyn::Mesh3D>(resume)
            .expect("continue cube")
            .color,
        crate::game::tuning::UI_POSITIVE_COLOR
    );
    assert_eq!(
        app.world
            .get::<draclyn::Mesh3D>(menu)
            .expect("main-menu cube")
            .color,
        crate::game::tuning::UI_NAVIGATION_COLOR
    );
    let worn = words(&app.world, root);
    assert!(
        worn.contains(&Key::Paused.tr(Language::En).into_owned())
            && worn.contains(&Key::Continue.tr(Language::En).into_owned())
            && worn.contains(&Key::BackToMenu.tr(Language::En).into_owned()),
        "the panel says what it is and offers the two ways out: {worn:?}"
    );
    assert_eq!(worn.len(), 3, "and says nothing else: {worn:?}");
}

/// The same button puts the run back: a pause is closed the way it was opened.
#[test]
fn the_menu_button_resumes_the_run_the_panel_is_holding() {
    let mut app = pause_app();
    flow::set(&mut app.world, Run::Playing);
    press_the_menu_button(&mut app.world);
    update(&mut app.world);

    press_the_menu_button(&mut app.world);
    update(&mut app.world);

    assert_eq!(get(&app.world), Run::Playing, "the run is played again");
    assert!(!is_open(&app.world), "and the panel is down");
}

/// *Continue* puts the run back in the player's hands exactly where it stopped:
/// the phase moves, and the pause menu is stood down.
#[test]
fn continue_puts_the_run_back_in_the_player_s_hands() {
    let mut app = pause_app();
    flow::set(&mut app.world, Run::Playing);
    press_the_menu_button(&mut app.world);
    update(&mut app.world);
    let panel = app.world.resource::<Pause>().root.expect("the panel");
    let resume = app.world.resource::<Pause>().resume.expect("the entry");

    click(&mut app.world, resume);

    assert_eq!(
        get(&app.world),
        Run::Playing,
        "the run is being played again"
    );
    assert!(!is_open(&app.world), "and the pause menu is out of the way");
    assert!(
        app.world.get_entity(panel).is_ok(),
        "but it is left standing to fade out of the run rather than blinking \
         off it (see [`crate::game::fade`])"
    );
}

/// *Main menu* leaves the run and goes back to the title, where the menu offers
/// it again as the run that was written down.
#[test]
fn main_menu_leaves_the_run_and_goes_back_to_the_title() {
    let mut app = pause_app();
    let saved = {
        let mut sim = crate::sim::Sim::new(3);
        sim.round = 4;
        sim.score = 700;
        sim.save()
    };
    app.world.resource_mut::<crate::game::meta::Meta>().runs
        [crate::sim::GameMode::Arcade.index()] = Some(saved);
    flow::set(&mut app.world, Run::Playing);
    press_the_menu_button(&mut app.world);
    update(&mut app.world);
    let out = app.world.resource::<Pause>().menu.expect("the entry");

    click(&mut app.world, out);

    assert_eq!(get(&app.world), Run::Title, "the game is back at the title");
    assert!(!is_open(&app.world), "and the pause menu is gone");

    menu::update(&mut app.world);
    assert!(
        menu::is_open(&app.world),
        "the title's own menu is what stands in its place"
    );
}

#[test]
fn the_title_does_not_reuse_the_pause_menu_pose_after_leaving_the_container() {
    let mut app = pause_app();
    flow::set(&mut app.world, Run::Playing);
    let camera = {
        let mut cameras = QueryState::<(Entity, &Camera)>::new(&mut app.world);
        cameras
            .iter(&app.world)
            .map(|(entity, _)| entity)
            .next()
            .expect("the app has a camera")
    };
    *app.world.get_mut::<Transform>(camera).expect("the camera") = Transform {
        translation: Vec3::new(-0.8, 1.5, 0.5),
        rotation: Quat::from_rotation_y(0.9),
        ..Default::default()
    };
    press_the_menu_button(&mut app.world);
    update(&mut app.world);
    let pause_at = *app
        .world
        .get::<Transform>(app.world.resource::<Pause>().root.expect("the pause panel"))
        .expect("the pause pose");

    let head = Transform {
        translation: Vec3::new(0.7, 1.6, -0.4),
        rotation: Quat::from_rotation_y(-1.1),
        ..Default::default()
    };
    *app.world.get_mut::<Transform>(camera).expect("the camera") = head;
    let out = app.world.resource::<Pause>().menu.expect("the entry");
    click(&mut app.world, out);
    menu::update(&mut app.world);

    let title = {
        let mut panels = QueryState::<(
            Entity,
            &crate::game::components::PanelRoot,
            Option<&UiPresenter>,
            Option<&draclyn::ecs::prelude::ChildOf>,
            &Transform,
        )>::new(&mut app.world);
        panels
            .iter(&app.world)
            .find_map(|(_, _, presenter, parent, placed)| {
                (presenter.is_none() && parent.is_none()).then_some(*placed)
            })
            .expect("the title menu stands in the world")
    };
    let ahead = head.translation + head.rotation * Vec3::new(0.0, HEIGHT, -DISTANCE);
    assert!(
        (title.translation - ahead).length() < 1e-3,
        "the title is summoned again in front of the player: {:?} vs {ahead:?}",
        title.translation
    );
    assert!(
        (title.translation - pause_at.translation).length() > 0.5,
        "the title does not inherit the pause menu's gameplay-container pose"
    );
}

/// The pause menu is summoned in front of the player, not where the title's menu
/// was left: a run being played lets the interface's place go.
#[test]
fn the_pause_menu_is_summoned_in_front_of_the_player() {
    let mut app = pause_app();
    // The title's menu is put up where the player is standing now.
    menu::update(&mut app.world);
    let title_panel = standing_panel(&mut app.world);
    let at_the_title = *app.world.get::<Transform>(title_panel).expect("the panel");

    // A run starts, and is paused from somewhere else entirely: the player has
    // walked aside and turned around since the title's own menu was put up.
    flow::set(&mut app.world, Run::Playing);
    let camera = {
        let mut cameras = QueryState::<(Entity, &Camera)>::new(&mut app.world);
        cameras
            .iter(&app.world)
            .map(|(entity, _)| entity)
            .next()
            .expect("the app has a camera")
    };
    let head = Transform {
        translation: Vec3::new(-0.9, 1.45, 0.6),
        rotation: Quat::from_rotation_y(1.1),
        ..Default::default()
    };
    *app.world.get_mut::<Transform>(camera).expect("the camera") = head;

    press_the_menu_button(&mut app.world);
    update(&mut app.world);

    let root = app.world.resource::<Pause>().root.expect("the panel");
    let placed = *app.world.get::<Transform>(root).expect("the panel");
    let ahead = head.translation + head.rotation * Vec3::new(0.0, HEIGHT, -DISTANCE);
    assert!(
        (placed.translation - ahead).length() < 1e-3,
        "the pause puts the panel in front of the player: {:?} vs {ahead:?}",
        placed.translation
    );
    assert!(
        (placed.translation - at_the_title.translation).length() > 0.5,
        "and not back where the title's own menu was left"
    );
}

/// The panel is small on purpose: it stands over the container the player stopped,
/// and a panel of the game's full size would cover it. What it is drawn at is a
/// little under half of the screens that are read *instead of* the game.
#[test]
fn the_panel_is_small_enough_to_stand_over_the_container() {
    let mut app = pause_app();
    flow::set(&mut app.world, Run::Playing);
    press_the_menu_button(&mut app.world);
    update(&mut app.world);

    let root = app.world.resource::<Pause>().root.expect("the panel");
    let presenter = *app.world.get::<UiPresenter>(root).expect("a presenter");
    assert_eq!(
        presenter.target,
        UiTarget::panel(CANVAS, PAUSE_METERS),
        "the panel is presented at the pause menu's own size"
    );
    // What it is drawn at is what decides whether the container is read around it: a
    // little under half of the screens that are read *instead of* the game.
    let drawn_at = presenter.target.size_meters().expect("a world panel");
    assert!(
        drawn_at.x < METERS.x * 0.5 && drawn_at.y < METERS.y * 0.4,
        "so the container is read around and below it: {drawn_at:?}"
    );
}

/// The panel and the phase are one thing: a pause menu is up exactly while the
/// run is held, so nothing can leave it hanging over a run being played, or
/// leave a paused run with no way back to it.
#[test]
fn the_panel_is_up_exactly_while_the_run_is_held() {
    let mut app = pause_app();

    update(&mut app.world);
    assert!(!is_open(&app.world), "nothing to pause at the title");

    flow::set(&mut app.world, Run::Playing);
    update(&mut app.world);
    assert!(
        !is_open(&app.world),
        "and nothing to pause while it is played"
    );

    flow::set(&mut app.world, Run::Paused);
    update(&mut app.world);
    assert!(is_open(&app.world), "a held run has its panel");
    let standing = standing_panel(&mut app.world);

    // The same phase asked for again leaves the panel where it is rather than
    // building a second one.
    update(&mut app.world);
    assert_eq!(
        standing_panel(&mut app.world),
        standing,
        "the panel is not rebuilt every frame"
    );

    flow::set(&mut app.world, Run::Over);
    update(&mut app.world);
    assert!(
        !is_open(&app.world),
        "and the end of a run takes it down again"
    );
}
