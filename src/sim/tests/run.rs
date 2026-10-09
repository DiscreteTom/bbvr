//! Whole runs: the round loop, the window, the growth and the ending.
//!
//! The flight itself is the physics engine's (the game's tests hold that up);
//! what is exercised here is what a run *does* with a round: one shot, one
//! plane, one score, and an ending that only comes when the field has nowhere
//! left to go.

use super::super::face::Face;
use super::super::grid::{Bounds, Growth};
use super::*;

/// Fire one shot at `face` and play the round out.
fn play_at(sim: &mut Sim, face: Face) {
    let (muzzle, dir) = shot_at(face);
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
fn a_round_is_one_ball_which_comes_home() {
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
fn one_trigger_pull_fires_the_whole_magazine() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.magazine = 5;
    let (muzzle, dir) = shot_at(Face::NegZ);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir));
    assert_eq!(sim.pending, 5, "the whole magazine is queued at once");

    let mut flight = Flight::default();
    let mut most_out = 0;
    let mut guard = 0;
    while matches!(sim.state, State::Resolving) {
        flight.step(&mut sim, STEP);
        most_out = most_out.max(sim.balls.len());
        guard += 1;
        assert!(guard < 40_000, "the volley never finished");
    }
    assert_eq!(most_out, 5, "all five balls of the volley were out at once");
    assert!(sim.balls.is_empty(), "and every one of them came home");
    assert_eq!(sim.pending, 0);
}

/// The magazine has no maximum, so neither has the air the volley is flying
/// through: a stream puts every ball of the volley out, not the first handful.
#[test]
fn there_is_no_cap_on_the_balls_a_volley_can_have_in_the_air() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.magazine = 60;
    let (muzzle, dir) = shot_at(Face::NegZ);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir));

    // A flight that never brings a ball home: every ball sits on the cube's own
    // middle, so nothing frees the air and only a cap on the balls in flight
    // could stop the stream.
    let mut guard = 0;
    while sim.pending > 0 {
        let reports: Vec<BallReport> = sim
            .balls
            .iter()
            .map(|ball| BallReport {
                id: ball.id,
                pos: Vec3::ZERO,
                dir: Vec3::Z,
                hits: Vec::new(),
            })
            .collect();
        sim.update(STEP, &reports);
        guard += 1;
        assert!(
            guard < 40_000,
            "the stream stalled with {} balls out and {} still to leave",
            sim.balls.len(),
            sim.pending
        );
    }

    assert_eq!(
        sim.balls.len(),
        60,
        "every ball of the magazine is in the air at once"
    );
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

/// A hollow box grows back into its own middle before it spreads any further:
/// the gap is a plane the player drilled, and it is room the field can use.
#[test]
fn a_gap_inside_the_box_is_filled_before_the_field_grows_outside() {
    let mut sim = Sim::new(7);
    // Two slabs of material with an empty gap between them: the box spans the
    // gap, so the field has an empty plane inside it — and room outside it too.
    sim.field.clear();
    for j in 4..=7 {
        for k in 4..=7 {
            for i in [4, 7] {
                sim.field.set(i, j, k, Entry::Block(Block { hp: 1 }));
            }
        }
    }
    sim.field.reclaim();
    assert!(
        sim.field.can_extend(Face::PosX),
        "the box can still grow outside"
    );

    let target = sim
        .growth_target()
        .expect("the field has somewhere to grow");
    assert!(
        matches!(target, Growth::Inside { axis: 0, at } if at == 5 || at == 6),
        "the gap inside the box comes first, not the face outside it: {target:?}"
    );
}

#[test]
fn one_shot_ends_one_round_and_grows_one_plane() {
    // The player's report of a round that sometimes seems to advance twice: a
    // shot, a whole run of them, can only ever end one round and add one plane
    // — whether that plane fills a gap inside the box or grows outside it.
    for seed in 0..24u64 {
        let mut sim = Sim::new(seed);
        let mut rounds = 0;
        while sim.state != State::Lost {
            let before = sim.field.bounds();
            let seen = sim.events.len();
            play_at(&mut sim, Face::ALL[(rounds as usize) % Face::ALL.len()]);
            rounds += 1;
            let after = sim.field.bounds();
            let grew: Vec<Growth> = sim.events[seen..]
                .iter()
                .filter_map(|event| match event {
                    crate::sim::Event::Grown { target, .. } => Some(*target),
                    _ => None,
                })
                .collect();
            if grew.is_empty() {
                // The round with nowhere left to grow is the run's last: it
                // adds no plane, and the run is over.
                assert_eq!(
                    sim.state,
                    State::Lost,
                    "seed {seed}, round {rounds}: a round that grew no plane ended the run"
                );
                break;
            }
            assert_eq!(
                grew.len(),
                1,
                "seed {seed}, round {rounds}: one shot grew one plane, not two"
            );
            let moved = |a: (i32, i32, i32), b: (i32, i32, i32)| {
                (a.0 - b.0).abs() + (a.1 - b.1).abs() + (a.2 - b.2).abs()
            };
            let walked = moved(before.min, after.min) + moved(before.max, after.max);
            match grew[0] {
                Growth::Outside(_) => assert_eq!(
                    walked, 1,
                    "seed {seed}, round {rounds}: a plane outside grows the box by one"
                ),
                Growth::Inside { .. } => assert_eq!(
                    walked, 0,
                    "seed {seed}, round {rounds}: filling a gap inside leaves the box alone"
                ),
            }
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
                crate::sim::Event::Grown {
                    target: Growth::Outside(face),
                    ..
                } => Some(*face),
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
fn a_run_ends_only_when_a_growth_finds_nowhere_to_go() {
    let mut sim = Sim::new(21);
    let mut rounds = 0;
    while sim.state != State::Lost {
        // Shoot from a different face every round, the way a player who is
        // spreading the growth around would.
        let face = Face::ALL[(rounds as usize) % Face::ALL.len()];
        let seen = sim.events.len();
        play_at(&mut sim, face);
        rounds += 1;
        assert!(rounds < 200, "the run never ran out of room to grow");
        let grew = sim.events[seen..]
            .iter()
            .any(|event| matches!(event, crate::sim::Event::Grown { .. }));
        if sim.state == State::Lost {
            // The run's one ending is a growth that found nothing to do, so no
            // plane arrived on the round it ended.
            assert!(!grew, "the run ended on a round that still grew a plane");
            break;
        }
        assert!(
            grew,
            "round {rounds} ended without growing and without ending"
        );
    }

    assert!(
        !sim.field.can_grow(),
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

/// The ending is measured at the growth, not after it. A growth can close the
/// last gap in a field that already reaches every wall: the cube is full, but
/// the run is not over — the player is given the next round to shoot material
/// out and open room again, and the run only ends when a growth finds nothing.
#[test]
fn a_growth_that_fills_the_room_does_not_end_the_run() {
    let mut sim = Sim::new(7);
    // A slice drilled clean through a full field, the way a player's shot
    // leaves one: the box is against all six walls with one gap inside it.
    sim.field.clear();
    for i in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for k in INNER_MIN..=INNER_MAX {
                if i == MID {
                    continue;
                }
                sim.field.set(i, j, k, block(1));
            }
        }
    }
    sim.field.reclaim();
    assert!(sim.field.is_full(), "the box is against every wall");
    assert_eq!(
        sim.field.empty_planes(),
        vec![(0, MID)],
        "and the drilled slice is the one gap left in it"
    );

    // The round heals that gap. The field that filled its own room is not the
    // end of the run: the player is handed the round that follows.
    play_at(&mut sim, Face::NegZ);

    assert_eq!(
        sim.state,
        State::Ready,
        "the run goes on with the field full"
    );
    assert!(
        !sim.field.can_grow(),
        "even though the field now has nowhere in it left to grow"
    );
}

/// A field with no gap and every face against the wall is the ending, and it
/// comes at the growth that finds nothing: the round it ends grows no plane.
#[test]
fn a_run_ends_at_the_growth_that_finds_nothing() {
    let mut sim = Sim::new(7);
    // The whole inner room stands solid: no gap inside, no room outside.
    sim.field.clear();
    for i in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for k in INNER_MIN..=INNER_MAX {
                sim.field.set(i, j, k, block(1));
            }
        }
    }
    sim.field.reclaim();
    assert!(sim.field.is_full() && sim.field.empty_planes().is_empty());

    let seen = sim.events.len();
    play_at(&mut sim, Face::NegZ);

    assert_eq!(sim.state, State::Lost, "the run ended with nowhere to grow");
    assert!(
        !sim.events[seen..]
            .iter()
            .any(|event| matches!(event, crate::sim::Event::Grown { .. })),
        "and the round that ended it grew no plane"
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
