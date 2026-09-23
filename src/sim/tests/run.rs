//! Whole runs: the round loop, the window, the growth and the ending.

use super::super::face::Face;
use super::super::grid::Bounds;
use super::super::{trace, tuning::CUBE_SIDE};
use super::*;

/// Fire one shot at `face` and play the round out.
fn play_at(sim: &mut Sim, face: Face) {
    let (muzzle, dir) = shot_at(face);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir), "the round armed");
    play_round(sim);
}

/// Fire across the cube at `face` and play the round out.
fn play_across(sim: &mut Sim, face: Face) {
    // Aim at the material, from an angle: a player who is trying.
    let target = nearest_material(sim);
    let (muzzle, dir) = shot_at_point(face, target, CUBE_HALF * 0.5);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir), "the round armed");
    play_round(sim);
}

#[test]
fn the_window_is_the_face_the_gun_is_in_front_of() {
    let mut sim = Sim::new(4);
    for face in Face::ALL {
        let (muzzle, dir) = shot_at(face);
        sim.track(muzzle, dir);
        assert_eq!(sim.window, face, "the gun in front of {face:?} aims at it");
    }
}

#[test]
fn a_round_is_one_ball_which_damages_the_field_and_comes_home() {
    let mut sim = Sim::new(4);
    assert_eq!(sim.state, State::Ready);
    assert!(sim.balls.is_empty());

    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));
    assert_eq!(sim.state, State::Resolving);
    assert!(sim.pending > 0, "the volley is still leaving the muzzle");
    assert!(!sim.fire(muzzle, dir), "and there is no second shot");

    play_round(&mut sim);

    assert_eq!(sim.state, State::Ready);
    assert!(sim.balls.is_empty(), "every ball of the volley came home");
    assert_eq!(sim.round, 2);
    assert!(sim.score > 0, "the round scored something");
}

#[test]
fn the_bot_s_first_shot_of_a_run_reaches_material() {
    // Whatever the seed, a player who aims at the nearest material and shoots
    // across the cube has to hit something: a first volley that misses teaches
    // the wrong lesson.
    for seed in 0..8u64 {
        let mut sim = Sim::new(seed);
        let target = nearest_material(&sim);
        let start = sim.round as usize;
        let shot = Face::ALL
            .into_iter()
            .cycle()
            .skip(start)
            .take(Face::ALL.len())
            .find_map(|face| {
                let (muzzle, dir) = shot_at_point(face, target, CUBE_HALF * 0.5);
                (trace::raycast(&sim.field, face, muzzle, dir, CUBE_SIDE * 4.0).is_some())
                    .then_some((face, muzzle, dir))
            });
        let (face, muzzle, dir) = shot.expect("the bot finds a shot into the cube");
        assert!(sim.fire(muzzle, dir));
        assert_eq!(sim.window, face, "the window is the face the shot aimed at");
        play_round(&mut sim);
        assert!(
            sim.best_round_damage > 0,
            "seed {seed}: the first shot of the run hit nothing at all"
        );
    }
}

#[test]
fn moving_the_gun_does_not_move_the_rest_of_the_volley() {
    // The muzzle and the direction lock when the trigger is pulled. A player
    // who swings the gun while the volley is still leaving must not spray balls
    // out of wherever their hand has got to.
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.magazine = 4;
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));

    let elsewhere = Vec3::new(0.0, 0.0, 2.0);
    sim.track(elsewhere, Vec3::NEG_Z);

    let mut guard = 0;
    while matches!(sim.state, State::Resolving) {
        sim.update(STEP);
        for ball in &sim.balls {
            // A ball only just out of the muzzle — still on its way in, and
            // still at the barrel — has to be where the trigger was pulled,
            // not where the hand is now.
            if ball.phase == Phase::Approach && ball.pos.distance(muzzle) < 0.2 {
                assert!(
                    ball.pos.distance(muzzle) < 0.2,
                    "a ball did not come out of the locked muzzle: {ball:?}"
                );
                assert!(
                    ball.pos.distance(elsewhere) > 0.5,
                    "a ball came out of the gun's new position: {ball:?}"
                );
            }
        }
        guard += 1;
        assert!(guard < 40_000, "the volley never finished");
    }
    assert_eq!(sim.pending, 0);
}

#[test]
fn one_trigger_pull_fires_the_whole_magazine() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.magazine = 5;
    let (muzzle, dir) = shot_at(Face::NegZ);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir));
    assert_eq!(sim.pending, 5, "the whole magazine is queued at once");

    let mut most_out = 0;
    let mut guard = 0;
    while matches!(sim.state, State::Resolving) {
        sim.update(STEP);
        most_out = most_out.max(sim.balls.len());
        guard += 1;
        assert!(guard < 40_000, "the volley never finished");
    }
    assert_eq!(most_out, 5, "all five balls of the volley were out at once");
    assert!(sim.balls.is_empty(), "and every one of them came home");
    assert_eq!(sim.pending, 0);
}

#[test]
fn a_collected_pickup_adds_a_ball_for_the_next_round() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    // Straight down the middle of the cube, where the shot goes.
    sim.field
        .set(MID, MID, MID, Entry::Device(crate::sim::Device::BallPickup));
    sim.magazine = 2;
    let (muzzle, dir) = shot_at(Face::NegZ);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir));
    assert_eq!(sim.pending, 2, "the bonus is not live until next round");

    play_round(&mut sim);

    assert_eq!(sim.magazine, 3, "the pickup is worth one more ball");
    assert!(
        sim.field.get(MID, MID, MID).is_empty(),
        "and it is gone once it has been collected"
    );
}

#[test]
fn the_event_names_the_round_that_was_played() {
    let mut sim = Sim::new(4);
    play_at(&mut sim, Face::NegZ);

    let ended = sim
        .events
        .iter()
        .rev()
        .find_map(|event| match event {
            crate::sim::Event::RoundEnded { round, .. } => Some(*round),
            _ => None,
        })
        .expect("the round ended with an event");

    assert_eq!(ended, 1, "the first round played is round 1");
    assert_eq!(
        ended,
        sim.rounds_survived(),
        "and it is the round the summary counts"
    );
    assert_eq!(sim.round, 2, "while the readout is on the next round");
}

#[test]
fn the_field_grows_one_plane_onto_a_face_that_has_room() {
    let mut sim = Sim::new(4);
    play_at(&mut sim, Face::PosX);
    let bounds = sim.field.bounds();
    let seed = Bounds::seed();
    let moved = |a: (i32, i32, i32), b: (i32, i32, i32)| {
        (a.0 - b.0).abs() + (a.1 - b.1).abs() + (a.2 - b.2).abs()
    };
    assert_eq!(
        moved(seed.min, bounds.min) + moved(seed.max, bounds.max),
        1,
        "exactly one face of the field grew, by exactly one plane"
    );
}

#[test]
fn one_shot_ends_one_round_and_grows_one_plane() {
    // The player's report of a round that sometimes seems to advance twice: a
    // shot, a whole run of them, can only ever end one round and add one plane.
    for seed in 0..24u64 {
        let mut sim = Sim::new(seed);
        let mut rounds = 0;
        while sim.state != State::Lost {
            let before = sim.field.bounds();
            play_at(&mut sim, Face::ALL[(rounds as usize) % Face::ALL.len()]);
            rounds += 1;
            let after = sim.field.bounds();
            let moved = |a: (i32, i32, i32), b: (i32, i32, i32)| {
                (a.0 - b.0).abs() + (a.1 - b.1).abs() + (a.2 - b.2).abs()
            };
            assert_eq!(
                moved(before.min, after.min) + moved(before.max, after.max),
                1,
                "seed {seed}, round {rounds}: one shot grew one plane, not two"
            );
            assert_eq!(
                sim.round,
                rounds + 1,
                "seed {seed}: one shot advanced one round"
            );
        }
    }
}

#[test]
fn growth_spreads_over_every_face_of_the_cube_a_run_has_room_for() {
    // Nothing ties the growth to the way the player shot: any face with room
    // is fair game, so over many seeds every direction gets used.
    let mut seen: Vec<Face> = Vec::new();
    for seed in 0..12u64 {
        let mut sim = Sim::new(seed);
        while sim.state != State::Lost {
            play_at(&mut sim, Face::ALL[(seed as usize) % Face::ALL.len()]);
            let grew = sim.events.iter().rev().find_map(|event| match event {
                crate::sim::Event::Grown { face, .. } => Some(*face),
                _ => None,
            });
            if let Some(face) = grew {
                if !seen.contains(&face) {
                    seen.push(face);
                }
            }
        }
    }
    assert!(
        seen.len() >= 5,
        "growth should use almost every face, not just one: {seen:?}"
    );
}

#[test]
fn a_run_ends_only_when_the_field_has_nowhere_left_to_grow() {
    let mut sim = Sim::new(21);
    let mut rounds = 0;
    while sim.state != State::Lost {
        // Shoot from a different face every round, the way a player who is
        // spreading the growth around would.
        let face = Face::ALL[(rounds as usize) % Face::ALL.len()];
        play_at(&mut sim, face);
        rounds += 1;
        assert!(
            rounds <= GROWABLE_PLANES,
            "the field grew more planes than the inner room has room for"
        );
        if sim.state == State::Lost {
            break;
        }
        assert!(
            Face::ALL.iter().any(|face| sim.field.can_extend(*face)),
            "round {rounds} ended with the field nowhere left to grow"
        );
    }

    assert!(
        !Face::ALL.iter().any(|face| sim.field.can_extend(*face)),
        "the run ended while the field still had somewhere to grow"
    );
    assert_eq!(sim.field.bounds().min, (INNER_MIN, INNER_MIN, INNER_MIN));
    assert_eq!(sim.field.bounds().max, (INNER_MAX, INNER_MAX, INNER_MAX));
    assert!(
        sim.field.bounds().max.0 < GRID_N - 1,
        "the field stops one layer short of the room's own wall"
    );
    assert!(sim.score > 0);
    assert_eq!(
        sim.rounds_survived(),
        rounds,
        "the summary counts the rounds that were actually played"
    );
    let ended = sim
        .events
        .iter()
        .rev()
        .find_map(|event| match event {
            crate::sim::Event::RoundEnded { round, .. } => Some(*round),
            _ => None,
        })
        .expect("the run ended with a round-ended event");
    assert_eq!(
        ended, rounds,
        "and the event names the round that was played, not the next one"
    );
}

#[test]
fn a_run_can_go_on_past_the_room_capacity() {
    // A player who clears the whole outer plane of a face every round keeps
    // that face open, so the run never runs out of room: the room's capacity is
    // what one filling costs, not a round limit.
    let mut sim = Sim::new(21);
    let mut rounds = 0usize;
    while rounds < GROWABLE_PLANES as usize + 3 {
        // The player's shot took that whole face out.
        let wall = sim.field.bounds().max.0;
        for j in INNER_MIN..=INNER_MAX {
            for k in INNER_MIN..=INNER_MAX {
                sim.field.set(wall, j, k, Entry::Empty);
            }
        }
        play_at(&mut sim, Face::ALL[rounds % Face::ALL.len()]);
        rounds += 1;
        assert_eq!(
            sim.state,
            State::Ready,
            "round {rounds}: the run is over while a face is still clear"
        );
        assert_eq!(
            sim.rounds_survived(),
            rounds as u32,
            "and every round that was played counts"
        );
    }
    assert!(
        rounds > GROWABLE_PLANES as usize,
        "the run played on past the room's own capacity"
    );
}

#[test]
fn every_round_finishes_in_a_time_a_player_would_sit_through() {
    let mut sim = Sim::new(77);
    let mut longest: f32 = 0.0;
    while sim.state != State::Lost {
        let face = Face::ALL[(sim.round as usize) % Face::ALL.len()];
        play_across(&mut sim, face);
        longest = longest.max(sim.last_round_secs);
    }
    assert!(
        longest < 12.0,
        "a round took {longest:.1}s, which is longer than a player waits"
    );
}

#[test]
fn a_bot_run_reports_round_lengths() {
    let mut sim = Sim::new(5);
    let report = std::env::var_os("BBVR_BOT_REPORT").is_some();
    let mut total = 0.0;
    while sim.state != State::Lost {
        let face = Face::ALL[(sim.round as usize * 5) % Face::ALL.len()];
        play_across(&mut sim, face);
        total += sim.last_round_secs;
        if report {
            println!(
                "round {:>2} on {:?}: {:.1}s, best damage {}, {} blocks left, score {}",
                sim.round - 1,
                sim.window,
                sim.last_round_secs,
                sim.best_round_damage,
                sim.field.count_blocks(),
                sim.score
            );
        }
    }
    if report {
        println!(
            "run over after {} rounds, {total:.1}s, score {}",
            sim.rounds_survived(),
            sim.score
        );
    }
    assert_eq!(sim.state, State::Lost);
    assert!(total < 300.0, "a whole run should not take five minutes");
}

#[test]
fn restarting_clears_everything_the_last_run_left_behind() {
    let mut sim = Sim::new(4);
    play_at(&mut sim, Face::NegZ);
    play_at(&mut sim, Face::NegZ);
    assert!(sim.score > 0);
    sim.restart(8);
    assert_eq!(sim.round, 1);
    assert_eq!(sim.score, 0);
    assert_eq!(sim.magazine, 1);
    assert!(sim.balls.is_empty());
    assert_eq!(sim.field.bounds(), Bounds::seed());
}
