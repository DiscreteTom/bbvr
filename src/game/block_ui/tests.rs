use super::*;
use crate::game::components::Aim;
use draclyn::{InputState, MouseButton, UiText};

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
        block_color(1)
    );
    assert_eq!(
        world.get::<UiText>(made.label).expect("label").content,
        Key::Back.tr(crate::game::i18n::language_of(&world))
    );
    let mut meshes = QueryState::<(Entity, &ChildOf, &Mesh3D)>::new(&mut world);
    assert_eq!(
        meshes
            .iter(&world)
            .filter(|(_, child, mesh)| { child.0 == root && mesh.texture.is_some() && mesh.unlit })
            .count(),
        3
    );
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
    let mut input = InputState::default();
    input.mouse_buttons.press(MouseButton::Left);
    world.insert_resource(input);

    update(&mut world, 0.01);
    assert!(shot_in_flight(&world), "the trigger sends one ball out");
    update(&mut world, 0.1);
    update(&mut world, 0.1);

    assert_eq!(take_pressed(&mut world), Some(made.cube));
    assert!(!shot_in_flight(&world), "the hit spends the ball");
}
