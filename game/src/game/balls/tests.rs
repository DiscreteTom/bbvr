use super::*;
use crate::sim::tuning::CUBE_HALF;
use crate::sim::{Ball, Phase, Sim};
use draclyn::ecs::prelude::World;

fn world_with_pose() -> World {
    let mut world = World::new();
    world.insert_resource(Balls::default());
    world
}

#[test]
fn a_ball_is_a_body_at_the_muzzle_it_was_fired_from() {
    let mut world = world_with_pose();
    let muzzle = Vec3::new(0.0, 0.0, -CUBE_HALF - 0.3);
    let entity = spawn(&mut world, 7, muzzle, Vec3::Z, BallType::Standard);

    let body = world.get::<RigidBody3D>(entity).expect("a body");
    assert_eq!(body.body_type, RigidBodyType3D::Dynamic);
    assert!(body.lock_rotation, "a ball never spins");
    assert!(body.ccd, "and never steps past a face unnoticed");
    let velocity = body.initial_linear_velocity;
    assert!(
        velocity.z > 0.0 && (velocity.length() - BallType::Standard.speed()).abs() < 1e-5,
        "launched along the shot at the ball's own speed: {velocity:?}"
    );

    let radius = BallType::Standard.diameter() * 0.5;
    let collider = world.get::<Collider3D>(entity).expect("a collider");
    assert_eq!(collider.shape, ColliderShape3D::Ball(radius));
    assert_eq!(collider.friction, 0.0);
    assert_eq!(collider.restitution, 1.0);
    assert_eq!(collider.mask, ball_mask());
    assert!(
        world.get::<FixedStepInterpolation>(entity).is_some(),
        "a ball renders from the interpolated pose, not the stepped one"
    );
    assert!(
        world.get::<crate::game::trails::Trail3D>(entity).is_some(),
        "and leaves a trail through the path it flies"
    );

    let transform = world.get::<Transform>(entity).expect("a place");
    assert!(
        (transform.translation - muzzle).length() < 1e-5,
        "the ball starts at the muzzle, in the cube's own space"
    );
    assert_eq!(world.resource::<Balls>().entity(7), Some(entity));
}

#[test]
fn a_ball_that_comes_home_leaves_nothing_behind() {
    let mut world = world_with_pose();
    let entity = spawn(&mut world, 1, Vec3::ZERO, Vec3::Z, BallType::Standard);
    despawn(&mut world, 1);
    assert!(world.get_entity(entity).is_err());
    assert_eq!(world.resource::<Balls>().entity(1), None);
}

#[test]
fn every_ball_model_is_only_its_coloured_sphere() {
    let mut world = World::new();
    for ball in BallType::ALL {
        let entity = spawn_display(&mut world, ball, Vec3::ZERO);
        assert_eq!(
            world.get::<Mesh3D>(entity).expect("the ball sphere").color,
            ball_color(ball)
        );
        assert!(
            world.get::<draclyn::Children>(entity).is_none(),
            "{ball:?} has no decoration around its sphere"
        );

        dim_interface_ball(&mut world, entity, ball);
        assert!(
            world.get::<draclyn::Children>(entity).is_none(),
            "{ball:?} does not grow decoration while recalled"
        );

        let recalled = spawn_recalled(&mut world, ball, Vec3::ZERO);
        assert_eq!(
            world
                .get::<Mesh3D>(recalled)
                .expect("the recalled sphere")
                .color,
            recalled_ball_color(ball)
        );
        assert!(
            world.get::<draclyn::Children>(recalled).is_none(),
            "{ball:?}'s pickup return is only its sphere"
        );
    }
}

#[test]
fn a_ball_dims_only_once_it_is_on_its_way_home() {
    let mut world = world_with_pose();
    let mut sim = Sim::new(1);
    sim.balls.push(Ball::with_ball_type(
        7,
        Vec3::ZERO,
        Vec3::Z,
        BallType::Standard,
    ));
    world.insert_resource(Game(sim));
    let entity = spawn(&mut world, 7, Vec3::ZERO, Vec3::Z, BallType::Standard);

    let bright = world.get::<Mesh3D>(entity).expect("the ball mesh").color;
    world.resource_mut::<Game>().0.balls[0].phase = Phase::Home;
    update_recall_look(&mut world);
    let dim = world.get::<Mesh3D>(entity).expect("the ball mesh").color;
    assert!(dim.r < bright.r && dim.g < bright.g && dim.b < bright.b);
    assert_eq!(dim, recalled_ball_color(BallType::Standard));

    world.resource_mut::<Game>().0.balls[0].phase = Phase::Inside;
    update_recall_look(&mut world);
    assert_eq!(
        world.get::<Mesh3D>(entity).expect("the ball mesh").color,
        bright,
        "only the returned leg wears the dimmed colour"
    );
}

#[test]
fn the_speed_is_checked_twice_a_second() {
    let mut check = SpeedCheck::new();
    let dt = 1.0 / 60.0;
    let mut checks = 0;
    for _ in 0..600 {
        if check.tick(dt) {
            checks += 1;
        }
    }
    assert_eq!(checks, 20, "ten seconds of flight, two checks a second");
}

/// A ball on its way home leaves the container flying the way it arrived, and is
/// bent onto the run at the gun a little at a time rather than turned on the
/// spot: that is the difference between a corner in its path and a curve.
#[test]
fn a_ball_leaving_the_container_is_bent_round_onto_the_gun() {
    let launch = Vec3::Z;
    let way = Vec3::X;
    let corner = launch.angle_between(way);
    let bend = |along: f32| {
        let mut coming = ComingHome::leaving(launch);
        coming.turn(way, HOME_TURN_SECS * along)
    };

    assert_eq!(
        bend(0.0),
        launch,
        "the bend starts from the flight the ball arrived on"
    );
    assert!(
        bend(1.0).angle_between(way) < 1e-4,
        "and ends on the run at the gun: {:?}",
        bend(1.0)
    );

    // Eased in and out: a tenth of the way through the bend has turned a
    // fraction of the corner, and no single step of it is a corner of its own.
    let early = launch.angle_between(bend(0.1)).abs();
    assert!(
        early < corner * 0.05,
        "a tenth of the way round is {early} rad of a {corner} rad corner"
    );
    let mut last = launch;
    for step in 1..=24 {
        let now = bend(step as f32 / 24.0);
        let turned = last.angle_between(now);
        assert!(
            turned < corner * 0.15,
            "step {step} of the bend turns {turned} rad of {corner}"
        );
        assert!(
            now.angle_between(launch) >= last.angle_between(launch) - 1e-4,
            "and it never turns back"
        );
        last = now;
    }
}

/// A ball that has to turn right about — the gun directly behind the way it is
/// flying — still comes round onto it, and keeps flying the whole way round
/// rather than stopping dead on the spot.
#[test]
fn a_ball_turned_right_about_still_finds_its_way_home() {
    let mut coming = ComingHome::leaving(Vec3::Z);
    let mut last = Vec3::Z;
    for _ in 1..=24 {
        let now = coming.turn(Vec3::NEG_Z, HOME_TURN_SECS / 24.0);
        assert!(
            (now.length() - 1.0).abs() < 1e-4,
            "the ball is flying somewhere the whole way round: {now:?}"
        );
        assert!(
            last.angle_between(now) < 0.5,
            "and never jumps: {last:?} to {now:?}"
        );
        last = now;
    }
    assert!(
        last.angle_between(Vec3::NEG_Z) < 1e-3,
        "and it comes round onto the gun: {last:?}"
    );
}

/// What the player sees is the ball the physics world flies: the mesh and the
/// collider are the same sphere.
///
/// A UV sphere's vertices sit on its radius, but its flat faces are chords
/// inside it, so a coarse one reads as a ball smaller than the collider that
/// bounces it. The mesh is fine enough that the worst direction is within a
/// couple of percent of the collider — under half a millimetre for every ball
/// in the catalogue.
#[test]
fn the_drawn_ball_keeps_the_collider_it_flew_with() {
    for ball in BallType::ALL {
        let radius = ball.diameter() * 0.5;
        let mesh = ball_mesh(ball, radius);

        let mut nearest = f32::MAX;
        let mut farthest = 0.0f32;
        for vertex in &mesh.vertices {
            let at = Vec3::from(vertex.position).length();
            nearest = nearest.min(at);
            farthest = farthest.max(at);
        }
        assert!(
            (nearest - radius).abs() < 1e-5 && (farthest - radius).abs() < 1e-5,
            "{ball:?} is drawn between {nearest} and {farthest} m for a {radius} m collider"
        );

        // The closest a face plane comes to the centre: the worst the drawn
        // silhouette can read against the perfect sphere the collider is.
        let mut insphere = f32::MAX;
        for triangle in mesh.indices.chunks_exact(3) {
            let at = |i: u32| Vec3::from(mesh.vertices[i as usize].position);
            let (a, b, c) = (at(triangle[0]), at(triangle[1]), at(triangle[2]));
            let normal = (b - a).cross(c - a).normalize_or_zero();
            if normal != Vec3::ZERO {
                insphere = insphere.min(normal.dot(a).abs());
            }
        }
        assert!(
            insphere > radius * 0.98,
            "{ball:?} is drawn {:.1}% of its {} m collider: the mesh is too coarse",
            100.0 * insphere / radius,
            radius
        );
    }
}
