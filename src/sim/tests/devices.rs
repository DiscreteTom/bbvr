//! Devices: things a shot passes through, and what one round does with them.
//!
//! A device has no volume. A ball flies straight on through it, and crossing
//! into its cell is the whole trigger — so a laser fires for every ball that
//! reaches it, a scrambler sends every ball somewhere new, and the guaranteed
//! pickup is the one that is settled on the spot. A laser or a scrambler the
//! round was used on leaves the field when that round ends; one that nothing
//! reached waits where it is.

use super::super::devices::{self, Device};
use super::super::grid::{self, cell_at, cell_center, cell_min, Entry};
use super::*;

/// A firing point outside the -z face, on the line through `cell`.
fn muzzle_for(cell: (i32, i32, i32)) -> Vec3 {
    let center = cell_center(cell.0, cell.1, cell.2);
    Vec3::new(center.x, center.y, -CUBE_HALF - 0.3)
}

/// A ball standing at the near face of `cell`, one step short of crossing it.
///
/// One step from here crosses into the cell and stops, whatever the ball does
/// next, so a test can ask where the ball ended up rather than when.
fn ball_at_the_cell_door(cell: (i32, i32, i32)) -> balls::Ball {
    let step = BallType::Standard.speed() * STEP;
    let mut probe = ball_at(cell_center(cell.0, cell.1, 0), Vec3::Z, BallType::Standard);
    probe.pos.z = cell_min(cell.0, cell.1, cell.2).z - (step - 1e-5);
    probe
}

#[test]
fn a_ball_passes_through_every_kind_of_device() {
    for device in [
        Device::laser(&mut Rng::new(1)),
        Device::BallPickup,
        Device::scrambler(),
    ] {
        let mut field = Field::new();
        field.clear();
        field.set(4, 4, 4, Entry::Device(device));
        let mut rng = Rng::new(2);
        let mut events = Vec::new();
        let mut probe = ball_at_the_cell_door((4, 4, 4));

        step_ball_once(
            &mut field,
            &mut probe,
            Face::NegZ,
            muzzle_for((4, 4, 4)),
            &mut rng,
            &mut events,
        );

        assert!(!events.is_empty(), "{device:?} was triggered");
        assert_eq!(
            cell_at(probe.pos),
            (4, 4, 4),
            "the ball is standing inside {device:?}: a shot passes through, it does not bounce"
        );
        if !matches!(device, Device::Scrambler { .. }) {
            // Nothing to bounce off, so the ball is still on the line it was
            // fired along.
            assert!(
                probe.dir.z > 0.0,
                "the ball was turned around by {device:?}: {:?}",
                probe.dir
            );
        }
    }
}

#[test]
fn a_device_never_narrows_an_opening_for_a_ball_wider_than_a_cell() {
    // The cannon is wider than one cell, so it only fits through a run of two
    // cells. The device beside the hole has no volume, so it is part of that
    // run rather than a wall through it.
    let (k, hole) = (5, (4, 4));
    let mut field = Field::new();
    field.clear();
    for j in 0..GRID_N {
        for i in 0..GRID_N {
            field.set(i, j, k, block(50));
        }
    }
    field.set(hole.0, hole.1, k, Entry::Empty);
    field.set(hole.0, hole.1 + 1, k, Entry::Empty);
    field.set(hole.0 + 1, hole.1, k, Entry::Device(Device::scrambler()));

    let mut rng = Rng::new(2);
    let muzzle = muzzle_for((hole.0, hole.1, 0));
    let mut probe = ball_at(cell_center(hole.0, hole.1, 0), Vec3::Z, BallType::Cannon);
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
        if cell_at(probe.pos).2 > k {
            return;
        }
    }
    panic!(
        "a device with no volume stopped the cannon at {:?}",
        cell_at(probe.pos)
    );
}

#[test]
fn a_laser_fires_for_every_ball_that_reaches_it() {
    let mut field = Field::new();
    field.clear();
    field.set(4, 4, 4, Entry::Device(Device::laser(&mut Rng::new(1))));
    let mut rng = Rng::new(2);
    let mut events = Vec::new();

    for ball in 1..=4 {
        let mut probe = ball_at_the_cell_door((4, 4, 4));
        step_ball_once(
            &mut field,
            &mut probe,
            Face::NegZ,
            muzzle_for((4, 4, 4)),
            &mut rng,
            &mut events,
        );
        assert_eq!(
            cell_at(probe.pos),
            (4, 4, 4),
            "ball {ball} reached the laser"
        );
        assert!(
            probe.dir.z > 0.0,
            "ball {ball} went through the laser and carried on"
        );
    }

    let fired = events
        .iter()
        .filter(|event| matches!(event, Event::Laser { .. }))
        .count();
    assert_eq!(fired, 4, "every ball that reaches a laser fires it");
}

#[test]
fn a_scrambler_sends_every_ball_that_reaches_it_somewhere_new() {
    let mut field = Field::new();
    field.clear();
    field.set(4, 4, 4, Entry::Device(Device::scrambler()));
    let mut rng = Rng::new(2);
    let mut events = Vec::new();

    for _ in 1..=4 {
        let mut probe = ball_at_the_cell_door((4, 4, 4));
        step_ball_once(
            &mut field,
            &mut probe,
            Face::NegZ,
            muzzle_for((4, 4, 4)),
            &mut rng,
            &mut events,
        );
    }

    let scrambled = events
        .iter()
        .filter(|event| {
            matches!(
                event,
                Event::Scrambled {
                    spawned_at: None,
                    ..
                }
            )
        })
        .count();
    assert_eq!(
        scrambled, 4,
        "every ball that reaches a scrambler is sent somewhere new"
    );
}

#[test]
fn a_scramble_is_a_cone_around_the_line_the_ball_came_in_on() {
    let mut rng = Rng::new(5);
    let mut seen: Vec<Vec3> = Vec::new();

    for _ in 0..512 {
        let dir = devices::scattered_direction(Vec3::X, &mut rng);
        assert!(
            (dir.length() - 1.0).abs() < 1e-4,
            "a scatter is a direction, so it is a unit vector: {dir:?}"
        );
        assert!(
            dir.x > 0.0,
            "a ball that came in +X is never sent -X: {dir:?}"
        );
        assert!(
            dir.x >= SCATTER_CONE.cos() - 1e-4,
            "and it stays inside the cone: {dir:?}"
        );
        seen.push(dir);
    }

    let extreme = |f: &dyn Fn(Vec3) -> f32| -> (f32, f32) {
        seen.iter().fold((f32::MAX, f32::MIN), |(lo, hi), dir| {
            (lo.min(f(*dir)), hi.max(f(*dir)))
        })
    };
    let (y_lo, y_hi) = extreme(&|dir| dir.y);
    assert!(
        y_lo < -0.3 && y_hi > 0.3,
        "the azimuth is the whole circle, not one direction: {y_lo}..{y_hi}"
    );

    // Every line gets its own cone, not one shared direction.
    let inward = devices::scattered_direction(Vec3::NEG_Z, &mut rng);
    assert!(
        inward.z < 0.0,
        "a ball that came in through the +Z face keeps going -Z: {inward:?}"
    );
}

#[test]
fn a_pickup_is_settled_once_and_the_next_ball_flies_through_nothing() {
    let mut field = Field::new();
    field.clear();
    field.set(4, 4, 4, Entry::Device(Device::BallPickup));
    let mut rng = Rng::new(2);
    let mut events = Vec::new();
    let muzzle = muzzle_for((4, 4, 4));

    let mut probe = ball_at_the_cell_door((4, 4, 4));
    step_ball_once(
        &mut field,
        &mut probe,
        Face::NegZ,
        muzzle,
        &mut rng,
        &mut events,
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::BallPickup { .. })),
        "the first ball collected the pickup"
    );
    assert!(
        field.get(4, 4, 4).is_empty(),
        "and the pickup is settled on the spot"
    );
    assert_eq!(
        cell_at(probe.pos),
        (4, 4, 4),
        "the ball that collected it flew straight on through"
    );

    let before = events.len();
    let mut probe = ball_at_the_cell_door((4, 4, 4));
    step_ball_once(
        &mut field,
        &mut probe,
        Face::NegZ,
        muzzle,
        &mut rng,
        &mut events,
    );

    assert_eq!(events.len(), before, "the pickup is worth one ball, once");
    assert!(
        probe.dir.z > 0.0,
        "the next ball flies straight through the empty cell: {:?}",
        probe.dir
    );
}

#[test]
fn a_laser_that_fired_is_gone_by_the_next_round() {
    let mut sim = at_rest_sim();
    sim.field
        .set(4, 4, 4, Entry::Device(Device::laser(&mut Rng::new(1))));
    assert!(sim.fire(muzzle_for((4, 4, 4)), Vec3::Z));

    play_round(&mut sim);

    assert!(
        sim.events
            .iter()
            .any(|event| matches!(event, Event::Laser { .. })),
        "the shot reached the laser"
    );
    assert!(
        sim.field.get(4, 4, 4).is_empty(),
        "the laser that fired leaves with the round that fired it"
    );
    assert!(
        !sim.field
            .entries()
            .iter()
            .any(|entry| entry.device().is_some_and(|device| device.is_triggered())),
        "no triggered device survives into the next round"
    );
}

#[test]
fn a_scrambler_that_scrambled_is_gone_by_the_next_round() {
    let mut sim = at_rest_sim();
    sim.field.set(4, 4, 4, Entry::Device(Device::scrambler()));
    let muzzle = muzzle_for((4, 4, 4));
    let dir = Vec3::Z;
    assert!(sim.fire(muzzle, dir));

    // Step to the moment the scrambler turns the ball: it comes out of the
    // cone still heading the way the shot went, and it keeps its speed.
    let entry = sim.aim;
    let mut turned = None;
    while sim.state == State::Resolving {
        sim.update(STEP);
        if let Some(ball) = sim.balls.first() {
            if sim
                .events
                .iter()
                .any(|event| matches!(event, Event::Scrambled { .. }))
            {
                turned = Some((ball.dir, ball.speed));
                break;
            }
        }
        assert!(
            sim.state != State::Resolving || sim.since_impact < LOOP_TIMEOUT,
            "the shot never reached the scrambler"
        );
    }
    let (turned_dir, turned_speed) = turned.expect("the shot passed through the scrambler's cell");
    assert!(
        turned_dir.dot(entry) > 0.0,
        "the ball is scattered around the line it came in on, not back out of the window"
    );
    assert_eq!(
        turned_speed,
        BallType::Standard.speed(),
        "a scramble turns the ball, it does not slow it down"
    );

    play_round(&mut sim);

    assert!(
        sim.events.iter().any(|event| matches!(
            event,
            Event::Scrambled {
                spawned_at: None,
                ..
            }
        )),
        "the shot reached the scrambler"
    );
    assert!(
        sim.field.get(4, 4, 4).is_empty(),
        "and it leaves with the round"
    );
}

#[test]
fn a_device_nothing_reached_is_still_there_next_round() {
    let mut sim = at_rest_sim();
    sim.field
        .set(4, 4, 4, Entry::Device(Device::laser(&mut Rng::new(1))));
    // A shot down the (0, 0) column: it never comes near the laser.
    assert!(sim.fire(muzzle_for((0, 0, 0)), Vec3::Z));

    play_round(&mut sim);

    assert!(
        matches!(
            sim.field.get(4, 4, 4),
            Entry::Device(Device::Laser {
                triggered: false,
                ..
            })
        ),
        "a device nothing reached waits where it is: {:?}",
        sim.field.get(4, 4, 4)
    );
}

#[test]
fn the_anti_loop_scrambler_leaves_with_its_round() {
    let mut sim = at_rest_sim();
    // A shot that has hit nothing for the whole timeout: the cube intervenes on
    // the very next step, and puts a scrambler in the ball's way.
    sim.window = Face::PosX;
    sim.muzzle = Face::PosX.normal() * (CUBE_HALF + 0.3);
    sim.since_impact = LOOP_TIMEOUT;
    sim.balls
        .push(ball_at(cell_center(4, 4, 4), Vec3::Z, BallType::Standard));
    sim.state = State::Resolving;

    sim.update(STEP);

    let placed: Vec<(i32, i32, i32)> = sim
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Scrambled {
                spawned_at: Some(cell),
                ..
            } => Some(*cell),
            _ => None,
        })
        .collect();
    assert_eq!(
        placed,
        vec![(4, 4, 4)],
        "the cube put one scrambler on the stalled ball's path"
    );

    // The volley is over: whatever the round did to the field leaves with it.
    sim.balls.clear();
    sim.update(STEP);

    assert_eq!(sim.round, 2, "the round ended");
    assert!(
        sim.field.get(4, 4, 4).is_empty(),
        "the scrambler the cube put on the path leaves with the round"
    );
    assert!(
        !sim.field
            .entries()
            .iter()
            .any(|entry| entry.device().is_some_and(|device| device.is_triggered())),
        "and nothing else triggered is left behind either"
    );
}

#[test]
fn the_anti_loop_never_places_anything_in_the_outer_layer() {
    let mut sim = at_rest_sim();
    // A ball bouncing around the layer the field never grows into.
    sim.balls.push(ball_at(
        cell_center(0, INNER_MIN, INNER_MIN),
        Vec3::Z,
        BallType::Standard,
    ));
    sim.since_impact = LOOP_TIMEOUT;
    sim.state = State::Resolving;

    sim.update(STEP);

    assert!(
        !sim.events.iter().any(|event| matches!(
            event,
            Event::Scrambled {
                spawned_at: Some(_),
                ..
            }
        )),
        "there is nowhere legal to put a scrambler out there"
    );
    for k in 0..GRID_N {
        for j in 0..GRID_N {
            for i in 0..GRID_N {
                if grid::in_field(i, j, k) {
                    continue;
                }
                assert!(
                    sim.field.get(i, j, k).is_empty(),
                    "({i},{j},{k}) is in the outer layer"
                );
            }
        }
    }
}
