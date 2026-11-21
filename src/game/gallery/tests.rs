//! Gallery behaviour tests.

mod aiming;
mod movement;

use super::*;
use crate::game::components::{Aim, CubePose, Game};
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::game::tuning::EYE_HEIGHT;
use crate::sim::options::Language;
use crate::sim::{Ball, BallType, GalleryItem, Sim};
use draclyn::ecs::schedule::{IntoScheduleConfigs, Schedule};
use draclyn::{App, Camera, InputModule, InputState, SceneModule, Time, Transform, UiModule, Vec3};

fn propagate(app: &mut App) {
    let mut schedule = Schedule::default();
    schedule.add_systems(
        (
            draclyn::scene::mark_dirty_trees,
            draclyn::scene::propagate_transforms,
        )
            .chain(),
    );
    schedule.run(&mut app.world);
}

#[test]
fn every_info_panel_sits_directly_above_its_ball_in_the_headless_layout() {
    let mut app = gallery_app();
    open(&mut app.world);
    app.update();

    let displays = {
        let gallery = app.world.resource::<Gallery>();
        gallery
            .displays
            .iter()
            .map(|display| (display.item, display.model))
            .collect::<Vec<_>>()
    };
    for (item, model) in displays {
        world_hover(&mut app, item);
        propagate(&mut app);
        let panel = app.world.resource::<Gallery>().info_panel.unwrap();
        let panel_at = app
            .world
            .get::<draclyn::GlobalTransform>(panel)
            .expect("the panel reaches the renderer")
            .matrix()
            .to_scale_rotation_translation();
        let model_at = app
            .world
            .get::<draclyn::GlobalTransform>(model)
            .expect("the model reaches the renderer")
            .matrix()
            .to_scale_rotation_translation();
        let GalleryItem::Ball(ball) = item else {
            unreachable!("the gallery only displays balls")
        };
        assert!(
            (panel_at.2.x - model_at.2.x).abs() < 1e-4,
            "{item:?}: panel and ball share a horizontal center"
        );
        let panel_bottom = panel_at.2.y - INFO_METERS.y * 0.5;
        let ball_top = model_at.2.y + ball.diameter() * 0.5;
        assert!(
            (panel_bottom - ball_top - INFO_GAP).abs() < 0.009,
            "{item:?}: panel bottom {panel_bottom} should clear the ball top {ball_top}"
        );
    }
}

fn gallery_app() -> App {
    let mut app = App::new_frame_loop();
    app.add_module(SceneModule);
    app.add_module(UiModule);
    app.add_module(InputModule);
    app.add_module(draclyn::I18nModule::<Key, Language>::default());
    app.world.spawn((
        Camera::default_3d(),
        Transform {
            translation: Vec3::new(0.0, EYE_HEIGHT, 0.0),
            ..Default::default()
        },
    ));
    app.world.insert_resource(Time::default());
    app.world.insert_resource(InputState::default());
    app.world.insert_resource(CubePose::default());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(Game(Sim::new(1)));
    app.world
        .insert_resource(crate::game::balls::Balls::default());
    app.world.insert_resource(Meta::default());
    app.world.insert_resource(Gallery::default());
    app.world
        .insert_resource(super::super::block_ui::BlockUi::default());
    app.world.insert_resource(panel::Interface::default());
    app
}

#[test]
fn the_gallery_shows_only_balls_in_three_rows_of_three() {
    let mut app = gallery_app();
    open(&mut app.world);

    let gallery = app.world.resource::<Gallery>();
    assert_eq!(gallery.displays.len(), BallType::ALL.len());
    assert_eq!(
        gallery.slots.len(),
        GRID_COLUMNS * GRID_ROWS,
        "the wall keeps a full 3 × 3 set of places for future balls"
    );
    for expected in BallType::ALL.map(GalleryItem::Ball) {
        assert!(
            gallery
                .displays
                .iter()
                .any(|display| display.item == expected),
            "{expected:?} has a display"
        );
    }
    assert!(
        gallery
            .displays
            .iter()
            .all(|display| matches!(display.item, GalleryItem::Ball(_))),
        "guns and devices are no longer shown"
    );
    assert!(
        gallery
            .displays
            .iter()
            .all(|display| app.world.get_entity(display.model).is_ok()),
        "every display has a world model"
    );
    for (index, display) in gallery.displays.iter().enumerate() {
        let (x, y) = slot_position(index);
        let z = WALL_Z - x.abs() * 0.12;
        let rotation = draclyn::Quat::from_rotation_y(-x * 1.15);
        let center = Vec3::new(x, y, z) + rotation * Vec3::new(0.0, MODEL_LIFT, 0.045);
        assert!(index / GRID_COLUMNS < GRID_ROWS);
        assert!((display.center - center).length() < 1e-5);
    }
    for (index, slot) in gallery.slots.iter().enumerate() {
        let (x, y) = slot_position(index);
        let placed = app.world.get::<Transform>(*slot).expect("a display slot");
        assert!((placed.translation.x - x).abs() < 1e-5);
        assert!((placed.translation.y - y).abs() < 1e-5);
    }
    assert!(gallery.slots.iter().any(|slot| {
        app.world
            .get::<Transform>(*slot)
            .is_some_and(|placed| placed.translation.y == GRID_TOP - 2.0 * GRID_ROW_SPACING)
    }));
}

#[test]
fn locked_items_show_a_lock_instead_of_a_model() {
    let mut app = gallery_app();
    open(&mut app.world);
    let displays = app
        .world
        .resource::<Gallery>()
        .displays
        .iter()
        .map(|display| (display.item, display.model))
        .collect::<Vec<_>>();

    for (item, model) in displays {
        let expected = item == GalleryItem::Ball(BallType::Standard);
        assert_eq!(
            app.world.get::<shelf::LockedDisplay>(model).is_some(),
            !expected,
            "{item:?} uses a lock exactly while it is locked"
        );
    }
}

#[test]
fn active_items_have_no_select_button() {
    let mut app = gallery_app();
    open(&mut app.world);
    let gallery = app.world.resource::<Gallery>();
    for item in [GalleryItem::Ball(BallType::Standard)] {
        let display = gallery
            .displays
            .iter()
            .find(|display| display.item == item)
            .unwrap();
        assert!(
            display.button.is_none(),
            "{item:?} already in use has no select button"
        );
    }
}

#[test]
fn ball_selection_controls_have_no_name_label() {
    let mut app = gallery_app();
    app.world.resource_mut::<Meta>().profile.arcade_finishes = 5;
    open(&mut app.world);

    let buttons = app
        .world
        .resource::<Gallery>()
        .displays
        .iter()
        .filter_map(|display| display.button)
        .collect::<Vec<_>>();
    assert!(
        !buttons.is_empty(),
        "there are selectable balls besides the equipped one"
    );
    for button in buttons {
        assert_eq!(
            app.world
                .get::<draclyn::UiText>(button.label)
                .expect("the ball control's label entity")
                .content,
            "",
            "a ball selection cube has no name under it"
        );
    }
}

#[test]
fn the_back_control_is_centered_below_the_exhibition() {
    let mut app = gallery_app();
    open(&mut app.world);

    let (root, back) = {
        let gallery = app.world.resource::<Gallery>();
        (
            gallery.root.expect("the gallery root"),
            gallery.back.expect("the back control"),
        )
    };
    let root_pose = *app.world.get::<Transform>(root).expect("the gallery pose");
    let back_pose = *app.world.get::<Transform>(back).expect("the back pose");
    let local = root_pose.rotation.inverse() * (back_pose.translation - root_pose.translation);

    assert!(
        local.x.abs() < 1e-5,
        "back is horizontally centered: {local:?}"
    );
    assert!(
        local.y < -0.3,
        "back stays along the bottom edge: {local:?}"
    );
}

#[test]
fn the_laser_hover_shows_a_balls_size_speed_and_description() {
    let mut app = gallery_app();
    open(&mut app.world);
    *app.world.resource_mut::<CubePose>() = CubePose {
        translation: Vec3::ZERO,
        rotation: draclyn::Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    };
    let (root, center) = {
        let gallery = app.world.resource::<Gallery>();
        let display = gallery
            .displays
            .iter()
            .find(|display| display.item == GalleryItem::Ball(BallType::Standard))
            .expect("the standard ball display");
        (gallery.root.expect("the gallery root"), display.center)
    };
    let panel = app.world.resource::<Gallery>().info_panel.unwrap();
    assert!(
        app.world.get::<draclyn::Visibility>(panel).is_some(),
        "the info panel stays out of the way until an item is hovered"
    );
    let root_pose = *app.world.get::<Transform>(root).expect("the gallery pose");
    let target = root_pose.translation + root_pose.rotation * center;
    let mut aim = app.world.resource_mut::<Aim>();
    aim.muzzle = target + root_pose.rotation * Vec3::Z * 0.4;
    aim.dir = -(root_pose.rotation * Vec3::Z);
    aim.armed = true;
    drop(aim);

    hover(&mut app.world);
    refresh(&mut app.world);
    assert!(
        app.world.get::<draclyn::Visibility>(panel).is_none(),
        "hover brings up the info panel"
    );

    assert_eq!(
        app.world.resource::<Gallery>().hovered,
        Some(GalleryItem::Ball(BallType::Standard))
    );
    let info = app.world.resource::<Gallery>().info.expect("the info line");
    let text = &app.world.get::<draclyn::UiText>(info).unwrap().content;
    assert!(text.contains("WHITE BALL"), "{text}");
    assert!(text.contains("DIAMETER 42 MM"), "{text}");
    assert!(text.contains("SPEED 1.8 M/S"), "{text}");
}

#[test]
fn an_unlocked_ball_description_does_not_say_it_is_enabled() {
    let mut app = gallery_app();
    app.world.resource_mut::<Meta>().profile.arcade_finishes = 2;
    open(&mut app.world);
    world_hover(&mut app, GalleryItem::Ball(BallType::Drift));

    let info = app.world.resource::<Gallery>().info.expect("the info line");
    let text = &app.world.get::<draclyn::UiText>(info).unwrap().content;
    assert!(text.contains("DRIFT"), "{text}");
    assert!(
        !text.lines().any(|line| line == "ENABLED"),
        "an unlocked ball's description does not carry a status line: {text}"
    );
}

#[test]
fn the_info_panel_follows_the_hovered_exhibit() {
    let mut app = gallery_app();
    *app.world.resource_mut::<CubePose>() = CubePose {
        translation: Vec3::new(0.35, 0.12, -0.2),
        rotation: draclyn::Quat::from_rotation_y(0.85),
        ..CubePose::default()
    };
    open(&mut app.world);

    let near = |app: &mut App, item| {
        world_hover(app, item);
        let gallery = app.world.resource::<Gallery>();
        let display = gallery
            .displays
            .iter()
            .find(|display| display.item == item)
            .expect("the hovered display");
        let expected = info_position(display);
        let panel = *app
            .world
            .get::<Transform>(gallery.info_panel.expect("the info panel"))
            .expect("the info panel pose");
        (display.center, expected, panel)
    };

    let (ball, ball_expected, ball_panel) = near(&mut app, GalleryItem::Ball(BallType::Standard));
    assert!(
        (ball_panel.translation - ball_expected).length() < 1e-5,
        "the panel takes its place above the hovered ball"
    );
    assert!(
        (ball_panel.translation.x - ball.x).abs() < 1e-5,
        "the panel is centered above the hovered ball"
    );
    assert!(
        ball_panel.translation.y > ball.y,
        "the panel sits above the hovered ball"
    );
    assert!(
        ball_panel.translation.z >= INFO_Z,
        "the panel floats in front of the gallery plane so nothing clips its face"
    );
    assert_eq!(
        app.world
            .get::<draclyn::UiPresenter>(app.world.resource::<Gallery>().info_panel.unwrap())
            .expect("the info presenter")
            .group,
        draclyn::RenderGroup::overlay(50),
        "the hover card composes after the world with a cleared depth range"
    );
    assert_eq!(
        ball_panel.rotation,
        draclyn::Quat::IDENTITY,
        "the panel uses the gallery interface's own initial orientation"
    );

    app.world.resource_mut::<Aim>().head = Vec3::new(0.8, 1.35, 0.2);
    world_hover(&mut app, GalleryItem::Ball(BallType::Standard));
    let turned = *app
        .world
        .get::<Transform>(app.world.resource::<Gallery>().info_panel.unwrap())
        .expect("the info panel pose");
    assert_eq!(
        turned.rotation, ball_panel.rotation,
        "head movement does not turn the panel"
    );
    let frozen = turned.rotation;
    app.world.resource_mut::<CubePose>().rotation = draclyn::Quat::from_rotation_y(1.7);
    world_hover(&mut app, GalleryItem::Ball(BallType::Standard));
    let after_container_turn = *app
        .world
        .get::<Transform>(app.world.resource::<Gallery>().info_panel.unwrap())
        .expect("the info panel pose");
    assert_eq!(
        after_container_turn.rotation, frozen,
        "container movement does not turn the panel"
    );

    let (other_ball, device_expected, device_panel) =
        near(&mut app, GalleryItem::Ball(BallType::Draclyn));
    assert!(
        (device_panel.translation - device_expected).length() < 1e-5,
        "moving the hover moves the panel to the new exhibit"
    );
    assert!(
        (device_panel.translation.x - other_ball.x).abs() < 1e-5,
        "the panel is centered above the other ball too"
    );
    assert_ne!(
        ball_panel.translation, device_panel.translation,
        "the panel is attached to the hovered exhibit rather than a fixed screen position"
    );
}

#[test]
fn locked_items_show_a_lock_and_their_own_secret_description() {
    let mut app = gallery_app();
    open(&mut app.world);
    world_hover(&mut app, GalleryItem::Ball(BallType::Pebble));
    let info = app.world.resource::<Gallery>().info.unwrap();
    let text = &app.world.get::<draclyn::UiText>(info).unwrap().content;
    assert!(text.contains("LOCKED"), "{text}");
    assert!(text.contains("ONE ARCADE FINISH"), "{text}");
    assert!(!text.contains("DIAMETER"), "a locked ball reveals no stats");

    world_hover(&mut app, GalleryItem::Ball(BallType::Dart));
    let text = &app.world.get::<draclyn::UiText>(info).unwrap().content;
    assert!(text.contains("UNLOCK CONDITION UNKNOWN"), "{text}");
    assert!(!text.contains("FINISH 3"), "{text}");
}

fn world_hover(app: &mut App, item: GalleryItem) {
    app.world.resource_mut::<Gallery>().hovered = Some(item);
    refresh(&mut app.world);
}

#[test]
fn choosing_a_ball_equips_it_immediately() {
    let mut app = gallery_app();
    {
        let mut meta = app.world.resource_mut::<Meta>();
        meta.profile.title_cleared = true;
    }
    let flying = {
        let mut sim = app.world.resource_mut::<Game>();
        sim.0.balls.push(Ball::with_ball_type(
            7,
            Vec3::ZERO,
            Vec3::Z,
            BallType::Standard,
        ));
        sim.0.balls[0].id
    };
    let entity = crate::game::balls::spawn(
        &mut app.world,
        flying,
        Vec3::ZERO,
        Vec3::Z,
        BallType::Standard,
    );
    open(&mut app.world);

    let button = |app: &App, item| {
        app.world
            .resource::<Gallery>()
            .displays
            .iter()
            .find(|display| display.item == item)
            .and_then(|display| display.button)
            .map(|button| button.cube)
            .unwrap()
    };

    let draclyn_ball = button(&app, GalleryItem::Ball(BallType::Draclyn));
    super::super::block_ui::press_for_test(&mut app.world, draclyn_ball);
    update(&mut app.world);
    assert_eq!(
        app.world.resource::<Meta>().profile.selected_ball,
        BallType::Draclyn
    );
    assert_eq!(app.world.resource::<Game>().0.ball_type, BallType::Draclyn);
    let sim_ball = app
        .world
        .resource::<Game>()
        .0
        .balls
        .iter()
        .find(|ball| ball.id == flying)
        .expect("the flying ball stays in the run");
    assert_eq!(sim_ball.ball_type, BallType::Draclyn);
    assert_eq!(sim_ball.diameter, BallType::Draclyn.diameter());
    assert_eq!(sim_ball.speed, BallType::Draclyn.speed());
    assert_eq!(
        app.world.get::<crate::game::balls::BallVisual>(entity),
        Some(&crate::game::balls::BallVisual(BallType::Draclyn)),
        "the ball already out adopts the selected model"
    );
    let mesh = app
        .world
        .get::<draclyn::Mesh3D>(entity)
        .expect("the flying ball's model");
    let radius = mesh
        .vertices
        .iter()
        .map(|vertex| Vec3::from(vertex.position).length())
        .fold(0.0, f32::max);
    assert!(
        (radius - BallType::Draclyn.diameter() * 0.5).abs() < 1e-5,
        "the model takes the selected ball's diameter: {radius}"
    );
    assert_eq!(
        app.world
            .get::<draclyn::Collider3D>(entity)
            .expect("the flying ball's collider")
            .shape,
        draclyn::ColliderShape3D::Ball(BallType::Draclyn.diameter() * 0.5),
        "the body remains the model the player sees"
    );
    assert!(
        app.world.get_entity(draclyn_ball).is_err(),
        "the selected item's button is removed after the hit"
    );
    assert!(
        app.world
            .resource::<Gallery>()
            .displays
            .iter()
            .find(|display| display.item == GalleryItem::Ball(BallType::Standard))
            .unwrap()
            .button
            .is_some(),
        "the previously equipped ball regains its button"
    );
}
