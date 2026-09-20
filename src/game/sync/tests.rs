//! What the frame draws: the aim line's shape and dressing, and the gun's rack.

use super::*;
use draclyn::ecs::prelude::Entity;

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

#[test]
fn the_line_wears_the_width_and_brightness_the_player_chose() {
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
        hud: segment,
        aim_line: vec![segment],
        barrel: segment,
        magazine: Vec::new(),
        flight_marks: Vec::new(),
        light: segment,
        impact_lights: Vec::new(),
        laser_beams: Vec::new(),
    };
    let root = gun_at(Vec3::ZERO);
    let path = [Vec3::new(0.0, 0.0, -0.4), Vec3::new(0.0, 0.0, -5.0)];
    let options = crate::sim::Options {
        aim_width: crate::sim::options::AimWidth::Thick,
        aim_brightness: crate::sim::options::AimBrightness::Dim,
        ..Default::default()
    };

    draw_aim_line(&mut world, &refs, &root, &path, false, &options);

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

#[test]
fn the_magazine_empties_as_the_stream_fires_and_fills_again() {
    let mut world = World::new();
    world.insert_resource(Game(crate::sim::Sim::new(1)));
    world.insert_resource(Aim {
        tracked: true,
        ..Default::default()
    });
    let balls: Vec<Entity> = (0..MAGAZINE_VISIBLE)
        .map(|_| world.spawn(Transform::default()).id())
        .collect();
    let refs = RigRefs {
        origin: balls[0],
        camera: balls[0],
        gun: balls[0],
        hud: balls[0],
        aim_line: Vec::new(),
        barrel: balls[0],
        magazine: balls.clone(),
        flight_marks: Vec::new(),
        light: balls[0],
        impact_lights: Vec::new(),
        laser_beams: Vec::new(),
    };
    let shown = |world: &mut World| -> usize {
        balls
            .iter()
            .filter(|entity| {
                world
                    .get::<Transform>(**entity)
                    .is_some_and(|transform| transform.scale.x > 0.0)
            })
            .count()
    };

    {
        let mut game = world.resource_mut::<Game>();
        game.0.field.clear();
        game.0.magazine = 5;
    }
    sync_magazine(&mut world, &refs);
    assert_eq!(shown(&mut world), 5, "five balls, five balls on the gun");

    {
        let mut game = world.resource_mut::<Game>();
        game.0.magazine = 5;
        assert!(game.0.fire(Vec3::new(0.0, 1.3, -0.35), Vec3::NEG_Z));
        // Two of the five have left the muzzle already.
        game.0.pending = 3;
    }
    sync_magazine(&mut world, &refs);
    assert_eq!(shown(&mut world), 3, "the rack empties as the stream fires");
}

#[test]
fn the_pad_lights_one_marker_per_ball_in_the_air() {
    let mut world = World::new();
    let mut game = crate::sim::Sim::new(1);
    game.field.clear();
    game.balls.push(crate::sim::balls::Ball::new(
        Vec3::new(0.0, 1.5, -1.0),
        Vec3::NEG_Z,
        12.0,
    ));
    game.balls.push(crate::sim::balls::Ball::new(
        Vec3::new(0.5, 1.5, -2.0),
        Vec3::NEG_Z,
        12.0,
    ));
    world.insert_resource(Game(game));
    let marks: Vec<Entity> = (0..FLIGHT_MARKS)
        .map(|_| {
            world
                .spawn(Transform {
                    scale: Vec3::ZERO,
                    ..Default::default()
                })
                .id()
        })
        .collect();
    let refs = RigRefs {
        origin: marks[0],
        camera: marks[0],
        gun: marks[0],
        hud: marks[0],
        aim_line: Vec::new(),
        barrel: marks[0],
        magazine: Vec::new(),
        flight_marks: marks.clone(),
        light: marks[0],
        impact_lights: Vec::new(),
        laser_beams: Vec::new(),
    };
    let lit = |world: &mut World| -> usize {
        marks
            .iter()
            .filter(|entity| {
                world
                    .get::<Transform>(**entity)
                    .is_some_and(|transform| transform.scale.x > 0.0)
            })
            .count()
    };

    sync_flight_marks(&mut world, &refs);
    assert_eq!(lit(&mut world), 2, "two balls out, two markers lit");

    world.resource_mut::<Game>().0.balls.clear();
    sync_flight_marks(&mut world, &refs);
    assert_eq!(lit(&mut world), 0, "and the row goes out when they come home");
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
