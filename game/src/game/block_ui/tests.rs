use super::*;
use crate::game::components::{Aim, Game, PreferredHand};
use crate::game::controller_map::XrActions;
use crate::game::i18n::Key;
use crate::game::tuning::{
    block_size, HOVER_TEXT_PULSE_PEAK, HOVER_TEXT_PULSE_PEAK_AT, HOVER_TEXT_PULSE_SECS,
};
use crate::sim::{BallType, Sim};
use draclyn::{
    I18nKey, Mesh3D, Time, UiText, XrControllerInput, XrFrame, XrHand, XrRuntime, XrSessionState,
    XrTracker,
};

#[test]
fn a_button_is_a_one_hit_point_cube_with_text_and_three_numbers() {
    let mut world = World::new();
    let root = world.spawn(Transform::default()).id();
    open(&mut world, root);
    let tile = number_tile();
    let made = button(&mut world, root, Vec3::ZERO, &tile, Key::Back);
    assert!(world.get::<BlockButton>(made.cube).is_some());
    assert_eq!(
        world.get::<Mesh3D>(made.cube).expect("cube").color,
        action_color(Key::Back)
    );
    assert_eq!(
        world.get::<UiText>(made.label).expect("label").content,
        Key::Back.tr(crate::game::i18n::language_of(&world))
    );
    assert!(made.hp.iter().all(|number| world
        .get::<Mesh3D>(*number)
        .is_some_and(|mesh| mesh.texture.is_some() && mesh.unlit)));
}

#[test]
fn a_ray_finds_the_nearest_button_in_parent_space() {
    let mut world = World::new();
    let root = world
        .spawn(Transform {
            translation: Vec3::new(0.0, 1.5, -1.0),
            rotation: Quat::from_rotation_z(core::f32::consts::FRAC_PI_4),
            ..Default::default()
        })
        .id();
    open(&mut world, root);
    let tile = number_tile();
    let made = button(&mut world, root, Vec3::ZERO, &tile, Key::Back);
    world.insert_resource(Aim {
        muzzle: Vec3::new(0.0, 1.5, 0.0),
        dir: Vec3::NEG_Z,
        ..Default::default()
    });
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });

    let (target, side) = target(&mut world).expect("the button is under the ray");
    assert_eq!(side, block_size());
    assert!((target.translation - Vec3::new(0.0, 1.5, -1.0)).length() < 1e-4);
    assert_eq!(
        target.rotation,
        Quat::from_rotation_z(core::f32::consts::FRAC_PI_4)
    );
    assert!(hit_segment(
        &mut world,
        Vec3::new(0.0, 1.5, 0.0),
        Vec3::new(0.0, 1.5, -2.0)
    )
    .is_some_and(|(hit, _)| hit == made.cube));
}

#[test]
fn the_trigger_fires_one_ball_and_a_hit_selects_the_control() {
    let mut world = World::new();
    let root = world
        .spawn(Transform {
            translation: Vec3::new(0.0, 1.5, -1.0),
            ..Default::default()
        })
        .id();
    open(&mut world, root);
    let tile = number_tile();
    let made = button(&mut world, root, Vec3::ZERO, &tile, Key::Back);
    world.insert_resource(Aim {
        muzzle: Vec3::new(0.0, 1.5, 0.0),
        dir: Vec3::NEG_Z,
        ..Default::default()
    });
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });
    let mut input = XrControllerInput::default();
    input.trigger = 1.0;
    let mut frame = XrFrame::default();
    frame
        .controller_input
        .insert(XrTracker::Hand(XrHand::Right), input);
    let mut runtime = XrRuntime::default();
    runtime.state = XrSessionState::Focused;
    runtime.frame = Some(frame);
    world.insert_resource(XrActions::default());
    world.insert_resource(runtime);

    update(&mut world, 0.01);
    assert!(shot_in_flight(&world), "the trigger sends one ball out");
    update(&mut world, 0.1);
    update(&mut world, 0.1);

    assert_eq!(take_pressed(&mut world), Some(made.cube));
    assert!(
        shot_in_flight(&world),
        "the hit starts the ball's return instead of deleting it"
    );
    let returning = world
        .resource::<BlockUi>()
        .shot
        .as_ref()
        .expect("a returning shot")
        .entity;
    assert!(
        world
            .get::<Mesh3D>(returning)
            .expect("the returning ball")
            .color
            .r
            < 0.7,
        "the hit ball takes the recalled colour"
    );

    update(&mut world, MENU_RETURN_SECS + 0.01);
    assert!(!shot_in_flight(&world), "the ball comes home after the hit");
}

#[test]
fn taking_the_gun_does_not_fire_the_helper_screen_ball() {
    let mut world = World::new();
    let root = world.spawn(Transform::default()).id();
    open(&mut world, root);
    world.insert_resource(Aim::default());
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });
    world.insert_resource(PreferredHand::default());
    world.insert_resource(XrActions::default());

    let mut input = XrControllerInput::default();
    input.trigger = 1.0;
    let mut frame = XrFrame::default();
    frame
        .controller_input
        .insert(XrTracker::Hand(XrHand::Left), input);
    let mut runtime = XrRuntime::default();
    runtime.state = XrSessionState::Focused;
    runtime.frame = Some(frame);
    world.insert_resource(runtime);

    let took_gun = crate::game::aim::take_gun(&mut world);
    update_after_handover(&mut world, 0.01, took_gun);

    assert!(took_gun, "the helper screen can hand the gun over");
    assert_eq!(world.resource::<PreferredHand>().0, XrHand::Left);
    assert!(
        !shot_in_flight(&world),
        "the handover pull does not also fire at a helper control"
    );
}

#[test]
fn a_helper_screen_uses_the_one_ball_readout_on_the_gun() {
    let mut world = World::new();
    let root = world.spawn(Transform::default()).id();
    open(&mut world, root);
    world.insert_resource(Aim {
        muzzle: Vec3::ZERO,
        dir: Vec3::Z,
        ..Default::default()
    });
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });
    world.insert_resource(Game(Sim::new(1)));
    let gun = world.spawn(Transform::default()).id();
    let counter = crate::game::magazine::spawn(&mut world, gun).unwrap();
    world.insert_resource(counter);

    crate::game::magazine::update(&mut world, 0.0);
    assert_eq!(
        world.resource::<crate::game::magazine::Magazine>().shown(),
        Some((1, 1)),
        "a helper screen starts with its one interface ball loaded"
    );

    let mut input = XrControllerInput::default();
    input.trigger = 1.0;
    let mut frame = XrFrame::default();
    frame
        .controller_input
        .insert(XrTracker::Hand(XrHand::Right), input);
    let mut runtime = XrRuntime::default();
    runtime.state = XrSessionState::Focused;
    runtime.frame = Some(frame);
    world.insert_resource(XrActions::default());
    world.insert_resource(runtime);

    update(&mut world, 0.01);
    crate::game::magazine::update(&mut world, 0.0);
    assert!(shot_in_flight(&world));
    assert_eq!(
        world.resource::<crate::game::magazine::Magazine>().shown(),
        Some((0, 1)),
        "the helper ball leaves the one-ball magazine"
    );

    update(&mut world, MENU_MISS_SECS + 0.01);
    update(&mut world, MENU_RETURN_SECS + 0.01);
    crate::game::magazine::update(&mut world, 0.0);
    assert!(!shot_in_flight(&world));
    assert_eq!(
        world.resource::<crate::game::magazine::Magazine>().shown(),
        Some((1, 1)),
        "the helper ball reloads the gun when it comes home"
    );
}

#[test]
fn a_helper_screen_ball_wears_the_selected_catalogue_model() {
    let mut world = World::new();
    let root = world.spawn(Transform::default()).id();
    open(&mut world, root);
    world.insert_resource(Game(Sim::with_ball(1, BallType::Draclyn)));
    world.insert_resource(Aim {
        muzzle: Vec3::ZERO,
        dir: Vec3::Z,
        ..Default::default()
    });
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });
    let mut input = XrControllerInput::default();
    input.trigger = 1.0;
    let mut frame = XrFrame::default();
    frame
        .controller_input
        .insert(XrTracker::Hand(XrHand::Right), input);
    let mut runtime = XrRuntime::default();
    runtime.state = XrSessionState::Focused;
    runtime.frame = Some(frame);
    world.insert_resource(XrActions::default());
    world.insert_resource(runtime);

    update(&mut world, 0.01);

    let ball = world
        .resource::<BlockUi>()
        .shot
        .as_ref()
        .expect("the helper screen's ball")
        .entity;
    assert_eq!(
        world.get::<crate::game::balls::BallVisual>(ball),
        Some(&crate::game::balls::BallVisual(BallType::Draclyn))
    );
    let mesh = world.get::<Mesh3D>(ball).expect("the helper ball mesh");
    let radius = mesh
        .vertices
        .iter()
        .map(|vertex| Vec3::from(vertex.position).length())
        .fold(0.0, f32::max);
    assert!(
        (radius - BallType::Draclyn.diameter() * 0.5).abs() < 1e-5,
        "the gallery and helper screens fire the equipped model: {radius}"
    );
}

#[test]
fn helper_cubes_float_and_rock_like_the_main_menu() {
    let mut world = World::new();
    let root = world.spawn(Transform::default()).id();
    open(&mut world, root);
    world.insert_resource(Time::default());
    let tile = number_tile();
    let made = button(&mut world, root, Vec3::ZERO, &tile, Key::Back);

    update(&mut world, 0.0);
    let still = *world.get::<Transform>(made.cube).expect("the cube");
    let label = world
        .get::<ChildOf>(made.label)
        .expect("the label has a presenter")
        .0;
    let label_still = *world.get::<Transform>(label).expect("the label");

    world.resource_mut::<Time>().elapsed_secs = 2.7;
    update(&mut world, 0.0);
    let moving = *world.get::<Transform>(made.cube).expect("the cube");
    let label_moving = *world.get::<Transform>(label).expect("the label");

    assert!(
        (moving.translation.y - still.translation.y).abs() > 0.001,
        "the cube bobs"
    );
    assert_ne!(moving.rotation, still.rotation, "and slowly turns");
    assert!(
        (label_moving.translation.y - label_still.translation.y).abs() > 0.001,
        "its word floats with it"
    );
}

#[test]
fn hovering_a_labeled_button_pulses_its_text_once_and_returns_to_rest() {
    let mut world = World::new();
    let root = world
        .spawn(Transform {
            translation: Vec3::new(0.0, 1.5, -1.0),
            ..Default::default()
        })
        .id();
    open(&mut world, root);
    world.insert_resource(Time::default());
    world.insert_resource(Aim {
        muzzle: Vec3::new(0.0, 1.5, 0.0),
        dir: Vec3::NEG_Z,
        ..Default::default()
    });
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });
    let made = button(&mut world, root, Vec3::ZERO, &number_tile(), Key::Settings);
    let label_scale_x = |world: &World| {
        world
            .get::<Transform>(made.presenter)
            .expect("the label presenter")
            .scale
            .x
    };

    update(&mut world, 0.0);
    assert!((label_scale_x(&world) - 1.0).abs() < 1e-5);

    update(&mut world, HOVER_TEXT_PULSE_SECS * HOVER_TEXT_PULSE_PEAK_AT);
    assert!(
        (label_scale_x(&world) - HOVER_TEXT_PULSE_PEAK).abs() < 1e-4,
        "the hovered word grows to its peak"
    );

    update(
        &mut world,
        HOVER_TEXT_PULSE_SECS * (1.0 - HOVER_TEXT_PULSE_PEAK_AT),
    );
    assert!(
        (label_scale_x(&world) - 1.0).abs() < 1e-5,
        "the word returns to its authored size"
    );

    update(&mut world, HOVER_TEXT_PULSE_SECS);
    assert!(
        (label_scale_x(&world) - 1.0).abs() < 1e-5,
        "continuing to hover does not restart the pulse"
    );

    world.resource_mut::<Aim>().dir = Vec3::Z;
    update(&mut world, 0.0);
    world.resource_mut::<Aim>().dir = Vec3::NEG_Z;
    update(&mut world, 0.0);
    update(&mut world, HOVER_TEXT_PULSE_SECS * HOVER_TEXT_PULSE_PEAK_AT);
    assert!(
        (label_scale_x(&world) - HOVER_TEXT_PULSE_PEAK).abs() < 1e-4,
        "leaving and hovering again replays the pulse"
    );

    set_button_visible(&mut world, made, false);
    assert!(
        (label_scale_x(&world) - 1.0).abs() < 1e-5,
        "hiding a control returns its word to rest instead of freezing mid-pulse"
    );
    set_button_visible(&mut world, made, true);
}

#[test]
fn all_three_visible_cube_faces_turn_their_numbers_to_the_player() {
    let mut world = World::new();
    let root = world.spawn(Transform::default()).id();
    open(&mut world, root);
    world.insert_resource(Time::default());
    world.insert_resource(Aim {
        head: Vec3::new(0.8, 1.45, 1.7),
        ..Default::default()
    });
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });
    let tile = number_tile();
    let made = button(
        &mut world,
        root,
        Vec3::new(0.0, 1.5, -1.0),
        &tile,
        Key::Back,
    );
    world.resource_mut::<Time>().elapsed_secs = 2.3;
    update(&mut world, 0.0);

    let button = *world.get::<BlockButton>(made.cube).expect("a button");
    let eye = Vec3::new(0.8, 1.45, 1.7);
    for number in button.0.hp {
        let transform = *world.get::<Transform>(number).expect("a number");
        let normal = transform.rotation * Vec3::Z;
        assert!(
            normal.dot(eye - transform.translation) > 0.0,
            "a number is on one of the three faces turned toward the player"
        );
    }
}

#[test]
fn the_laser_keeps_going_when_it_misses_every_cube() {
    let mut world = World::new();
    let root = world
        .spawn(Transform {
            translation: Vec3::new(0.0, 0.4, -1.0),
            ..Default::default()
        })
        .id();
    open(&mut world, root);
    let tile = number_tile();
    button(&mut world, root, Vec3::ZERO, &tile, Key::Back);
    world.insert_resource(Aim {
        muzzle: Vec3::ZERO,
        dir: Vec3::Z,
        ..Default::default()
    });
    world.insert_resource(CubePose {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        home: Vec3::ZERO,
        grab: None,
    });

    let path = laser_path(&mut world).expect("the ready laser is always drawn");

    assert_eq!(path.len(), 2);
    assert!((path[0] - Vec3::ZERO).length() < 1e-5);
    assert!(
        (path[1] - Vec3::Z * BUTTON_REACH).length() < 1e-5,
        "a miss runs its full reach instead of disappearing: {:?}",
        path[1]
    );
}
