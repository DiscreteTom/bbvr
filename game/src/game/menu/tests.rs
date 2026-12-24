//! The floating-cube menu's options, shot selection and saved-run affordance.

use super::*;
use crate::game::components::{
    ContainerMotion, CubePose, Game, PanelRoot, PreferredHand, RigRefs, Views,
};
use crate::game::controller_map::XrActions;
use crate::game::fade::{self, Fade};
use crate::game::flow::get;
use crate::game::i18n::Key;
use crate::game::menu::navigation::entry_key;
use crate::game::meta::Meta;
use crate::game::panel::DISTANCE;
use crate::game::tuning::{HOVER_TEXT_PULSE_PEAK, HOVER_TEXT_PULSE_PEAK_AT, HOVER_TEXT_PULSE_SECS};
use crate::sim::options::Language;
use crate::sim::GameMode;
use crate::sim::{BallType, RunSave, Sim};
use draclyn::ecs::prelude::{Children, QueryState, With};
use draclyn::{
    App, AudioStreamPlayer2D, Camera, ChildOf, Color, ComputedRect, Haptic, InputModule, Mesh3D,
    Modulate, Particles3D, Quat, SceneModule, Time, Transform, UiModule, UiNode, UiPresenter,
    UiText, Vec3, XrControllerButton, XrControllerInput, XrError, XrFrame, XrHand, XrInterface,
    XrRuntime, XrSessionState, XrTracker,
};

const BARREL_Z: f32 = 0.13;

fn menu_app() -> App {
    let mut app = App::new_frame_loop();
    app.add_module(SceneModule);
    app.add_module(UiModule);
    app.add_module(InputModule);
    app.add_module(draclyn::I18nModule::<Key, Language>::default());
    app.world.insert_resource(XrActions::default());
    let anchor = app.world.spawn(Transform::default()).id();
    let camera = app
        .world
        .spawn((
            Camera::default_3d(),
            Transform {
                translation: Vec3::new(0.0, 1.6, 0.0),
                ..Default::default()
            },
            ChildOf(anchor),
        ))
        .id();
    let gun = app
        .world
        .spawn(Transform {
            translation: Aim::default().muzzle,
            ..Default::default()
        })
        .id();
    let barrel = app
        .world
        .spawn((
            Transform {
                translation: Vec3::Z * BARREL_Z,
                ..Default::default()
            },
            crate::game::components::GunBarrel {
                rest: Vec3::Z * BARREL_Z,
                tip_z: -BARREL_Z,
            },
            ChildOf(gun),
        ))
        .id();
    let face = || crate::game::spawn::FaceParts {
        glass: anchor,
        frame: Vec::new(),
        ribs: Vec::new(),
    };
    app.world.insert_resource(RigRefs {
        origin: anchor,
        camera,
        gun,
        aim_line: Vec::new(),
        barrel,
        cube: crate::game::spawn::CubeParts {
            root: anchor,
            faces: [face(), face(), face(), face(), face(), face()],
        },
        cage: crate::game::physics::ContainerCage { faces: [anchor; 6] },
        light: anchor,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    });
    app.world.insert_resource(ContainerMotion::default());
    app.world.insert_resource(Time::default());
    app.world.insert_resource(crate::game::audio::Sfx::new());
    app.world.insert_resource(MainMenu::default());
    app.world.insert_resource(MenuShot::default());
    app.world.insert_resource(panel::Interface::default());
    app.world.insert_resource(Run::default());
    app.world
        .insert_resource(crate::game::settings::Settings::default());
    app.world
        .insert_resource(crate::game::settings::SettingsPanel::default());
    app.world
        .insert_resource(crate::game::help::Help::default());
    app.world
        .insert_resource(crate::game::gallery::Gallery::default());
    app.world
        .insert_resource(crate::game::credits::Credits::default());
    app.world
        .insert_resource(crate::game::leaderboard::Leaderboard::default());
    app.world
        .insert_resource(crate::game::meta::Meta::default());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: draclyn::Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });
    app.world.insert_resource(Game(Sim::new(1)));
    let highlight = crate::game::highlight::spawn(&mut app.world);
    app.world.insert_resource(highlight);
    app.world.insert_resource(Views::default());
    app.world
        .insert_resource(crate::game::balls::Balls::default());
    app
}

/// Place the rig as a container pose leaves it, with the head looking along the
/// player's forward axis for the panel-placement math.
fn place_rig_for_container(app: &mut App, container: Quat, head_yaw: f32) {
    let pose = CubePose {
        rotation: container,
        ..*app.world.resource::<CubePose>()
    };
    app.world.insert_resource(pose);
    let (translation, rotation) = pose.rig();
    let refs = app.world.resource::<RigRefs>().clone();
    *app.world
        .get_mut::<Transform>(refs.origin)
        .expect("the origin") = Transform {
        translation,
        rotation,
        ..Default::default()
    };
    *app.world
        .get_mut::<Transform>(refs.camera)
        .expect("the camera") = Transform {
        translation: Vec3::new(0.0, 1.6, 0.0),
        rotation: Quat::from_rotation_y(head_yaw),
        ..Default::default()
    };
    crate::game::cube::update(&mut app.world);
}

/// The title is player-authored content. Its surfaces must keep the same pose
/// relative to the origin-fixed key light across container turns and menu rebuilds.
#[test]
fn the_title_keeps_its_lighting_when_the_container_is_turned() {
    let mut app = menu_app();
    let origin = app.world.resource::<RigRefs>().origin;
    let light = crate::game::spawn::spawn_lighting(&mut app, origin);
    app.world.resource_mut::<RigRefs>().light = light;

    let title_pose_relative_to_player = |app: &mut App| {
        app.update();
        let title = app
            .world
            .resource::<MainMenu>()
            .title_blocks
            .first()
            .expect("the mode screen carries the BBVR title")
            .entity;
        let title_world = app
            .world
            .get::<draclyn::GlobalTransform>(title)
            .expect("the title block reaches the renderer")
            .matrix()
            .to_scale_rotation_translation()
            .1;
        let light_world = app
            .world
            .get::<draclyn::GlobalTransform>(light)
            .expect("the key light reaches the renderer")
            .matrix()
            .to_scale_rotation_translation()
            .1;
        let camera_world = app
            .world
            .get::<draclyn::GlobalTransform>(app.world.resource::<RigRefs>().camera)
            .expect("the camera reaches the renderer")
            .matrix()
            .to_scale_rotation_translation()
            .1;
        (
            title_world.inverse() * light_world,
            camera_world.inverse() * title_world,
        )
    };

    place_rig_for_container(&mut app, Quat::IDENTITY, -0.4);
    super::open(&mut app.world);
    let before = title_pose_relative_to_player(&mut app);

    // Starting a run lets the interface's old world place go. After the container is
    // worked, returning to the title rebuilds it against the current player.
    flow::set(&mut app.world, Run::Playing);
    super::close(&mut app.world);
    place_rig_for_container(
        &mut app,
        Quat::from_rotation_y(1.7) * Quat::from_rotation_x(-0.5),
        0.8,
    );
    flow::set(&mut app.world, Run::Title);
    super::open(&mut app.world);
    let after = title_pose_relative_to_player(&mut app);
    assert!(
        before.0.dot(after.0).abs() > 1.0 - 1e-5,
        "the title's light-space pose changed: {:?} -> {:?}",
        before.0,
        after.0
    );
    assert!(
        before.1.dot(after.1).abs() > 1.0 - 1e-5,
        "the title's view-space pose changed: {:?} -> {:?}",
        before.1,
        after.1
    );
}

/// A recorder standing in for the controllers while the menu fires.
#[derive(Clone, Default)]
struct Probe(std::sync::Arc<std::sync::Mutex<Vec<(XrHand, Haptic)>>>);

impl Probe {
    fn pulses(&self) -> Vec<(XrHand, Haptic)> {
        self.0.lock().unwrap().clone()
    }
}

struct Controllers(Probe);

impl XrInterface for Controllers {
    fn view_count(&self) -> u32 {
        2
    }

    fn render_target_size(&self) -> (u32, u32) {
        (1, 1)
    }

    fn is_running(&self) -> bool {
        true
    }

    fn process(&mut self) -> Result<(XrSessionState, Option<XrFrame>), XrError> {
        Ok((XrSessionState::Focused, None))
    }

    fn apply_haptic(&mut self, hand: XrHand, haptic: Haptic) -> Result<(), XrError> {
        self.0 .0.lock().unwrap().push((hand, haptic));
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), XrError> {
        Ok(())
    }
}

fn install_headset(app: &mut App) -> Probe {
    let probe = Probe::default();
    app.world
        .insert_resource(XrRuntime::new(Box::new(Controllers(probe.clone()))));
    probe
}

fn save(round: u32) -> RunSave {
    let mut sim = Sim::new(3);
    sim.round = round;
    sim.score = 700;
    sim.magazine = 3;
    sim.save()
}

fn cube(app: &App, item: Item) -> scene::MenuCube {
    app.world
        .resource::<MainMenu>()
        .items
        .iter()
        .find(|cube| cube.item == item)
        .cloned()
        .expect("the menu offers this entry")
}

fn label_text(world: &World, presenter: Entity) -> String {
    let children = world
        .get::<Children>(presenter)
        .expect("the presenter owns its label");
    children
        .iter()
        .find_map(|child| world.get::<UiText>(*child))
        .map(|text| text.content.clone())
        .expect("the presenter owns engine-rendered text")
}

fn label_style(world: &World, presenter: Entity) -> &UiText {
    let children = world
        .get::<Children>(presenter)
        .expect("the presenter owns its label");
    children
        .iter()
        .find_map(|child| world.get::<UiText>(*child))
        .expect("the presenter owns engine-rendered text")
}

fn aim_at(app: &mut App, item: Item) {
    let menu = app.world.resource::<MainMenu>();
    let root = menu.root.expect("an open menu");
    let cube = cube(app, item);
    let center = scene::cube_center(&app.world, root, &cube).expect("a placed cube");
    let logical_muzzle = Vec3::new(0.0, 1.6, 0.0);
    let refs = app.world.resource::<RigRefs>().clone();
    let gun = *app.world.get::<Transform>(refs.gun).expect("the gun");
    let barrel = *app.world.get::<Transform>(refs.barrel).expect("the barrel");
    let tip = barrel.translation + barrel.rotation * Vec3::NEG_Z * BARREL_Z;
    let mut rotation = gun.rotation;
    let mut direction = Vec3::NEG_Z;
    for _ in 0..3 {
        let visual = logical_muzzle + rotation * tip;
        direction = (center - visual).normalize();
        rotation = Quat::from_rotation_arc(Vec3::NEG_Z, direction);
    }
    *app.world.get_mut::<Transform>(refs.gun).expect("the gun") = Transform {
        translation: logical_muzzle,
        rotation,
        ..Default::default()
    };
    let mut aim = app.world.resource_mut::<Aim>();
    aim.muzzle = logical_muzzle;
    aim.head = logical_muzzle;
    aim.dir = direction;
    aim.armed = true;
}

fn press_trigger_on(app: &mut App, hand: XrHand) {
    let mut input = XrControllerInput::default();
    input.trigger = 1.0;
    let mut frame = XrFrame::default();
    frame.controller_input.insert(XrTracker::Hand(hand), input);
    if let Some(mut runtime) = app.world.get_resource_mut::<XrRuntime>() {
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
    } else {
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        app.world.insert_resource(runtime);
    }
}

fn press_trigger(app: &mut App) {
    press_trigger_on(app, XrHand::Right);
}

fn release_trigger(app: &mut App) {
    if let Some(mut runtime) = app.world.get_resource_mut::<XrRuntime>() {
        runtime.frame = None;
    }
}

fn press_menu_button(world: &mut draclyn::ecs::prelude::World) {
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
}

fn particles(world: &mut World) -> Vec<(Color, Vec3)> {
    let mut emitters = QueryState::<(&Particles3D, &Transform)>::new(world);
    emitters
        .iter(world)
        .map(|(particles, transform)| (particles.material.color, transform.translation))
        .collect()
}

fn tick(app: &mut App, dt: f32) {
    app.world.resource_mut::<Time>().delta_secs = dt;
    update(&mut app.world);
}

fn enter_mode(app: &mut App, mode: GameMode) {
    update(&mut app.world);
    select(
        &mut app.world,
        match mode {
            GameMode::Arcade => Item::Arcade,
            GameMode::Endless => Item::Endless,
        },
    );
    assert!(is_open(&app.world), "the mode menu is up");
}

/// Run the game's shared fade until the current screen is fully drawn.
fn finish_screen_switch(app: &mut App) {
    let frame = 1.0 / 90.0;
    let mut frames = 0;
    while fade::switching(&app.world) || fade::panel_alpha(&app.world) < 1.0 {
        fade::update(&mut app.world, frame);
        frames += 1;
        assert!(frames < 1000, "the screen switch finishes");
    }
}

#[test]
fn the_title_opens_a_menu_of_floating_cubes_with_engine_labels() {
    let mut app = menu_app();

    update(&mut app.world);

    assert!(is_open(&app.world));
    assert_eq!(get(&app.world), Run::Title);
    let menu = app.world.resource::<MainMenu>();
    assert!(
        app.world
            .get::<UiNode>(menu.root.expect("the menu root"))
            .is_some(),
        "the scene root also roots the world-panel label hierarchy"
    );
    assert_eq!(
        standing(&app.world),
        vec![
            Item::Tutorial,
            Item::Arcade,
            Item::Endless,
            Item::Gallery,
            Item::Settings,
            Item::Credits,
            Item::Quit,
        ]
    );
    for cube in &menu.items {
        let mesh = app
            .world
            .get::<Mesh3D>(cube.visual.entity)
            .expect("every option is a world cube");
        let mut low = Vec3::splat(f32::MAX);
        let mut high = Vec3::splat(f32::MIN);
        for vertex in &mesh.vertices {
            low = low.min(Vec3::from(vertex.position));
            high = high.max(Vec3::from(vertex.position));
        }
        assert!(
            ((high - low).max_element() - crate::game::tuning::block_size()).abs() < 1e-5,
            "the menu uses the run's block size"
        );
        assert!(
            cube.visual.hp.iter().all(|number| app
                .world
                .get::<Mesh3D>(*number)
                .is_some_and(|mesh| mesh.texture.is_some())),
            "the cube wears the run's `1` hit-point number on each axis"
        );
        assert!(
            app.world.get::<UiPresenter>(cube.visual.label).is_some(),
            "its words use the engine's text renderer"
        );
        assert_eq!(label_text(&app.world, cube.visual.label), {
            let key = entry_key(cube.item);
            crate::game::i18n::tr(&app.world, key)
        });
        assert_eq!(
            mesh.color,
            crate::game::block_ui::action_color(entry_key(cube.item)),
            "each action wears its semantic colour"
        );
    }
    let colours: Vec<Color> = menu
        .items
        .iter()
        .map(|cube| {
            app.world
                .get::<Mesh3D>(cube.visual.entity)
                .expect("a menu cube")
                .color
        })
        .collect();
    for (index, colour) in colours.iter().enumerate() {
        assert!(
            colours[index + 1..].iter().all(|other| other != colour),
            "different actions remain distinguishable: {colour:?}"
        );
    }
}

#[test]
fn tutorial_is_the_first_mode_selection_entry_and_starts_without_a_save() {
    let mut app = menu_app();
    update(&mut app.world);

    assert_eq!(standing(&app.world).first(), Some(&Item::Tutorial));
    select(&mut app.world, Item::Tutorial);

    assert!(crate::game::tutorial::is_active(&app.world));
    assert_eq!(get(&app.world), Run::Briefing);
    assert_eq!(app.world.resource::<Game>().0.magazine, 10);
    assert!(
        !app.world.resource::<Meta>().has_run(GameMode::Arcade)
            && !app.world.resource::<Meta>().has_run(GameMode::Endless),
        "starting a tutorial does not overwrite either mode's saved run"
    );
    assert!(!is_open(&app.world), "the cube menu makes way for the HUD");
}

#[test]
fn only_mode_selection_shows_the_block_built_bbvr_title() {
    let mut app = menu_app();
    update(&mut app.world);
    assert!(
        !app.world.resource::<MainMenu>().title_blocks.is_empty(),
        "the top-level menu carries the BBVR title"
    );
    assert!(
        app.world.resource::<MainMenu>().version.is_some(),
        "the build number belongs to the title screen"
    );

    enter_mode(&mut app, GameMode::Arcade);
    assert!(
        app.world.resource::<MainMenu>().title_blocks.is_empty(),
        "the arcade actions do not repeat the title"
    );
    assert!(
        app.world.resource::<MainMenu>().version.is_none(),
        "the arcade actions do not repeat the build number"
    );
    assert!(
        app.world.resource::<MainMenu>().hint.is_some(),
        "the trigger instruction remains above the compact action grid"
    );

    select(&mut app.world, Item::Back);
    assert!(
        !app.world.resource::<MainMenu>().title_blocks.is_empty(),
        "back restores the title on mode selection"
    );
    enter_mode(&mut app, GameMode::Endless);
    assert!(
        app.world.resource::<MainMenu>().title_blocks.is_empty(),
        "the endless actions do not repeat the title"
    );
}

#[test]
fn the_version_tag_sits_at_the_bottom_right_of_the_bbvr_title() {
    let mut app = menu_app();
    update(&mut app.world);
    let menu = app.world.resource::<MainMenu>();
    let version = menu.version.expect("the title carries a version");
    assert_eq!(
        label_text(&app.world, version.presenter),
        scene::version_tag(&app.world)
    );
    assert_eq!(
        app.world
            .get::<UiText>(version.text)
            .expect("the version text")
            .font_size,
        Some(56.0),
        "the build tag uses the doubled title-screen font size"
    );
    assert_eq!(
        app.world
            .get::<UiText>(version.text)
            .expect("the version text")
            .color,
        Some(Color::WHITE),
        "the build tag is white"
    );
    let at = app
        .world
        .get::<Transform>(version.presenter)
        .expect("the version is placed")
        .translation;
    let right = menu
        .title_blocks
        .iter()
        .map(|block| block.base.x)
        .fold(f32::MIN, f32::max)
        + scene::TITLE_BLOCK * 0.5;
    let bottom = menu
        .title_blocks
        .iter()
        .map(|block| block.base.y)
        .fold(f32::MAX, f32::min)
        - scene::TITLE_BLOCK * 0.5;
    assert!(
        at.x <= right && at.x > right - 0.2,
        "the version is under the right side of BBVR: {at:?}, right edge {right}"
    );
    assert!(
        at.y < bottom,
        "the version is at the bottom of BBVR: {at:?}, bottom edge {bottom}"
    );
}

#[test]
fn mode_action_back_sits_on_its_own_row_below_the_other_cubes() {
    for (mode, starting_item) in [
        (GameMode::Arcade, Item::Arcade),
        (GameMode::Endless, Item::Endless),
    ] {
        let mut app = menu_app();
        update(&mut app.world);
        select(&mut app.world, starting_item);

        let back_y = app
            .world
            .get::<Transform>(cube(&app, Item::Back).visual.entity)
            .expect("the back cube")
            .translation
            .y;
        let mut highest_action_y = f32::MAX;
        for item in standing(&app.world)
            .into_iter()
            .filter(|item| *item != Item::Back)
        {
            let y = app
                .world
                .get::<Transform>(cube(&app, item).visual.entity)
                .expect("an action cube")
                .translation
                .y;
            highest_action_y = highest_action_y.min(y);
            assert!(
                back_y < y,
                "{mode:?}'s back cube must be below {item:?}: {back_y} vs {y}"
            );
        }
        assert!(
            highest_action_y - back_y >= 0.34 - f32::EPSILON,
            "{mode:?}'s back cube needs extra clearance below the action row"
        );
    }
}

#[test]
fn switching_menu_levels_fades_out_then_builds_and_fades_in_the_next() {
    let mut app = menu_app();
    update(&mut app.world);
    app.world.insert_resource(Fade::settled(&app.world));
    let old = app.world.resource::<MainMenu>().root.expect("the menu");
    assert_eq!(navigation::screen(&app.world), Screen::Modes);

    select(&mut app.world, Item::Arcade);

    assert!(
        fade::switching(&app.world),
        "the old screen starts its way out"
    );
    assert_eq!(
        navigation::screen(&app.world),
        Screen::Modes,
        "the menu is not swapped before the fade reaches the seam"
    );
    assert_eq!(
        app.world.resource::<MainMenu>().root,
        Some(old),
        "the outgoing screen remains drawn while it fades"
    );

    let old_store = crate::game::fade::panel_alpha(&app.world);
    fade::update(&mut app.world, 1.0 / 90.0);
    assert!(
        fade::panel_alpha(&app.world) < old_store,
        "the panel opacity is already moving down"
    );

    let mut fade_out_frames = 1;
    while navigation::screen(&app.world) == Screen::Modes {
        assert!(
            app.world.get_entity(old).is_ok(),
            "the old screen is not taken down before the transparent seam"
        );
        fade::update(&mut app.world, 1.0 / 90.0);
        fade_out_frames += 1;
        assert!(fade_out_frames < 1000, "the outgoing screen fades");
    }

    let next = app
        .world
        .resource::<MainMenu>()
        .root
        .expect("the arcade menu");
    assert_ne!(next, old);
    assert!(
        app.world.get_entity(old).is_err(),
        "the replacement happens at the seam rather than over the old screen"
    );
    assert!(
        app.world.resource::<MainMenu>().title_blocks.is_empty(),
        "the action screen is built without the BBVR title"
    );
    assert_eq!(
        fade::panel_alpha(&app.world),
        0.0,
        "the new screen starts from the transparent seam"
    );

    let mut fade_in_frames = 0;
    while fade::panel_alpha(&app.world) < 1.0 {
        fade::update(&mut app.world, 1.0 / 90.0);
        fade_in_frames += 1;
        assert!(fade_in_frames < 1000, "the incoming screen fades in");
    }
    let one_leg = crate::game::tuning::FADE_SECS / (1.0 / 90.0);
    assert!(
        (fade_out_frames as f32 - one_leg).abs() <= 1.0
            && (fade_in_frames as f32 - one_leg).abs() <= 1.0,
        "each leg uses the design's fade time: {fade_out_frames} out, {fade_in_frames} in"
    );
}

#[test]
fn helper_menu_pages_are_reached_through_the_same_fade() {
    type IsOpen = fn(&World) -> bool;
    for (item, is_open_fn) in [
        (Item::Gallery, crate::game::gallery::is_open as IsOpen),
        (Item::Settings, crate::game::settings::is_open as IsOpen),
        (Item::Credits, crate::game::credits::is_open as IsOpen),
    ] {
        let mut app = menu_app();
        update(&mut app.world);
        app.world.insert_resource(Fade::settled(&app.world));

        select(&mut app.world, item);

        assert!(
            fade::switching(&app.world) && is_open(&app.world),
            "{item:?} waits for its outgoing menu to fade"
        );
        finish_screen_switch(&mut app);
        assert!(is_open_fn(&app.world), "{item:?} opened after the fade");
        assert!(!is_open(&app.world), "and replaced the cube menu");
    }

    let mut app = menu_app();
    update(&mut app.world);
    enter_mode(&mut app, GameMode::Arcade);
    app.world.insert_resource(Fade::settled(&app.world));
    select(&mut app.world, Item::Leaderboard);
    assert!(
        fade::switching(&app.world) && is_open(&app.world),
        "the leaderboard waits for the arcade actions to fade"
    );
    finish_screen_switch(&mut app);
    assert!(crate::game::leaderboard::is_open(&app.world));
    assert!(!is_open(&app.world));
}

#[test]
fn returning_from_a_helper_screen_fades_the_menu_back_in() {
    let mut app = menu_app();
    update(&mut app.world);
    app.world.insert_resource(Fade::settled(&app.world));
    select(&mut app.world, Item::Settings);
    finish_screen_switch(&mut app);

    fade::return_to_menu(&mut app.world);

    assert!(
        fade::switching(&app.world) && crate::game::settings::is_open(&app.world),
        "the helper stays drawn while it fades out"
    );
    finish_screen_switch(&mut app);
    assert!(is_open(&app.world), "the menu comes back after the seam");
    assert!(!crate::game::settings::is_open(&app.world));
}

#[test]
fn settings_stand_farther_without_moving_the_menu_they_return_to() {
    let mut app = menu_app();
    update(&mut app.world);
    let menu_root = app.world.resource::<MainMenu>().root.expect("the menu");
    let menu_at = *app
        .world
        .get::<Transform>(menu_root)
        .expect("the menu is placed");
    app.world.insert_resource(Fade::settled(&app.world));

    select(&mut app.world, Item::Settings);
    finish_screen_switch(&mut app);
    let settings_root = app
        .world
        .resource::<crate::game::settings::SettingsPanel>()
        .root()
        .expect("the settings");
    let settings_at = app
        .world
        .get::<Transform>(settings_root)
        .expect("the settings are placed")
        .translation;
    assert!(
        settings_at.z < menu_at.translation.z - 0.2,
        "settings sit farther back than the menu: {settings_at:?} vs {menu_at:?}"
    );

    fade::return_to_menu(&mut app.world);
    finish_screen_switch(&mut app);
    let returned_root = app.world.resource::<MainMenu>().root.expect("the menu");
    assert_eq!(
        *app.world
            .get::<Transform>(returned_root)
            .expect("the returned menu is placed"),
        menu_at,
        "closing settings returns the menu to its original place"
    );
}

#[test]
fn the_bbvr_title_is_made_of_one_hit_point_blocks_and_unlocks_the_bb_ball() {
    let mut app = menu_app();
    update(&mut app.world);
    let blocks = app.world.resource::<MainMenu>().title_blocks.clone();
    assert!(!blocks.is_empty());
    for block in &blocks {
        let mesh = app
            .world
            .get::<Mesh3D>(block.entity)
            .expect("each title pixel is a block");
        assert_eq!(mesh.color, Color::WHITE);
        let mut low = Vec3::splat(f32::MAX);
        let mut high = Vec3::splat(f32::MIN);
        for vertex in &mesh.vertices {
            low = low.min(Vec3::from(vertex.position));
            high = high.max(Vec3::from(vertex.position));
        }
        assert!(
            ((high - low).max_element() - crate::game::tuning::block_size()).abs() < 1e-5,
            "title blocks use the run's normal block size"
        );
    }
    let root = app
        .world
        .resource::<MainMenu>()
        .root
        .expect("the menu root");
    let pose = *app.world.get::<Transform>(root).expect("the menu pose");
    let target = pose.translation + pose.rotation * blocks[0].base;
    let hit = scene::hit_segment(
        &app.world,
        root,
        &[],
        &blocks,
        target + pose.rotation * Vec3::Z * 0.3,
        target - pose.rotation * Vec3::Z * 0.3,
    );
    assert!(matches!(
        hit,
        Some((scene::Target::Title(entity), _)) if entity == blocks[0].entity
    ));

    for block in blocks {
        break_title_block(&mut app.world, block.entity);
    }

    assert!(app.world.resource::<MainMenu>().title_blocks.is_empty());
    assert!(app.world.resource::<Meta>().profile.title_cleared);
    assert!(app
        .world
        .resource::<Meta>()
        .profile
        .ball_unlocked(crate::sim::BallType::Bb));
    assert!(!app
        .world
        .resource::<Meta>()
        .profile
        .ball_unlocked(crate::sim::BallType::Draclyn));
}

#[test]
fn the_title_instruction_sits_between_the_title_and_the_mode_cubes() {
    let mut app = menu_app();
    update(&mut app.world);

    let (hint, root_entity, title_bottom, first_cube_top) = {
        let menu = app.world.resource::<MainMenu>();
        let hint = menu.hint.expect("the title has its instruction");
        let root = menu.root.expect("the menu root");
        let title_bottom = menu
            .title_blocks
            .iter()
            .map(|block| block.base.y - scene::TITLE_BLOCK * 0.5)
            .fold(f32::INFINITY, f32::min);
        let first_cube_top = menu
            .items
            .iter()
            .map(|cube| cube.visual.base.y + scene::CUBE_SIDE * 0.5)
            .fold(f32::NEG_INFINITY, f32::max);
        (hint, root, title_bottom, first_cube_top)
    };
    let hint_text = label_text(&app.world, hint.presenter);
    assert_eq!(hint_text, crate::game::i18n::tr(&app.world, Key::MenuHint));
    assert!(
        hint_text.starts_with("- ") && hint_text.ends_with(" -"),
        "the trigger hint is framed by a dash on each side: {hint_text:?}"
    );
    assert!(
        hint.base.y < title_bottom && hint.base.y > first_cube_top,
        "the instruction reads between the two groups: hint {}, title bottom {title_bottom}, \
         cube top {first_cube_top}",
        hint.base.y
    );

    let banner = *app
        .world
        .get::<Transform>(hint.presenter)
        .expect("the instruction panel");
    let root = *app
        .world
        .get::<Transform>(root_entity)
        .expect("the menu pose");
    let banner_at = root.translation + root.rotation * banner.translation;
    let eye = {
        let refs = app.world.resource::<RigRefs>();
        let camera = app
            .world
            .get::<Transform>(refs.camera)
            .expect("the camera")
            .translation;
        let (translation, rotation) = app.world.resource::<CubePose>().rig();
        translation + rotation * camera
    };
    let facing = root.rotation * banner.rotation * Vec3::Z;
    let to_eye = (eye - banner_at).normalize();
    assert!(
        facing.dot(to_eye) > 0.999,
        "the instruction turns square-on to the player: {facing:?} toward {to_eye:?}; \
         panel {banner_at:?}, eye {eye:?}"
    );

    let dark = app
        .world
        .get::<Modulate>(hint.presenter)
        .expect("the hint pulses")
        .color()
        .a;
    assert!(dark.abs() < 1e-5, "the opening beat is fully dark: {dark}");
    app.world.resource_mut::<Time>().elapsed_secs = crate::game::tuning::MENU_HINT_DIM_SECS
        + crate::game::tuning::MENU_HINT_FADE_SECS
        + crate::game::tuning::MENU_HINT_BRIGHT_SECS * 0.5;
    update(&mut app.world);
    let bright = app
        .world
        .get::<Modulate>(hint.presenter)
        .expect("the hint keeps pulsing")
        .color()
        .a;
    assert!(
        (bright - 1.0).abs() < 1e-5,
        "it holds fully bright: {bright}"
    );
    let dim_after = crate::game::tuning::MENU_HINT_DIM_SECS
        + crate::game::tuning::MENU_HINT_FADE_SECS
        + crate::game::tuning::MENU_HINT_BRIGHT_SECS
        + crate::game::tuning::MENU_HINT_FADE_SECS * 0.5;
    let halfway_down = scene::hint_alpha(dim_after);
    assert!(
        (0.4..0.6).contains(&halfway_down),
        "the fade down is smooth rather than a flash: {halfway_down}"
    );
    assert!(
        app.world.get::<PanelRoot>(hint.presenter).is_none(),
        "the hint inherits the menu's fade instead of being a panel root"
    );
    app.world.insert_resource(Fade::settled(&app.world));
    fade::update(&mut app.world, 0.016);
    assert_eq!(
        app.world
            .get::<Modulate>(hint.presenter)
            .expect("the fade pass leaves the pulse in place")
            .color()
            .a,
        bright,
        "the menu fade must not overwrite the instruction's own pulse"
    );
}

#[test]
fn continue_is_first_only_when_there_is_a_run_to_resume() {
    let mut app = menu_app();
    enter_mode(&mut app, GameMode::Arcade);
    assert!(!standing(&app.world).contains(&Item::Continue));

    app.world.resource_mut::<Meta>().runs[GameMode::Arcade.index()] = Some(save(4));
    update(&mut app.world);
    assert_eq!(standing(&app.world).first(), Some(&Item::Continue));
}

#[test]
fn each_mode_has_its_own_actions_and_only_arcade_offers_the_leaderboard() {
    let mut app = menu_app();
    enter_mode(&mut app, GameMode::Endless);
    assert_eq!(
        standing(&app.world),
        vec![Item::Start, Item::Back],
        "endless offers the run actions without an arcade leaderboard"
    );

    select(&mut app.world, Item::Back);
    assert_eq!(
        standing(&app.world),
        vec![
            Item::Tutorial,
            Item::Arcade,
            Item::Endless,
            Item::Gallery,
            Item::Settings,
            Item::Credits,
            Item::Quit,
        ],
        "back returns to mode selection"
    );

    select(&mut app.world, Item::Arcade);
    assert_eq!(
        standing(&app.world),
        vec![Item::Start, Item::Leaderboard, Item::Back],
        "the arcade submenu owns the leaderboard"
    );
}

#[test]
fn starting_from_a_mode_starts_that_mode_and_writes_its_save_slot() {
    for mode in GameMode::ALL {
        let mut app = menu_app();
        enter_mode(&mut app, mode);

        select(&mut app.world, Item::Start);

        assert_eq!(
            get(&app.world),
            match mode {
                GameMode::Arcade => Run::Briefing,
                GameMode::Endless => Run::Playing,
            },
            "{mode:?} starts in its expected phase"
        );
        assert_eq!(app.world.resource::<Game>().0.mode, mode);
        assert_eq!(
            app.world.resource::<Meta>().run(mode).map(|save| save.mode),
            Some(mode)
        );
        let other = if mode == GameMode::Arcade {
            GameMode::Endless
        } else {
            GameMode::Arcade
        };
        assert!(
            !app.world.resource::<Meta>().has_run(other),
            "starting {mode:?} does not write the other mode's slot"
        );
    }
}

#[test]
fn the_cubes_float_and_rock_while_their_labels_keep_facing_the_player() {
    let mut app = menu_app();
    tick(&mut app, 0.02);
    let gallery = cube(&app, Item::Gallery);
    let first = *app
        .world
        .get::<Transform>(gallery.visual.entity)
        .expect("a cube");

    app.world.resource_mut::<Time>().elapsed_secs = 2.7;
    tick(&mut app, 0.02);
    let second = *app
        .world
        .get::<Transform>(gallery.visual.entity)
        .expect("a cube");
    assert!(
        (first.translation.y - second.translation.y).abs() > 0.001,
        "the cube floats"
    );
    assert!(
        second.rotation != draclyn::Quat::IDENTITY,
        "and carries a small rotation"
    );
    let other = cube(&app, Item::Settings);
    assert_ne!(
        gallery.visual.spin, other.visual.spin,
        "each cube gets its own spin speed"
    );
    for speed in [
        gallery.visual.spin.x,
        gallery.visual.spin.y,
        gallery.visual.spin.z,
    ] {
        assert!(
            (0.03..=0.22).contains(&speed.abs()),
            "the spin stays slight: {speed}"
        );
    }

    let menu = app.world.resource::<MainMenu>();
    let root = *app
        .world
        .get::<Transform>(menu.root.expect("root"))
        .expect("root");
    let label = *app
        .world
        .get::<Transform>(gallery.visual.label)
        .expect("a label");
    let label_at = root.translation + root.rotation * label.translation;
    let face = root.rotation * label.rotation * Vec3::Z;
    let eye = app.world.resource::<Aim>().head;
    let center = scene::cube_center(&app.world, menu.root.expect("root"), &gallery).expect("cube");
    assert!(
        face.dot((eye - label_at).normalize()) > 0.999,
        "the label turns to meet the player"
    );
    let up = root.rotation * Vec3::Y;
    assert!(
        ((center - label_at).dot(up) - scene::LABEL_DROP).abs() < 1e-5,
        "the label hangs below the cube, clear of every corner"
    );
    let to_eye = (eye - center).normalize();
    for (slot, number) in gallery.visual.hp.into_iter().enumerate() {
        let transform = *app.world.get::<Transform>(number).expect("a number");
        let at = root.translation + root.rotation * transform.translation;
        let normal = root.rotation * transform.rotation * Vec3::Z;
        assert!(normal.dot(to_eye) > 0.0, "number {slot} faces the player");
        assert!(
            ((at - center).length()
                - (scene::CUBE_SIDE * 0.5 + crate::game::tuning::HP_NUMBER_LIFT))
                .abs()
                < 1e-5,
            "number {slot} stands on the cube's face plane"
        );
        let local = second.rotation.inverse() * normal;
        assert!(
            [local.x, local.y, local.z]
                .iter()
                .enumerate()
                .any(|(axis, value)| axis == slot && value.abs() > 0.999),
            "number {slot} is on axis {slot}"
        );
    }
}

#[test]
fn aiming_draws_a_laser_at_the_cube_under_the_gun() {
    let mut app = menu_app();
    update(&mut app.world);
    aim_at(&mut app, Item::Settings);
    let center = {
        let menu = app.world.resource::<MainMenu>();
        scene::cube_center(
            &app.world,
            menu.root.expect("root"),
            &cube(&app, Item::Settings),
        )
        .expect("cube")
    };

    tick(&mut app, 0.02);

    let path = laser_path(&app.world).expect("the menu laser is drawn");
    assert_eq!(path.len(), 2, "the menu uses one straight beam");
    let (translation, rotation) = app.world.resource::<CubePose>().rig();
    let path = path
        .into_iter()
        .map(|point| translation + rotation * point)
        .collect::<Vec<_>>();
    let muzzle = aim_ray(&app.world).expect("the gun ray").0;
    assert!(
        path[0].distance(muzzle) < 1e-4,
        "the laser starts at the drawn gun muzzle: {:?} vs {muzzle:?}",
        path[0]
    );
    assert!(
        path[1].distance(center) < 0.15,
        "the laser lands on the aimed cube: {:?} vs {center:?}",
        path[1]
    );
}

#[test]
fn the_menu_cube_under_the_laser_gets_the_same_aim_highlight() {
    let mut app = menu_app();
    update(&mut app.world);
    aim_at(&mut app, Item::Settings);
    let center = {
        let menu = app.world.resource::<MainMenu>();
        scene::cube_center(
            &app.world,
            menu.root.expect("root"),
            &cube(&app, Item::Settings),
        )
        .expect("cube")
    };

    crate::game::highlight::update(&mut app.world, 0.03);

    let marker = {
        let mut markers = QueryState::<
            (Entity, &Transform),
            With<crate::game::highlight::AimHighlightMarker>,
        >::new(&mut app.world);
        markers
            .iter(&app.world)
            .next()
            .map(|(_, transform)| *transform)
            .expect("a highlight marker")
    };
    assert!(
        (marker.translation - center).length() < 1e-5,
        "the shell surrounds the aimed menu cube"
    );
    assert!(marker.scale.x > scene::CUBE_SIDE);
}

#[test]
fn the_hovered_menu_label_pulses_once_and_returns_to_rest() {
    let mut app = menu_app();
    update(&mut app.world);
    aim_at(&mut app, Item::Settings);
    let label = cube(&app, Item::Settings).visual.label;
    let label_scale_x = |app: &App| {
        app.world
            .get::<Transform>(label)
            .expect("the menu label presenter")
            .scale
            .x
    };

    tick(&mut app, 0.0);
    assert!((label_scale_x(&app) - 1.0).abs() < 1e-5);

    tick(&mut app, HOVER_TEXT_PULSE_SECS * HOVER_TEXT_PULSE_PEAK_AT);
    assert!(
        (label_scale_x(&app) - HOVER_TEXT_PULSE_PEAK).abs() < 1e-4,
        "the hovered title cube's word grows to its peak"
    );

    tick(
        &mut app,
        HOVER_TEXT_PULSE_SECS * (1.0 - HOVER_TEXT_PULSE_PEAK_AT),
    );
    assert!(
        (label_scale_x(&app) - 1.0).abs() < 1e-5,
        "the word returns to its authored size"
    );

    tick(&mut app, HOVER_TEXT_PULSE_SECS);
    assert!(
        (label_scale_x(&app) - 1.0).abs() < 1e-5,
        "holding the aim on the cube does not replay the pulse"
    );
}

#[test]
fn the_drawn_laser_and_the_menu_hit_ray_stay_in_one_space() {
    let mut app = menu_app();
    update(&mut app.world);
    app.world.resource_mut::<CubePose>().translation = Vec3::new(0.6, 0.2, -0.4);
    app.world.resource_mut::<CubePose>().rotation = Quat::from_rotation_y(0.8);
    let end = Vec3::new(-0.3, 1.2, -2.0);
    app.world.resource_mut::<MainMenu>().laser_end = Some(end);

    let origin = aim_ray(&app.world).expect("the gun ray").0;
    let path = laser_path(&app.world).expect("the drawing path");
    let (translation, rotation) = app.world.resource::<CubePose>().rig();
    let drawn_origin = translation + rotation * path[0];
    let drawn_end = translation + rotation * path[1];

    assert!((drawn_origin - origin).length() < 1e-5);
    assert!((drawn_end - end).length() < 1e-5);
}

#[test]
fn the_trigger_fires_one_ball_and_a_hit_selects_the_option() {
    let mut app = menu_app();
    enter_mode(&mut app, GameMode::Arcade);
    aim_at(&mut app, Item::Start);
    let center = {
        let menu = app.world.resource::<MainMenu>();
        scene::cube_center(
            &app.world,
            menu.root.expect("root"),
            &cube(&app, Item::Start),
        )
        .expect("the target cube")
    };
    press_trigger(&mut app);
    tick(&mut app, 0.01);
    release_trigger(&mut app);
    let first = app
        .world
        .resource::<MenuShot>()
        .entity()
        .expect("the one ball is out");
    assert!(
        app.world
            .get::<crate::game::trails::Trail3D>(first)
            .is_some(),
        "the menu ball carries the same 3D trail as a run ball"
    );
    let fired = particles(&mut app.world);
    let muzzle = aim_ray(&app.world).expect("the gun ray").0;
    assert!(
        fired.iter().any(
            |(color, at)| *color == crate::game::tuning::FIRE_BURST_COLOR
                && at.distance(muzzle) < 1e-4
        ),
        "the shot leaves the game's yellow muzzle particles at the barrel tip"
    );

    tick(&mut app, 0.01);
    assert_eq!(
        app.world.resource::<MenuShot>().entity(),
        Some(first),
        "a second pull cannot create a second ball"
    );

    for _ in 0..80 {
        tick(&mut app, 0.01);
        if !is_open(&app.world) {
            break;
        }
    }
    assert_eq!(
        get(&app.world),
        Run::Briefing,
        "the cube started the arcade briefing"
    );
    assert!(!is_open(&app.world), "and the menu stood down");
    assert!(
        particles(&mut app.world)
            .iter()
            .any(|(color, _)| *color == crate::game::tuning::BREAK_BURST_COLOR),
        "hitting a cube plays the same particle burst as breaking a block"
    );
    let mut sounds = QueryState::<(&AudioStreamPlayer2D, &Transform)>::new(&mut app.world);
    let places: Vec<Vec3> = sounds
        .iter(&app.world)
        .map(|(_, transform)| transform.translation)
        .collect();
    assert_eq!(places.len(), 2, "the shot and the cube impact are heard");
    assert!(
        places.iter().any(|at| {
            at.distance(center)
                <= scene::CUBE_RADIUS + crate::sim::BallType::Standard.diameter() * 0.5 + 1e-4
        }),
        "the collision sound is placed at the menu cube: {places:?}"
    );
    assert!(
        app.world.resource::<MenuShot>().in_flight(),
        "the hit ball is still coming home"
    );
    assert!(
        app.world
            .get::<Mesh3D>(first)
            .expect("the returning ball")
            .color
            .r
            < 0.7,
        "it wears the recalled colour"
    );
    for _ in 0..60 {
        tick(&mut app, 0.01);
        if !app.world.resource::<MenuShot>().in_flight() {
            break;
        }
    }
    assert!(
        !app.world.resource::<MenuShot>().in_flight(),
        "and reaches the muzzle before another ball can be fired"
    );
}

#[test]
fn the_empty_hands_trigger_switches_hands_without_firing_the_menu() {
    let mut app = menu_app();
    update(&mut app.world);
    install_headset(&mut app);

    press_trigger_on(&mut app, XrHand::Left);
    let took_gun = crate::game::aim::take_gun(&mut app.world);
    update_after_handover(&mut app.world, took_gun);

    assert!(took_gun, "the empty hand takes the gun at the title");
    assert_eq!(
        app.world.resource::<PreferredHand>().0,
        XrHand::Left,
        "the menu hands the gun to the hand that pulled"
    );
    assert!(
        !app.world.resource::<MenuShot>().in_flight(),
        "the handover pull is not also a menu click"
    );

    release_trigger(&mut app);
    press_trigger_on(&mut app, XrHand::Left);
    let took_gun = crate::game::aim::take_gun(&mut app.world);
    update_after_handover(&mut app.world, took_gun);
    assert!(!took_gun);
    assert!(
        app.world.resource::<MenuShot>().in_flight(),
        "the next pull from the new gun hand fires the menu ball"
    );
}

#[test]
fn the_menu_ball_wears_the_selected_catalogue_model() {
    let mut app = menu_app();
    app.world
        .resource_mut::<Game>()
        .0
        .select_ball(BallType::Draclyn);
    update(&mut app.world);
    app.world.resource_mut::<Aim>().dir = Vec3::Z;

    press_trigger(&mut app);
    tick(&mut app, 0.01);

    let ball = app
        .world
        .resource::<MenuShot>()
        .entity()
        .expect("the selected model is fired");
    assert_eq!(
        app.world.get::<crate::game::balls::BallVisual>(ball),
        Some(&crate::game::balls::BallVisual(BallType::Draclyn))
    );
    let mesh = app.world.get::<Mesh3D>(ball).expect("the menu ball mesh");
    let radius = mesh
        .vertices
        .iter()
        .map(|vertex| Vec3::from(vertex.position).length())
        .fold(0.0, f32::max);
    assert!(
        (radius - BallType::Draclyn.diameter() * 0.5).abs() < 1e-5,
        "the menu fires the equipped ball's own model: {radius}"
    );
    assert_eq!(
        mesh.color,
        crate::game::tuning::ball_color(BallType::Draclyn)
    );
}

#[test]
fn a_menu_ball_plays_the_run_s_shot_sound_and_haptic() {
    let mut app = menu_app();
    enter_mode(&mut app, GameMode::Arcade);
    let probe = install_headset(&mut app);
    aim_at(&mut app, Item::Start);
    let muzzle = aim_ray(&app.world).expect("the gun ray").0;

    press_trigger(&mut app);
    tick(&mut app, 0.01);

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Right, crate::game::haptics::shot_pulse())],
        "the menu ball gives the same shot pulse as a run ball"
    );

    let mut sounds = QueryState::<(&AudioStreamPlayer2D, &Transform)>::new(&mut app.world);
    let places: Vec<Vec3> = sounds
        .iter(&app.world)
        .map(|(_, transform)| transform.translation)
        .collect();
    assert_eq!(
        places,
        vec![muzzle],
        "and the shot sound comes from the menu ball's muzzle"
    );
}

#[test]
fn a_miss_waits_half_a_second_then_flies_back_to_the_muzzle() {
    let mut app = menu_app();
    update(&mut app.world);
    let probe = install_headset(&mut app);
    app.world.resource_mut::<Aim>().dir = Vec3::Z;
    let muzzle = aim_ray(&app.world).expect("the gun ray").0;
    press_trigger(&mut app);
    tick(&mut app, 0.01);
    release_trigger(&mut app);
    assert!(app.world.resource::<MenuShot>().in_flight());
    let ball = app
        .world
        .resource::<MenuShot>()
        .entity()
        .expect("the missed menu ball");
    let bright = app
        .world
        .get::<Mesh3D>(ball)
        .expect("the menu ball mesh")
        .color;

    tick(&mut app, 0.48);
    assert!(
        !app.world.resource::<MenuShot>().returning(),
        "the missed ball is still on its outbound flight"
    );
    tick(&mut app, 0.02);
    assert!(
        app.world.resource::<MenuShot>().returning(),
        "half a second after the miss it turns for home"
    );
    let dim = app
        .world
        .get::<Mesh3D>(ball)
        .expect("the returning menu ball")
        .color;
    assert!(
        dim.r < bright.r && dim.g < bright.g && dim.b < bright.b,
        "the returning ball adopts the recalled colour"
    );
    let before_turn = app
        .world
        .resource::<MenuShot>()
        .position()
        .expect("the returning ball");
    tick(&mut app, 0.02);
    let after_turn = app
        .world
        .resource::<MenuShot>()
        .position()
        .expect("the returning ball");
    assert!(
        (after_turn - before_turn).dot(Vec3::Z) > 0.0,
        "the ball keeps its outbound speed as the homeward bend begins"
    );
    for _ in 0..40 {
        tick(&mut app, 0.02);
    }
    assert!(
        !app.world.resource::<MenuShot>().in_flight(),
        "the ball reached the muzzle and is ready again"
    );
    assert!(
        particles(&mut app.world).iter().any(|(color, at)| *color
            == crate::game::tuning::HOME_BURST_COLOR
            && at.distance(muzzle) < 1e-4),
        "collecting it plays the run's blue home particles at the muzzle"
    );
    assert_eq!(
        probe.pulses(),
        vec![
            (XrHand::Right, crate::game::haptics::shot_pulse()),
            (XrHand::Right, crate::game::haptics::home_pulse()),
        ],
        "the menu ball gets the run's shot and home haptics"
    );
    let mut sounds = QueryState::<(&AudioStreamPlayer2D, &Transform)>::new(&mut app.world);
    let places: Vec<Vec3> = sounds
        .iter(&app.world)
        .map(|(_, transform)| transform.translation)
        .collect();
    assert_eq!(places.len(), 2, "the menu plays the shot and the catch");
    assert!(
        places.iter().all(|at| at.distance(muzzle) < 1e-4),
        "both sounds come from the gun muzzle"
    );
}

#[test]
fn the_menu_gun_shows_a_one_ball_magazine_until_its_ball_comes_home() {
    let mut app = menu_app();
    let gun = app.world.resource::<RigRefs>().gun;
    let counter = crate::game::magazine::spawn(&mut app.world, gun).unwrap();
    let root = counter.root;
    app.world.insert_resource(counter);

    update(&mut app.world);
    crate::game::magazine::update(&mut app.world, 0.0);
    assert_eq!(
        app.world
            .resource::<crate::game::magazine::Magazine>()
            .shown(),
        Some((1, 1)),
        "an interface with its ball loaded shows one of one"
    );
    assert_ne!(
        app.world
            .get::<Transform>(root)
            .expect("the readout rides the menu gun")
            .scale,
        Vec3::ZERO,
        "the menu keeps the readout visible"
    );

    app.world.resource_mut::<Aim>().dir = Vec3::Z;
    press_trigger(&mut app);
    tick(&mut app, 0.01);
    crate::game::magazine::update(&mut app.world, 0.0);
    assert!(app.world.resource::<MenuShot>().in_flight());
    assert_eq!(
        app.world
            .resource::<crate::game::magazine::Magazine>()
            .shown(),
        Some((0, 1)),
        "the menu ball is the one ball taken out of the gun"
    );

    release_trigger(&mut app);
    for _ in 0..100 {
        tick(&mut app, 0.01);
        crate::game::magazine::update(&mut app.world, 0.0);
        if !app.world.resource::<MenuShot>().in_flight() {
            break;
        }
    }
    assert!(!app.world.resource::<MenuShot>().in_flight());
    assert_eq!(
        app.world
            .resource::<crate::game::magazine::Magazine>()
            .shown(),
        Some((1, 1)),
        "the caught menu ball is loaded again"
    );
}

#[test]
fn continue_picks_up_the_saved_run() {
    let mut app = menu_app();
    app.world.resource_mut::<Meta>().runs[GameMode::Arcade.index()] = Some(save(4));
    enter_mode(&mut app, GameMode::Arcade);

    select(&mut app.world, Item::Continue);

    assert_eq!(get(&app.world), Run::Playing);
    assert_eq!(app.world.resource::<Game>().0.round, 4);
    assert!(!is_open(&app.world));
}

#[test]
fn settings_leaderboard_and_credits_take_the_menu_s_place() {
    for (item, open) in [
        (
            Item::Gallery,
            crate::game::gallery::is_open as fn(&World) -> bool,
        ),
        (
            Item::Settings,
            crate::game::settings::is_open as fn(&World) -> bool,
        ),
        (
            Item::Leaderboard,
            crate::game::leaderboard::is_open as fn(&World) -> bool,
        ),
        (
            Item::Credits,
            crate::game::credits::is_open as fn(&World) -> bool,
        ),
    ] {
        let mut app = menu_app();
        if item == Item::Leaderboard {
            enter_mode(&mut app, GameMode::Arcade);
        } else {
            update(&mut app.world);
        }
        select(&mut app.world, item);
        assert!(open(&app.world), "{item:?} opened");
        assert!(!is_open(&app.world), "{item:?} replaced the cubes");
    }
}

#[test]
fn quit_asks_the_app_to_stop() {
    let mut app = menu_app();
    app.world.insert_resource(draclyn::AppExit::default());
    app.world
        .insert_resource(crate::game::break_fx::BreakBursts::default());
    update(&mut app.world);
    let quit_cube = cube(&app, Item::Quit);
    let root = app.world.resource::<MainMenu>().root.expect("the menu");

    select(&mut app.world, Item::Quit);

    assert!(quit_pending(&app.world));
    assert!(
        app.world.get_entity(quit_cube.visual.entity).is_err()
            && app.world.get_entity(quit_cube.visual.label).is_err()
            && quit_cube
                .visual
                .hp
                .iter()
                .all(|number| app.world.get_entity(*number).is_err()),
        "the hit button, its word and its numbers leave at once"
    );
    assert!(
        !app.world.resource::<draclyn::AppExit>().has_requested_exit,
        "the app waits for the cube's break burst"
    );

    let at = Vec3::new(0.0, 1.5, -1.0);
    crate::game::break_fx::start_at(&mut app.world, None, at, 7);
    finish_quit(&mut app.world, 0.1);
    assert!(
        !app.world.resource::<draclyn::AppExit>().has_requested_exit,
        "the live burst still holds the exit"
    );
    assert!(
        app.world.get::<draclyn::Modulate>(root).is_some(),
        "the rest of the menu is fading"
    );

    let wait = crate::game::tuning::BREAK_BURST_SECS + crate::game::tuning::BREAK_BURST_CLEANUP_PAD;
    crate::game::break_fx::update(&mut app.world, wait);
    finish_quit(&mut app.world, QUIT_FADE_SECS);

    assert!(app.world.resource::<draclyn::AppExit>().has_requested_exit);
    assert!(!is_open(&app.world), "the menu stands down before exit");
}

#[test]
fn quitting_waits_for_the_hit_ball_to_come_home() {
    let mut app = menu_app();
    app.world.insert_resource(draclyn::AppExit::default());
    app.world
        .insert_resource(crate::game::break_fx::BreakBursts::default());
    update(&mut app.world);
    aim_at(&mut app, Item::Quit);
    press_trigger(&mut app);
    tick(&mut app, 0.01);
    release_trigger(&mut app);

    for _ in 0..80 {
        tick(&mut app, 0.01);
        if quit_pending(&app.world) {
            break;
        }
    }
    assert!(quit_pending(&app.world));
    assert!(shot_in_flight(&app.world), "the hit ball is coming home");

    finish_quit(&mut app.world, QUIT_FADE_SECS);
    let wait = crate::game::tuning::BREAK_BURST_SECS + crate::game::tuning::BREAK_BURST_CLEANUP_PAD;
    crate::game::break_fx::update(&mut app.world, wait);
    finish_quit(&mut app.world, 0.0);
    assert!(
        !app.world.resource::<draclyn::AppExit>().has_requested_exit,
        "the returning ball still holds the exit"
    );

    for _ in 0..60 {
        tick(&mut app, 0.01);
        if !shot_in_flight(&app.world) {
            break;
        }
    }
    finish_quit(&mut app.world, 0.0);
    assert!(app.world.resource::<draclyn::AppExit>().has_requested_exit);
}

#[test]
fn starting_a_run_keeps_the_menu_frame_and_ball_in_place() {
    let mut app = menu_app();
    update(&mut app.world);
    aim_at(&mut app, Item::Arcade);
    press_trigger(&mut app);
    tick(&mut app, 0.01);
    release_trigger(&mut app);
    let ball = app
        .world
        .resource::<MenuShot>()
        .entity()
        .expect("the menu ball is out");
    let before = app
        .world
        .get::<Transform>(ball)
        .expect("the ball is placed")
        .translation;
    let origin = app.world.resource::<RigRefs>().origin;
    let old_rig = *app.world.get::<Transform>(origin).expect("the old rig");

    flow::start_run(&mut app.world);

    let new_rig = *app.world.get::<Transform>(origin).expect("the new rig");
    assert_eq!(
        (new_rig.translation, new_rig.rotation),
        (old_rig.translation, old_rig.rotation),
        "entering a mode leaves the play-space frame untouched"
    );
    let after = app
        .world
        .get::<Transform>(ball)
        .expect("the ball survives the switch")
        .translation;
    assert!(
        (after - before).length() < 1e-5,
        "the menu ball stays where it was: {after:?} vs {before:?}"
    );
}

#[test]
fn the_menu_button_still_pauses_a_run_and_resumes_it() {
    let mut app = menu_app();
    flow::set(&mut app.world, Run::Playing);
    press_menu_button(&mut app.world);

    toggle(&mut app.world);
    assert_eq!(get(&app.world), Run::Paused);
    update(&mut app.world);
    assert!(!is_open(&app.world));

    press_menu_button(&mut app.world);
    toggle(&mut app.world);
    assert_eq!(get(&app.world), Run::Playing);
}

#[test]
fn losing_headset_focus_pauses_the_run() {
    for unfocused in [XrSessionState::Visible, XrSessionState::Synchronized] {
        let mut world = draclyn::ecs::prelude::World::new();
        world.insert_resource(Run::Playing);
        let mut runtime = XrRuntime::default();
        runtime.prev_state = XrSessionState::Focused;
        runtime.state = unfocused;
        world.insert_resource(runtime);

        pause_when_focus_lost(&mut world);

        assert_eq!(
            get(&world),
            Run::Paused,
            "returning after {unfocused:?} should reveal the game's pause menu"
        );
    }
}

#[test]
fn a_session_that_stays_focused_does_not_pause() {
    let mut world = draclyn::ecs::prelude::World::new();
    world.insert_resource(Run::Playing);
    let mut runtime = XrRuntime::default();
    runtime.prev_state = XrSessionState::Focused;
    runtime.state = XrSessionState::Focused;
    world.insert_resource(runtime);

    pause_when_focus_lost(&mut world);

    assert_eq!(get(&world), Run::Playing);
}

#[test]
fn an_open_menu_keeps_its_world_place_as_the_player_looks_around() {
    let mut app = menu_app();
    update(&mut app.world);
    let root = app.world.resource::<MainMenu>().root.expect("a root");
    let placed = *app.world.get::<Transform>(root).expect("a placement");
    app.world.resource_mut::<Aim>().head = Vec3::new(1.0, 1.5, 0.4);

    update(&mut app.world);

    assert_eq!(
        *app.world.get::<Transform>(root).expect("a placement"),
        placed,
        "looking around does not move the interface"
    );
}

#[test]
fn the_menu_is_summoned_in_front_of_the_eye() {
    let mut app = menu_app();
    update(&mut app.world);
    let root = app.world.resource::<MainMenu>().root.expect("a root");
    let placed = app.world.get::<Transform>(root).expect("a placement");

    assert!(placed.translation.z < -DISTANCE + 0.1);
    assert!((placed.translation.y - 1.5).abs() < 0.02);
}

#[test]
fn the_menu_has_no_ui_presenter_at_its_root() {
    let mut app = menu_app();
    update(&mut app.world);
    let root = app.world.resource::<MainMenu>().root.expect("a root");
    assert!(
        app.world.get::<UiPresenter>(root).is_none(),
        "the menu itself is cubes and world geometry"
    );
    let mut panels = QueryState::<&UiPresenter>::new(&mut app.world);
    let menu = app.world.resource::<MainMenu>();
    assert_eq!(
        panels.iter(&app.world).count(),
        menu.items.len() + 1 + usize::from(menu.version.is_some()),
        "each cube label, the title instruction and the version use the engine's text presentation"
    );
}

#[test]
fn every_menu_label_is_reachable_from_the_layout_root() {
    let mut app = menu_app();
    update(&mut app.world);
    let controls = {
        let menu = app.world.resource::<MainMenu>();
        menu.items
            .iter()
            .flat_map(|cube| {
                [
                    ("presenter", cube.visual.label),
                    ("text", cube.visual.label_text),
                ]
            })
            .chain({
                let hint = menu.hint.expect("the title instruction");
                [("hint presenter", hint.presenter), ("hint text", hint.text)]
            })
            .chain({
                let version = menu.version.expect("the title version");
                [
                    ("version presenter", version.presenter),
                    ("version text", version.text),
                ]
            })
            .collect::<Vec<_>>()
    };

    app.update();
    app.update();

    for (name, control) in controls {
        let rect = *app
            .world
            .get::<ComputedRect>(control)
            .expect("every UI control has a computed rect");
        assert!(
            rect.max.x > rect.min.x && rect.max.y > rect.min.y,
            "{name} was reached by layout rather than left at its default: {rect:?}; \
             parent {:?}, presenter rect {:?}, root parent {:?}",
            app.world.get::<ChildOf>(control).map(|parent| parent.0),
            app.world
                .get::<ComputedRect>(app.world.resource::<MainMenu>().items[0].visual.label),
            app.world
                .get::<ChildOf>(app.world.resource::<MainMenu>().root.expect("root"))
                .map(|parent| parent.0),
        );
    }
}

#[test]
fn every_floating_word_has_an_outline_but_no_panel() {
    let mut app = menu_app();
    update(&mut app.world);
    let menu = app.world.resource::<MainMenu>();
    let presenters = menu
        .items
        .iter()
        .map(|cube| cube.visual.label)
        .chain(std::iter::once(
            menu.hint.expect("the title instruction").presenter,
        ))
        .chain(menu.version.map(|version| version.presenter));

    for presenter in presenters {
        let text = label_style(&app.world, presenter);
        assert!(
            text.outline_size >= crate::game::tuning::MENU_TEXT_OUTLINE,
            "a floating word needs a readable outline in AR: {text:?}"
        );
        let outline = text
            .outline_color
            .expect("the menu sets its outline colour");
        assert!(
            outline.a == 1.0 && outline.r < 0.1 && outline.g < 0.1 && outline.b < 0.15,
            "the outline is a dark glyph-shaped contrast edge, not a pale card: {outline:?}"
        );
        let children = app
            .world
            .get::<Children>(presenter)
            .expect("the presenter owns its label");
        assert_eq!(
            children
                .iter()
                .filter(|child| app.world.get::<UiText>(**child).is_none())
                .count(),
            0,
            "the word does not get a panel or other backing quad"
        );
    }
}
