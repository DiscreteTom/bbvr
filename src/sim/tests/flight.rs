//! Ball flight: the window, the closed faces, blocks and devices.

use super::super::devices::Device;
use super::super::face::Face;
use super::super::grid::{cell_at, cell_center, in_bounds};
use super::*;

/// The ball the round has out, if any.
fn ball(sim: &Sim) -> Option<&balls::Ball> {
    sim.balls.first()
}

#[test]
fn a_ball_can_cross_the_room_in_the_layer_around_a_full_field() {
    // The field grown out to its own wall leaves the room's outer layer clear,
    // so a ball fired along it runs the whole length of the room — past the
    // field's own room at both ends — and comes back off the room's far face.
    let mut field = Field::new();
    field.clear();
    for k in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for i in INNER_MIN..=INNER_MAX {
                field.set(i, j, k, block(50));
            }
        }
    }

    let mut rng = Rng::new(2);
    let muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    // The clear cell in front of the field's -Z face, fired across the room.
    let mut ball = ball_at(cell_center(INNER_MIN, MID, 0), Vec3::X, BallType::Standard);
    let mut events = Vec::new();

    let mut crossed_the_field = false;
    for _ in 0..2000 {
        step_ball_once(
            &mut field,
            &mut ball,
            Face::NegZ,
            muzzle,
            &mut rng,
            &mut events,
        );
        if cell_at(ball.pos).0 > INNER_MAX {
            crossed_the_field = true;
            break;
        }
    }

    assert!(
        crossed_the_field,
        "the ball never got past the field's own room: {ball:?}"
    );
    assert!(
        events.is_empty(),
        "and it met nothing on the way, because the layer is clear: {events:?}"
    );
}

#[test]
fn the_field_s_own_edge_does_not_bounce_a_ball() {
    // The field grows in the room's inner layer, and only the room's own wall
    // is a surface: the boundary of that layer is nothing at all. A ball in the
    // room's outer layer flies in through it, and back out again.
    let mut field = Field::new();
    field.clear();
    let mut rng = Rng::new(2);
    let muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let mut ball = ball_at(cell_center(MID, MID, 0), Vec3::Z, BallType::Standard);
    let mut events = Vec::new();

    let mut crossed = false;
    for _ in 0..600 {
        step_ball_once(
            &mut field,
            &mut ball,
            Face::NegZ,
            muzzle,
            &mut rng,
            &mut events,
        );
        if cell_at(ball.pos).2 >= INNER_MIN {
            crossed = true;
            break;
        }
    }

    assert!(
        crossed,
        "the ball never reached the field's own room: {ball:?}"
    );
    assert!(
        ball.dir.z > 0.0,
        "the field's own edge turned the ball around: {ball:?}"
    );
}

#[test]
fn a_ball_fired_at_the_window_enters_the_cube() {
    let mut sim = at_rest_sim();
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));
    assert_eq!(
        sim.window,
        Face::NegZ,
        "the window is the face the gun is at"
    );

    let mut entered = false;
    for _ in 0..400 {
        sim.update(STEP);
        if ball(&sim).is_some_and(|ball| ball.phase == Phase::Inside) {
            entered = true;
            break;
        }
    }
    assert!(entered, "the ball went in through the window");
}

#[test]
fn a_ball_fired_at_a_closed_face_bounces_off_the_outside() {
    let mut sim = at_rest_sim();
    let (muzzle, dir) = shot_at(Face::NegZ);
    // A ball on its way in, with the window on the far side of the cube: the
    // face it is heading at is closed, so it bounces off the outside.
    sim.window = Face::PosZ;
    sim.balls.push(ball_at(muzzle, dir, BallType::Standard));
    sim.state = State::Resolving;

    let mut bounced = false;
    for _ in 0..400 {
        sim.update(STEP);
        match ball(&sim) {
            Some(ball) if ball.phase == Phase::Inside => panic!("the closed face let it in"),
            Some(ball) if ball.dir.z < 0.0 => {
                bounced = true;
                break;
            }
            Some(_) => {}
            None => break,
        }
    }
    assert!(bounced, "a closed face bounces the ball off the outside");
}

#[test]
fn a_shot_always_enters_the_face_it_is_pointed_at() {
    // The window is not a separate decision from the aim: firing at a face
    // makes that face the window, so a straight shot never bounces off the
    // outside of the cube it was aimed at.
    for face in Face::ALL {
        let mut sim = at_rest_sim();
        let (muzzle, dir) = shot_at(face);
        assert!(sim.fire(muzzle, dir));
        assert_eq!(sim.window, face, "the shot opened {face:?}");
        for _ in 0..400 {
            sim.update(STEP);
            if ball(&sim).is_some_and(|ball| ball.phase == Phase::Inside) {
                break;
            }
        }
        assert!(
            ball(&sim).is_some_and(|ball| ball.phase == Phase::Inside),
            "the ball aimed at {face:?} went in"
        );
    }
}

#[test]
fn a_ball_inside_leaves_through_the_window_and_comes_home() {
    let mut field = Field::new();
    field.clear();
    let mut rng = Rng::new(2);
    let muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let mut ball = ball_at(
        cell_center(0, 4, 4),
        Vec3::new(0.0, 0.0, -1.0),
        BallType::Standard,
    );
    let mut events = Vec::new();

    let mut home = false;
    for _ in 0..4000 {
        if let balls::StepResult::Collected = step_ball_once(
            &mut field,
            &mut ball,
            Face::NegZ,
            muzzle,
            &mut rng,
            &mut events,
        ) {
            home = true;
            break;
        }
    }
    assert!(home, "a ball heading at the window leaves and flies home");
    assert!(
        events.iter().any(|event| matches!(event, Event::Collected)),
        "and the round hears about it"
    );
}

#[test]
fn a_closed_face_bounces_a_ball_from_the_inside_too() {
    let mut field = Field::new();
    field.clear();
    let mut rng = Rng::new(2);
    let muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let mut ball = ball_at(
        cell_center(0, 4, 4),
        Vec3::new(0.0, 0.0, 1.0),
        BallType::Standard,
    );
    let mut events = Vec::new();

    for _ in 0..2000 {
        step_ball_once(
            &mut field,
            &mut ball,
            Face::NegZ,
            muzzle,
            &mut rng,
            &mut events,
        );
        if ball.dir.z < 0.0 {
            break;
        }
    }
    assert!(
        ball.dir.z < 0.0 && ball.phase == Phase::Inside,
        "the ball turned around at the closed face and stayed inside: {ball:?}"
    );
}

#[test]
fn a_ball_takes_a_hit_point_off_the_block_it_meets() {
    let mut field = Field::new();
    field.clear();
    field.set(4, 4, 4, block(3));
    let mut rng = Rng::new(2);
    let muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let mut ball = ball_at(cell_center(4, 4, 0), Vec3::Z, BallType::Standard);
    let mut events = Vec::new();

    for _ in 0..400 {
        step_ball_once(
            &mut field,
            &mut ball,
            Face::NegZ,
            muzzle,
            &mut rng,
            &mut events,
        );
        if !events.is_empty() {
            break;
        }
    }
    assert_eq!(hp_at(&field, 4, 4, 4), 2, "the block is one hit point worn");
    match events.first() {
        Some(Event::Hit { destroyed, .. }) => assert!(!destroyed),
        other => panic!("expected a hit, got {other:?}"),
    }
}

#[test]
fn a_ball_wider_than_a_cell_needs_a_wider_opening_than_a_pebble_does() {
    // One hole in one plane. The pebble threads it; the cannon cannot.
    let (k, hole) = (5, (4, 4));
    let through = |ball: BallType| {
        let mut field = Field::new();
        wall_with_hole(&mut field, k, hole);
        let mut rng = Rng::new(2);
        let muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
        let mut probe = ball_at(cell_center(4, 4, 0), Vec3::Z, ball);
        let mut events = Vec::new();
        for _ in 0..600 {
            step_ball_once(
                &mut field,
                &mut probe,
                Face::NegZ,
                muzzle,
                &mut rng,
                &mut events,
            );
            let cell = cell_at(probe.pos);
            if cell.2 > k && in_bounds(cell.0, cell.1, cell.2) {
                return true;
            }
        }
        false
    };
    assert!(
        through(BallType::Pebble),
        "the pebble fits through one cell"
    );
    assert!(!through(BallType::Cannon), "the cannon does not");
}

#[test]
fn a_laser_fires_when_a_ball_reaches_it() {
    let mut field = Field::new();
    field.clear();
    field.set(4, 4, 4, Entry::Device(Device::laser(&mut Rng::new(1))));
    field.set(4, 4, 6, block(5));
    field.set(4, 4, 8, block(5));

    let mut rng = Rng::new(2);
    let muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let mut ball = ball_at(cell_center(4, 4, 0), Vec3::Z, BallType::Standard);
    let mut events = Vec::new();
    for _ in 0..600 {
        step_ball_once(
            &mut field,
            &mut ball,
            Face::NegZ,
            muzzle,
            &mut rng,
            &mut events,
        );
        if events.iter().any(|e| matches!(e, Event::Laser { .. })) {
            break;
        }
    }
    assert!(
        events.iter().any(|e| matches!(e, Event::Laser { .. })),
        "the laser fired when the ball reached it: {events:?}"
    );
}

#[test]
fn a_ball_inside_stays_inside_until_it_finds_the_window() {
    let mut sim = at_rest_sim();
    sim.muzzle = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    // A window the ball is not travelling at, and no intervention waiting on
    // it: nothing but the window can send this ball home.
    sim.window = Face::PosX;
    // No intervention, however long the ball flies: this test is about what
    // sends a ball home, and only the window does.
    sim.since_impact = -1000.0;
    sim.balls
        .push(ball_at(cell_center(4, 4, 4), Vec3::Z, BallType::Standard));
    sim.state = State::Resolving;

    // Well past the five seconds a ball used to be given.
    for _ in 0..900 {
        sim.update(STEP);
    }

    assert!(
        sim.balls
            .first()
            .is_some_and(|ball| ball.phase == Phase::Inside),
        "a ball is not called home by a clock: the window is the only way out"
    );
}

#[test]
fn a_ball_fired_away_from_the_cube_is_called_home() {
    let mut field = Field::new();
    field.clear();
    let mut rng = Rng::new(2);
    let muzzle = Vec3::new(0.0, 0.0, -4.0);
    let mut ball = ball_at(muzzle, Vec3::NEG_Z, BallType::Standard);
    let mut events = Vec::new();

    let mut home = false;
    for _ in 0..20_000 {
        if let balls::StepResult::Collected = step_ball_once(
            &mut field,
            &mut ball,
            Face::NegZ,
            muzzle,
            &mut rng,
            &mut events,
        ) {
            home = true;
            break;
        }
    }
    assert!(home, "a shot that misses the cube still comes back");
}
