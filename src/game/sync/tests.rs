//! What the frame draws: the aim line's shape and dressing, and which face of
//! the cube reads as the window.

use super::*;
use crate::game::spawn::{CubeParts, FaceParts};
use draclyn::ecs::prelude::Entity;
use draclyn::Vec2;

fn gun_at(origin: Vec3) -> Transform {
    Transform {
        translation: origin,
        ..Default::default()
    }
}

#[test]
fn a_line_that_hits_something_is_one_segment() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [Vec3::new(0.0, 1.6, -0.4), Vec3::new(0.0, 1.6, -5.0)];

    let segments = aim_segments(&path, &root, AIM_LINE_START, false);

    assert!(segments[0].is_some(), "the run to the block is drawn");
    assert!(
        segments[1..].iter().all(|segment| segment.is_none()),
        "a line that never bends has nothing to draw past the first run"
    );
}

fn empty_cube(entity: Entity) -> CubeParts {
    CubeParts {
        root: entity,
        faces: std::array::from_fn(|_| FaceParts {
            glass: entity,
            frame: Vec::new(),
            ribs: Vec::new(),
            wall: entity,
        }),
    }
}

/// A world with one entity standing in for every part of the view the aim line
/// needs, so the line can be drawn without a renderer.
fn world_with_one_segment() -> (World, Entity, RigRefs) {
    let mut world = World::new();
    let segment = world
        .spawn((
            Mesh3D::cuboid(
                Vec3::new(AIM_LINE_RADIUS, AIM_LINE_RADIUS, 1.0),
                AIM_LINE_COLOR,
            ),
            Transform::default(),
        ))
        .id();
    let refs = RigRefs {
        origin: segment,
        camera: segment,
        gun: segment,
        aim_line: vec![segment],
        barrel: segment,
        cube: empty_cube(segment),
        cage: crate::game::physics::RoomCage {
            faces: [segment; 6],
        },
        light: segment,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    };
    (world, segment, refs)
}

#[test]
fn the_line_wears_the_width_and_brightness_the_player_chose() {
    let (mut world, segment, refs) = world_with_one_segment();
    let root = gun_at(Vec3::ZERO);
    let path = [Vec3::new(0.0, 0.0, -0.4), Vec3::new(0.0, 0.0, -5.0)];
    let options = crate::sim::Options {
        aim_width: crate::sim::options::AimWidth::Thick,
        aim_brightness: crate::sim::options::AimBrightness::Dim,
        ..Default::default()
    };

    draw_aim_line(&mut world, &refs, &root, &path, false, false, &options);

    let transform = world.get::<Transform>(segment).expect("the segment");
    let wanted = crate::sim::options::AimWidth::Thick.radius() / AIM_LINE_RADIUS;
    assert!(
        (transform.scale.x - wanted).abs() < 1e-4,
        "a thick line is drawn thick: {} vs {wanted}",
        transform.scale.x
    );
    let dim = crate::sim::options::AimBrightness::Dim.scale();
    let colour = world.get::<Mesh3D>(segment).expect("the mesh").color;
    assert!(
        (colour.b - AIM_LINE_COLOR.b * dim).abs() < 1e-4,
        "and a dim line is drawn dim: {} vs {}",
        colour.b,
        AIM_LINE_COLOR.b * dim
    );
}

/// The aim line is the player's read on the trigger as well as on the shot: it
/// wears the room's own red while the shot would be refused, and the player's
/// brightness setting still applies to it.
#[test]
fn a_refused_shot_draws_the_line_red() {
    let (mut world, segment, refs) = world_with_one_segment();
    let root = gun_at(Vec3::ZERO);
    let path = [Vec3::new(0.0, 0.0, -0.4), Vec3::new(0.0, 0.0, -5.0)];
    let options = crate::sim::Options::default();
    let colour_of = |world: &World| world.get::<Mesh3D>(segment).expect("the mesh").color;

    draw_aim_line(&mut world, &refs, &root, &path, false, false, &options);
    let colour = colour_of(&world);
    assert!(
        colour.b > colour.r,
        "a shot into the room keeps the line's own blue: {colour:?}"
    );

    draw_aim_line(&mut world, &refs, &root, &path, false, true, &options);
    let colour = colour_of(&world);
    assert!(colour.r > colour.b, "a refused shot reads red: {colour:?}");
    let wanted = scaled(AIM_LINE_REFUSED_COLOR, options.aim_brightness.scale());
    assert!(
        (colour.r - wanted.r).abs() < 1e-4,
        "and it is the refused colour the player's brightness applies to: {colour:?}"
    );
}

#[test]
fn every_bend_in_the_line_gets_its_own_beam() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [
        Vec3::new(0.0, 1.6, -0.4),
        Vec3::new(-1.8, 1.6, -0.4),
        Vec3::new(1.8, 1.6, -0.4),
    ];

    let segments = aim_segments(&path, &root, AIM_LINE_START, false);

    let drawn: Vec<usize> = segments
        .iter()
        .enumerate()
        .filter(|(_, segment)| segment.is_some())
        .map(|(slot, _)| slot)
        .collect();
    assert_eq!(drawn, vec![0, 1], "one beam per run of the reflected line");
    let (midpoint, _, length) = segments[0].expect("the first run is drawn");
    assert!(
        (midpoint.x + 1.8 * 0.5).abs() > 1e-3,
        "the first run stops at the wall, not at the middle of it: {midpoint:?}"
    );
    assert!((length - (1.8 - AIM_LINE_START)).abs() < 1e-3, "{length}");
}

#[test]
fn the_drawn_line_starts_where_the_design_says_it_does() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [Vec3::new(0.0, 1.6, 0.0), Vec3::new(0.0, 1.6, -4.0)];

    let segments = aim_segments(&path, &root, AIM_LINE_START, false);

    let (midpoint, _, length) = segments[0].expect("something is drawn");
    let near = midpoint - Vec3::NEG_Z * (length * 0.5);
    let far = midpoint + Vec3::NEG_Z * (length * 0.5);
    assert!(
        (near.z + AIM_LINE_START).abs() < 1e-3,
        "the line starts {AIM_LINE_START} m in front of the muzzle, at {near:?}"
    );
    assert!((far.z + 4.0).abs() < 1e-3, "and runs to what it hit");
}

#[test]
fn the_line_is_hidden_once_the_trigger_is_pulled() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [Vec3::new(0.0, 1.6, -0.4), Vec3::new(0.0, 1.6, -5.0)];

    let segments = aim_segments(&path, &root, AIM_LINE_START, true);

    assert!(segments.iter().all(|segment| segment.is_none()));
}

/// Build six faces of one glass, one rib and one inner wall each, so the face
/// look can be checked without a renderer.
fn world_with_faces() -> (World, Vec<(Entity, Entity, Entity)>) {
    let mut world = World::new();
    let mut pairs = Vec::new();
    let mut parts = Vec::new();
    for _ in 0..6 {
        let glass = world
            .spawn((Mesh3D::quad(Vec2::ONE, CAGE_GLASS_COLOR).blended(),))
            .id();
        let rib = world.spawn((Transform::default(),)).id();
        let frame = world
            .spawn((
                Mesh3D::cuboid(Vec3::ONE, CUBE_FRAME_COLOR),
                Transform::default(),
            ))
            .id();
        let wall = world
            .spawn((
                Mesh3D::quad(Vec2::splat(FIELD_WALL_SIDE), FIELD_WALL_COLOR)
                    .blended()
                    .unlit(),
                Transform {
                    scale: Vec3::ZERO,
                    ..Default::default()
                },
            ))
            .id();
        pairs.push((glass, rib, wall));
        parts.push(FaceParts {
            glass,
            frame: vec![frame],
            ribs: vec![rib],
            wall,
        });
    }
    let root = world.spawn(Transform::default()).id();
    let refs = RigRefs {
        origin: root,
        camera: root,
        gun: root,
        aim_line: Vec::new(),
        barrel: root,
        cube: CubeParts {
            root,
            faces: parts.try_into().expect("six faces"),
        },
        cage: crate::game::physics::RoomCage { faces: [root; 6] },
        light: root,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    };
    world.insert_resource(refs);
    (world, pairs)
}

#[test]
fn the_window_is_the_face_that_reads_as_open() {
    let (mut world, pairs) = world_with_faces();
    let mut game = crate::sim::Sim::new(1);
    game.window = crate::sim::Face::PosY;
    world.insert_resource(Game(game));

    sync_faces(&mut world);

    let window_index = crate::sim::Face::ALL
        .iter()
        .position(|face| *face == crate::sim::Face::PosY)
        .expect("the face is in the list");
    for (index, (glass, rib, _wall)) in pairs.iter().enumerate() {
        let open = index == window_index;
        let colour = world.get::<Mesh3D>(*glass).expect("glass").color;
        if open {
            assert!(
                (colour.a - WINDOW_GLASS_ALPHA).abs() < 1e-4,
                "the window's glass is the clear one: {colour:?}"
            );
            let scale = world.get::<Transform>(*rib).expect("rib").scale;
            assert_eq!(scale, Vec3::ZERO, "and its ribs stand aside");
        } else {
            assert!(
                (colour.a - CAGE_GLASS_ALPHA).abs() < 1e-4,
                "a closed face keeps its dark glass: {colour:?}"
            );
            let scale = world.get::<Transform>(*rib).expect("rib").scale;
            assert_eq!(scale, Vec3::ONE, "and its ribs are drawn");
        }
    }
}

/// A face of the inner room the field's box has reached reads as a red wall on
/// the inside; a face with room left is put away. This is the player's view of
/// the run running out of room: one wall at a time, and all six mean the end.
#[test]
fn a_face_the_field_has_reached_reads_as_a_red_wall() {
    let (mut world, parts) = world_with_faces();
    let mut game = crate::sim::Sim::new(1);
    while !game.field.at_wall(crate::sim::Face::PosX) {
        game.field.grow_onto(crate::sim::Face::PosX);
    }
    world.insert_resource(Game(game));

    sync_faces(&mut world);

    let reached_index = crate::sim::Face::ALL
        .iter()
        .position(|face| *face == crate::sim::Face::PosX)
        .expect("the face is in the list");
    for (index, (_glass, _rib, wall)) in parts.iter().enumerate() {
        let scale = world.get::<Transform>(*wall).expect("the inner wall").scale;
        let colour = world.get::<Mesh3D>(*wall).expect("the inner wall").color;
        assert!(
            colour.a > 0.0,
            "a reached wall is drawn as a tint, not an opaque sheet: {colour:?}"
        );
        if index == reached_index {
            assert_eq!(scale, Vec3::ONE, "the wall the field has reached is out");
        } else {
            assert_eq!(scale, Vec3::ZERO, "a wall with room left is put away");
        }
    }
}
