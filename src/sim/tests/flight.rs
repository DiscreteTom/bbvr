//! What a flight means to the rules: the window, the blocks, and home.
//!
//! What a ball *bounces off* is the physics engine's business, and the game's
//! tests hold that up against the real solver. Here the test flies the ball
//! itself (see [`Flight`]), so the questions are the rules' own: where a ball
//! is on its journey, what a hit takes off a block, and how it gets home.

use super::super::devices::Device;
use super::super::face::Face;
use super::super::grid::{cell_center, Entry};
use super::*;
use crate::sim::Refusal;

#[test]
fn a_shot_always_opens_the_face_it_is_pointed_at() {
    // The window is not a separate decision from the aim: firing at a face
    // makes that face the window, so the container opens the way the shot went in.
    for face in Face::ALL {
        let mut sim = at_rest_sim();
        let (muzzle, dir) = shot_at(face);
        assert!(sim.fire(muzzle, dir));
        assert_eq!(sim.window, face, "the shot opened {face:?}");
    }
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

    let mut flight = Flight::default();
    let mut entered = false;
    for _ in 0..400 {
        flight.step(&mut sim, STEP);
        if sim
            .balls
            .first()
            .is_some_and(|ball| ball.phase == Phase::Inside)
        {
            entered = true;
            break;
        }
    }
    assert!(entered, "the ball went in through the window");
}

/// A ball that has gone in leaves the container again — by the window, the one way
/// out — and coming home is what ends the round.
#[test]
fn a_ball_that_leaves_the_container_comes_home() {
    let mut sim = at_rest_sim();
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir), "the shot went in through the window");

    let mut flight = Flight::default();
    flight.play_round(&mut sim, STEP);

    assert!(
        sim.events
            .iter()
            .any(|event| matches!(event, Event::Collected { .. })),
        "the ball left the container and came home"
    );
    assert_eq!(sim.state, State::Ready, "and the round ended");
}

#[test]
fn a_ball_takes_a_hit_point_off_the_block_it_meets() {
    let mut sim = at_rest_sim();
    sim.field.set(4, 4, 4, block(3));
    let score = sim.score;
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));

    let mut flight = Flight::default();
    flight.step(&mut sim, STEP);
    let (id, _) = flight.spawned[0];

    // The physics world says the ball started touching that block.
    flight.hits.push((id, (4, 4, 4)));
    flight.step(&mut sim, STEP);

    assert_eq!(
        hp_at(&sim.field, 4, 4, 4),
        2,
        "the block is one hit point worn"
    );
    let hit = sim
        .events
        .iter()
        .find_map(|event| match event {
            Event::Hit { destroyed, .. } => Some(*destroyed),
            _ => None,
        })
        .expect("the contact is reported as a hit");
    assert!(!hit);
    assert_eq!(
        sim.score,
        score + SCORE_PER_BLOCK_HIT,
        "a hit scores even while the block is still standing"
    );
}

#[test]
fn the_hit_that_destroys_a_block_awards_the_same_single_point() {
    let mut sim = at_rest_sim();
    sim.field.set(4, 4, 4, block(1));
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));

    let mut flight = Flight::default();
    flight.step(&mut sim, STEP);
    let (id, _) = flight.spawned[0];
    flight.hits.push((id, (4, 4, 4)));
    flight.step(&mut sim, STEP);

    assert_eq!(
        sim.score, SCORE_PER_BLOCK_HIT,
        "the destroying hit scores once, with no extra break bonus"
    );
    assert_eq!(
        sim.score_this_round(),
        SCORE_PER_BLOCK_HIT,
        "and that hit is the round's entire score gain"
    );
    assert_eq!(
        sim.blocks_smashed, 1,
        "the destroying hit is also the round's one smashed block"
    );
    assert_eq!(sim.smashed_this_round(), 1);
}

#[test]
fn a_laser_fires_when_a_ball_reaches_it() {
    let mut sim = at_rest_sim();
    sim.field
        .set(4, 4, 4, Entry::Device(Device::laser(&mut Rng::new(1))));
    sim.field.set(4, 4, 6, block(5));
    sim.field.set(4, 4, 8, block(5));

    let muzzle = muzzle_for((4, 4, 4));
    assert!(sim.fire(muzzle, Vec3::Z));

    let mut flight = Flight::default();
    for _ in 0..600 {
        flight.step(&mut sim, STEP);
        if sim.events.iter().any(|e| matches!(e, Event::Laser { .. })) {
            break;
        }
    }
    assert!(
        sim.events.iter().any(|e| matches!(e, Event::Laser { .. })),
        "the laser fired when the ball reached it: {:?}",
        sim.events
    );
}

#[test]
fn a_ball_inside_is_never_called_home_by_a_clock() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));

    // A ball sitting in the cube, reported frame after frame: only leaving
    // through the window sends a ball home, and this one never leaves.
    let mut flight = Flight::default();
    flight.step(&mut sim, STEP);
    let (id, _) = flight.spawned[0];
    let inside = cell_center(MID, MID, MID);
    for _ in 0..900 {
        let reports = [BallReport {
            id,
            pos: inside,
            dir: Vec3::Z,
            hits: Vec::new(),
        }];
        sim.update(STEP, &reports);
    }

    assert!(
        sim.balls
            .first()
            .is_some_and(|ball| ball.phase == Phase::Inside),
        "a ball is not called home by a clock: the window is the only way out"
    );
    assert!(
        !sim.events
            .iter()
            .any(|event| matches!(event, Event::Collected { .. })),
        "and nothing came home"
    );
}

/// A ball is never called home by a clock, but the player can call it home: the
/// whole volley goes home at once — the balls in the air and the balls the
/// magazine has not fired yet — and the round ends the way any round does, when
/// the last of them is caught.
#[test]
fn the_player_can_call_the_whole_volley_home() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    sim.magazine = 3;
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));

    // One frame of the volley: the first ball is out, and two are still to
    // leave the muzzle.
    let mut flight = Flight::default();
    flight.step(&mut sim, STEP);
    assert_eq!(sim.pending, 2);
    assert_eq!(sim.balls.len(), 1);

    assert!(sim.recall(), "there is a volley to call home");
    assert_eq!(sim.pending, 0, "and the rest of it is not fired");
    assert!(
        sim.balls.iter().all(|ball| ball.phase == Phase::Home),
        "the ball that was out is on its way home: {:?}",
        sim.balls
    );
    assert!(
        sim.events
            .iter()
            .any(|event| matches!(event, Event::Recalled)),
        "and the call is reported, so the view can answer it"
    );

    flight.play_round(&mut sim, STEP);

    assert_eq!(sim.state, State::Ready, "the round ended");
    assert!(sim.balls.is_empty(), "with nothing left in the air");
    assert_eq!(
        sim.events
            .iter()
            .filter(|event| matches!(event, Event::Collected { .. }))
            .count(),
        1,
        "the one ball of the volley came home to the gun"
    );
    assert_eq!(
        sim.magazine, 3,
        "and the balls that were never fired are still the player's"
    );
}

/// A container with nothing out to call home is not called home: the button is the
/// volley's, and there is no volley before the trigger or after the round.
#[test]
fn a_container_with_no_volley_is_not_called_home() {
    let mut sim = at_rest_sim();
    assert!(!sim.recall(), "nothing is out to call home");

    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));
    let mut flight = Flight::default();
    flight.play_round(&mut sim, STEP);
    assert_eq!(sim.state, State::Ready, "the round played itself out");

    assert!(
        !sim.recall(),
        "and a finished round has nothing to call home"
    );
    assert!(
        !sim.events
            .iter()
            .any(|event| matches!(event, Event::Recalled)),
        "so nothing is reported: the view never hears a call that did not happen"
    );
}

/// The gun only fires into the container, from outside it: a trigger pull that would
/// send the ball off into the play space does nothing at all, and neither does
/// one whose muzzle is already in the cube. The round is still the player's to
/// take either way.
#[test]
fn a_shot_the_container_will_not_take_is_refused() {
    let mut sim = at_rest_sim();
    // The container behind the gun, and the gun pointed away from it.
    let away = Vec3::new(0.0, 0.0, -4.0);
    assert!(
        !sim.fire(away, Vec3::NEG_Z),
        "a shot away from the container"
    );
    // Beside the container and aimed past it: the line never reaches the cube
    // either, so it is not a shot.
    let beside = Vec3::new(CUBE_HALF + 0.4, 0.0, -CUBE_HALF - 0.4);
    assert!(!sim.fire(beside, Vec3::Z), "a shot past the container");
    // Inside the cube, aimed at a face: there is no window for it to enter by.
    let inside = cell_center(MID, MID, MID);
    assert!(
        !sim.fire(inside, Vec3::Z),
        "a shot from inside the container"
    );

    assert_eq!(sim.state, State::Ready, "the round never started");
    assert_eq!(sim.magazine, 1, "and no ball was spent");
    assert!(sim.balls.is_empty(), "and nothing left the gun");
    // Each refusal names why the container would not take the shot, so the view can
    // say which one it was: the two lines that miss the container, and the muzzle
    // already inside it.
    let refusals: Vec<Refusal> = sim
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Refused { reason } => Some(*reason),
            _ => None,
        })
        .collect();
    assert_eq!(
        refusals.len(),
        3,
        "every refusal is reported, so the view can answer it: {:?}",
        sim.events
    );
    assert_eq!(
        refusals,
        vec![Refusal::Outside, Refusal::Outside, Refusal::Inside],
        "and each one says which way it was refused"
    );
}

/// Nothing cuts a shot off outside the container: fired at the container from far out,
/// the ball crosses the gap and goes in.
#[test]
fn a_shot_from_far_outside_reaches_the_container() {
    let mut sim = at_rest_sim();
    let muzzle = Vec3::new(0.0, 0.0, -4.0);
    assert!(sim.fire(muzzle, Vec3::Z));

    let mut flight = Flight::default();
    let mut entered = false;
    for _ in 0..20_000 {
        flight.step(&mut sim, STEP);
        if sim
            .balls
            .first()
            .is_some_and(|ball| ball.phase == Phase::Inside)
        {
            entered = true;
            break;
        }
    }
    assert!(entered, "the ball crossed the gap and went in");
}

/// A ball outside the container has to be on a line into it. The shot's own line is
/// one; a line a bounce has turned across the play space is not, and there is
/// nothing out there for the ball to reach, so it is called home.
#[test]
fn a_ball_outside_the_container_has_to_be_on_a_line_into_it() {
    let mut sim = at_rest_sim();
    let muzzle = Vec3::new(0.0, 0.0, -CUBE_HALF - 0.4);
    assert!(sim.fire(muzzle, Vec3::Z), "a shot into the container");

    let mut flight = Flight::default();
    flight.step(&mut sim, STEP);
    let (id, _) = flight.spawned[0];

    let outside = Vec3::new(0.0, 0.0, -CUBE_HALF - 0.5);
    let report = |dir| {
        [BallReport {
            id,
            pos: outside,
            dir,
            hits: Vec::new(),
        }]
    };

    sim.update(STEP, &report(Vec3::Z));
    assert_eq!(
        sim.balls[0].phase,
        Phase::Approach,
        "outside, still on its way in"
    );

    // Bounced off the closed -Z face: the line it is on now runs away from the
    // container, where there is nothing to hit.
    sim.update(STEP, &report(Vec3::NEG_Z));
    assert_eq!(
        sim.balls[0].phase,
        Phase::Home,
        "a ball outside the container that is not heading into it comes home"
    );
}

#[test]
fn a_volley_leaves_from_the_point_the_trigger_was_pulled_at() {
    // The muzzle and the direction lock when the trigger is pulled. A player
    // who swings the gun while the volley is still leaving must not spray balls
    // out of wherever their hand has got to.
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.magazine = 3;
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));

    let elsewhere = Vec3::new(0.0, 0.0, 2.0);
    sim.track(elsewhere, Vec3::NEG_Z);

    let mut flight = Flight::default();
    flight.play_round(&mut sim, STEP);

    assert_eq!(flight.spawned.len(), 3, "the whole volley left");
    for (_, from) in &flight.spawned {
        assert!(
            from.distance(muzzle) < 1e-5,
            "a ball came out of the gun's new position: {from:?}"
        );
    }
}

#[test]
fn every_ball_that_comes_home_on_one_frame_leaves() {
    // A ball that came home on an earlier frame was taken out with
    // `swap_remove`, which drops the ball at the back of the list into the
    // freed slot: the list is no longer in id order, and neither are the slots
    // a later frame collects. Taking those out in the order they were found
    // would shift a later slot out from under the ball sitting in it.
    let mut sim = at_rest_sim();
    sim.state = State::Resolving;
    sim.pending = 0;
    let muzzle = sim.muzzle;
    let inside = cell_center(4, 4, 4);
    sim.balls = (0..4)
        .map(|id| Ball::with_ball_type(id, inside, Vec3::X, BallType::Standard))
        .collect();

    let report = |id: u32, pos: Vec3| BallReport {
        id,
        pos,
        dir: Vec3::X,
        hits: Vec::new(),
    };

    // Id 0 comes home, and id 3 takes its slot: the list reads 3, 1, 2.
    sim.update(
        STEP,
        &[
            report(0, muzzle),
            report(1, inside),
            report(2, inside),
            report(3, inside),
        ],
    );
    assert_eq!(sim.balls.len(), 3, "the first ball came home");

    // Ids 2 and 3 come home together, out of the list's own order.
    let commands = sim.update(
        STEP,
        &[report(1, inside), report(2, muzzle), report(3, muzzle)],
    );
    let mut home: Vec<u32> = commands
        .iter()
        .filter_map(|command| match command {
            BallCommand::Despawn { id } => Some(*id),
            _ => None,
        })
        .collect();
    home.sort_unstable();
    assert_eq!(home, vec![2, 3], "both balls were sent home");
    assert_eq!(
        sim.balls.iter().map(|ball| ball.id).collect::<Vec<_>>(),
        vec![1],
        "the ball still flying was left in the air"
    );
    assert_eq!(
        sim.events
            .iter()
            .filter(|event| matches!(event, Event::Collected { .. }))
            .count(),
        3,
        "every ball that came home was counted home"
    );
}
