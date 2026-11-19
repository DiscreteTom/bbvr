//! Gallery behaviour tests.

use super::*;
use crate::game::components::{Aim, CubePose, Game};
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::game::tuning::EYE_HEIGHT;
use crate::sim::options::Language;
use crate::sim::{Ball, BallType, GalleryItem, GunType, Sim};
use draclyn::{App, Camera, InputModule, InputState, SceneModule, Time, Transform, UiModule, Vec3};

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
fn the_gallery_has_a_slot_for_every_ball_gun_and_device() {
    let mut app = gallery_app();
    open(&mut app.world);

    let gallery = app.world.resource::<Gallery>();
    assert_eq!(gallery.displays.len(), GalleryItem::all().len());
    for expected in GalleryItem::all() {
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
            .all(|display| app.world.get_entity(display.model).is_ok()),
        "every display has a world model"
    );
    for display in &gallery.displays {
        match display.item.section() {
            crate::sim::GallerySection::Balls => assert!(display.center.x < -0.2),
            crate::sim::GallerySection::Guns => {
                assert!((-0.2..=0.2).contains(&display.center.x))
            }
            crate::sim::GallerySection::Devices => assert!(display.center.x > 0.2),
        }
    }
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
        let expected = matches!(
            item,
            GalleryItem::Ball(BallType::Standard)
                | GalleryItem::Gun(GunType::Standard)
                | GalleryItem::Device(DeviceKind::Pickup)
        );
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
    for item in [
        GalleryItem::Ball(BallType::Standard),
        GalleryItem::Gun(GunType::Standard),
        GalleryItem::Device(DeviceKind::Pickup),
    ] {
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
fn choosing_content_equips_it_and_device_buttons_toggle() {
    let mut app = gallery_app();
    {
        let mut meta = app.world.resource_mut::<Meta>();
        meta.profile.arcade_finishes = 2;
        meta.profile.title_cleared = true;
        meta.profile.laser_enabled = true;
        meta.profile.scrambler_enabled = true;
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

    let laser = button(&app, GalleryItem::Device(DeviceKind::Laser));
    super::super::block_ui::press_for_test(&mut app.world, laser);
    update(&mut app.world);
    assert!(!app.world.resource::<Meta>().profile.laser_enabled);
    assert!(!app.world.resource::<Game>().0.devices.laser);
    assert!(!app.world.resource::<Meta>().profile.laser_enabled);
}
