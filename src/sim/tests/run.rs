//! Whole runs: the round loop, the window, the scatter and the ending.
//!
//! The flight itself is the physics engine's (the game's tests hold that up);
//! what is exercised here is what a run *does* with a round: one shot, one
//! scatter, one score, and an ending that only comes when the container is full.

use super::super::face::Face;
use super::super::grid::{blocks_per_round, Block, Entry};
use super::super::tuning::*;
use super::*;

/// Fire one shot at `face` and play the round out.
pub(super) fn play_at(sim: &mut Sim, face: Face) {
    let (muzzle, dir) = shot_at(face);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir), "the round armed");
    // These rounds stand in for a volley that reached the field. The test
    // flight cannot collide, and the cases below are about what happens after
    // a completed round, not about the contact that completed it.
    sim.round_contact = true;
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
    let score = sim.score;
    assert_eq!(sim.state, State::Ready);
    assert!(sim.balls.is_empty());

    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));
    assert_eq!(sim.state, State::Resolving);
    assert!(sim.pending > 0, "the volley is still leaving the muzzle");
    assert!(!sim.fire(muzzle, dir), "and there is no second shot");

    // The test flight does not collide; mark this as the completed volley the
    // round's ending is about.
    sim.round_contact = true;
    play_round(&mut sim);

    assert_eq!(sim.state, State::Ready);
    assert!(sim.balls.is_empty(), "every ball of the volley came home");
    assert_eq!(sim.round, 2);
    assert_eq!(
        sim.score, score,
        "finishing a round does not score without hitting a block"
    );
}

#[test]
fn a_completed_volley_waits_for_the_game_to_settle_its_score() {
    let mut sim = at_rest_sim();
    let (muzzle, dir) = shot_at(Face::NegZ);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir));
    sim.round_contact = true;

    let mut flight = Flight::default();
    for _ in 0..40_000 {
        flight.advance(&mut sim, STEP);
        if sim.pending == 0 && sim.balls.is_empty() {
            break;
        }
    }

    assert!(sim.balls.is_empty(), "the volley is home");
    assert_eq!(
        sim.state,
        State::Resolving,
        "the round waits while its block-hit points are still reaching the panel"
    );
    assert_eq!(sim.round, 1, "the next round has not started");

    assert!(
        sim.finish_completed_round(),
        "the game can settle the completed volley once its score has landed"
    );
    assert_eq!(sim.state, State::Ready);
    assert_eq!(sim.round, 2);
}

#[test]
fn a_volley_that_only_hits_walls_does_not_advance_the_round() {
    let mut sim = at_rest_sim();
    let score = sim.score;
    let field = sim.field.clone();
    let (muzzle, dir) = shot_at(Face::NegZ);
    sim.track(muzzle, dir);
    assert!(sim.fire(muzzle, dir));

    play_round(&mut sim);

    assert_eq!(sim.state, State::Ready, "the player can fire again");
    assert_eq!(sim.round, 1, "the same round is still being played");
    assert_eq!(sim.score, score, "nothing was scored for the wall bounces");
    assert_eq!(
        sim.field.entries(),
        field.entries(),
        "the container did not scatter a new batch"
    );
    assert!(
        !sim.events
            .iter()
            .any(|event| matches!(event, Event::RoundEnded { .. } | Event::Grown { .. })),
        "no round-ending feedback was emitted"
    );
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

    let fired: Vec<_> = sim
        .events
        .iter()
        .filter_map(|event| match event {
            Event::BallFired { at, dir } => Some((*at, *dir)),
            _ => None,
        })
        .collect();
    assert_eq!(
        fired,
        vec![(muzzle, dir); 5],
        "every ball reports its own launch at the locked volley point"
    );
    let home: Vec<_> = sim
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Collected { at } => Some(*at),
            _ => None,
        })
        .collect();
    assert_eq!(
        home,
        vec![muzzle; 5],
        "and every ball reports its own return to the muzzle"
    );
}

/// There is no separate cap on balls in flight: a volley below the magazine's
/// 99-ball maximum puts every ball out, not the first handful.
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
    // The one the shot collected is gone; only the round's own scatter is left.
    let pickups = sim
        .field
        .entries()
        .iter()
        .filter(|entry| matches!(entry, Entry::Device(crate::sim::Device::BallPickup)))
        .count();
    assert_eq!(pickups, 1, "the collected pickup is gone");
}

/// The hundredth ball is the last one. The pickup collected at 98 fills the
/// magazine to 99, and the scatter behind that round carries no replacement.
#[test]
fn the_pickup_that_fills_the_magazine_is_the_last_one_scattered() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.magazine = MAGAZINE_MAX - 1;
    sim.field
        .set(MID, MID, MID, Entry::Device(crate::sim::Device::BallPickup));

    play_at(&mut sim, Face::NegZ);

    assert_eq!(sim.magazine, MAGAZINE_MAX);
    assert_eq!(sim.field.count_pickups(), 0);
    let gen = sim
        .events
        .iter()
        .rev()
        .find_map(|event| match event {
            Event::Grown { gen, .. } => Some(*gen),
            _ => None,
        })
        .expect("the round scattered");
    assert_eq!(
        gen.pickups, 0,
        "once the magazine is full, no +1 is generated"
    );
}

/// While one more ball still fits, the round scatters a pickup for it. The
/// limit is checked against both the magazine and pickups already waiting in
/// the container, so a missed pickup still counts as a ball the run owns.
#[test]
fn the_last_available_pickup_is_scattered_while_one_ball_still_fits() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.magazine = MAGAZINE_MAX - 2;
    sim.field
        .set(MID, MID, MID, Entry::Device(crate::sim::Device::BallPickup));

    play_at(&mut sim, Face::NegZ);

    assert_eq!(sim.magazine, MAGAZINE_MAX - 1);
    assert_eq!(
        sim.field.count_pickups(),
        1,
        "the container still holds the final +1"
    );
}

/// The run's own clock counts every live frame — aiming included — and stops
/// with the run. It is the container panel's timer, not the round's flight time.
#[test]
fn the_run_clock_counts_every_live_frame() {
    let mut sim = Sim::new(4);
    assert_eq!(sim.run_secs, 0.0, "a fresh run starts at zero");

    // Time passes while the player is still aiming.
    sim.update(0.2, &[]);
    assert!(
        (sim.run_secs - 0.2).abs() < 1e-6,
        "aiming counts, not only flight: {}",
        sim.run_secs
    );

    // And while a volley is out.
    let (muzzle, dir) = shot_at(Face::NegZ);
    assert!(sim.fire(muzzle, dir));
    sim.update(0.2, &[]);
    assert!(
        (sim.run_secs - 0.4).abs() < 1e-6,
        "the flight counts too: {}",
        sim.run_secs
    );

    // Once the container is full the run is over, and so is its clock.
    sim.state = State::Lost;
    sim.update(0.2, &[]);
    assert!(
        (sim.run_secs - 0.4).abs() < 1e-6,
        "a finished run's clock stops: {}",
        sim.run_secs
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
    assert_eq!(
        sim.round, 2,
        "while the container panel is on the next round"
    );
}

/// Every round the field grows by one scatter: the round's own batch of blocks,
/// one pickup and up to three lasers and scramblers, all placed at random in the
/// container. The batch doubles every ten rounds.
#[test]
fn every_round_scatters_its_batch_a_pickup_and_up_to_three_devices() {
    let mut sim = Sim::new(17);
    for round in 0..12 {
        let seen = sim.events.len();
        play_at(&mut sim, Face::ALL[round % Face::ALL.len()]);
        let (gen, new_blocks) = sim.events[seen..]
            .iter()
            .find_map(|event| match event {
                crate::sim::Event::Grown { gen, new_blocks } => Some((*gen, new_blocks.clone())),
                _ => None,
            })
            .unwrap_or_else(|| panic!("round {} scattered no batch", round + 1));
        // The seed core is batch 1, so a round's scatter is its number + 1.
        assert_eq!(
            gen.blocks,
            blocks_per_round(round as u32 + 2),
            "round {} blocks",
            round + 1
        );
        assert_eq!(gen.pickups, 1, "round {} pickups", round + 1);
        assert!(
            gen.lasers + gen.scramblers <= DEVICES_PER_ROUND_MAX as i32,
            "round {} devices",
            round + 1
        );
        assert_eq!(
            new_blocks.len(),
            gen.blocks as usize,
            "round {} names every block it grew",
            round + 1
        );
        assert!(new_blocks
            .iter()
            .all(|(i, j, k)| { sim.field.get(*i, *j, *k).block().is_some() }));
    }
}

/// Endless keeps the same devices and pickup generation, but its block batch
/// never grows beyond the fixed thirty-two.
#[test]
fn endless_scatters_thirty_two_blocks_every_round() {
    let mut sim = Sim::with_mode(17, BallType::Standard, GameMode::Endless);
    for round in 0..3 {
        let seen = sim.events.len();
        play_at(&mut sim, Face::ALL[round % Face::ALL.len()]);
        let gen = sim.events[seen..]
            .iter()
            .find_map(|event| match event {
                crate::sim::Event::Grown { gen, .. } => Some(*gen),
                _ => None,
            })
            .expect("the endless round scattered");
        assert_eq!(gen.blocks, ENDLESS_BLOCKS_PER_ROUND);
        assert!(
            gen.lasers + gen.scramblers <= DEVICES_PER_ROUND_MAX as i32,
            "devices still use the existing cap"
        );
        assert_eq!(sim.state, State::Ready);
    }
}

/// At the endless threshold the round still advances, but it stops adding
/// blocks and devices. A full container is not a loss in this mode.
#[test]
fn endless_stops_scattering_at_nine_hundred_cells_and_never_loses() {
    let mut sim = Sim::with_mode(23, BallType::Standard, GameMode::Endless);
    sim.field.clear();
    let mut filled = 0;
    'container: for k in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for i in INNER_MIN..=INNER_MAX {
                if filled == ENDLESS_SPAWN_LIMIT {
                    break 'container;
                }
                sim.field.set(i, j, k, Entry::Block(Block { hp: 1 }));
                filled += 1;
            }
        }
    }
    assert_eq!(sim.field.count_filled(), ENDLESS_SPAWN_LIMIT);
    let container = sim.field.entries().to_vec();
    let seen = sim.events.len();

    play_at(&mut sim, Face::NegZ);

    assert_eq!(sim.round, 2, "the played round still advances");
    assert_eq!(sim.field.entries(), container, "no content was added");
    let gen = sim.events[seen..]
        .iter()
        .find_map(|event| match event {
            crate::sim::Event::Grown { gen, .. } => Some(*gen),
            _ => None,
        })
        .expect("the round reports its empty scatter");
    assert_eq!(gen, crate::sim::generate::RoundGen::default());
    assert_eq!(sim.state, State::Ready, "endless has no loss state");
}

/// The hit point curve is unchanged: the seed core is one hit point, and the
/// blocks a round scatters arrive one hit point tougher than the round before.
#[test]
fn each_round_s_blocks_arrive_one_hit_point_tougher() {
    let mut sim = Sim::new(5);
    // An empty container, so the shot hits nothing and every block standing after it
    // is the batch the round just scattered.
    sim.field.clear();
    play_at(&mut sim, Face::NegZ);

    let blocks: Vec<i32> = sim
        .field
        .entries()
        .iter()
        .filter_map(|entry| entry.block().map(|block| block.hp))
        .collect();
    assert_eq!(
        blocks.len(),
        blocks_per_round(2) as usize,
        "the round scattered its own batch"
    );
    assert!(
        blocks.iter().all(|hp| *hp == 2),
        "the first scatter is two hit points, one more than the seed core: {blocks:?}"
    );
}

#[test]
fn one_shot_ends_one_round_and_scatters_one_batch() {
    // The player's report of a round that sometimes seems to advance twice: a
    // shot, a whole run of them, can only ever end one round and add one batch
    // of blocks to the container.
    for seed in 0..8u64 {
        let mut sim = Sim::new(seed);
        let mut rounds = 0;
        while sim.state != State::Lost {
            let seen = sim.events.len();
            play_at(&mut sim, Face::ALL[rounds % Face::ALL.len()]);
            rounds += 1;
            assert!(
                rounds < CONTAINER_CAPACITY,
                "seed {seed}: the run never ends"
            );
            let grew = sim.events[seen..]
                .iter()
                .filter(|event| matches!(event, crate::sim::Event::Grown { .. }))
                .count();
            assert_eq!(
                grew, 1,
                "seed {seed}, round {rounds}: one shot scatters one batch, not two"
            );
            assert_eq!(
                sim.round,
                rounds as u32 + 1,
                "seed {seed}: one shot advanced one round"
            );
        }
        assert!(
            sim.field.is_full(),
            "seed {seed}: the run ends only with the container full"
        );
    }
}

/// A run goes on for as long as the container has a free cell, and ends the moment
/// the scatter fills the last one.
#[test]
fn the_run_ends_when_the_container_is_full() {
    let mut sim = Sim::new(7);
    play_at(&mut sim, Face::NegZ);
    assert_eq!(
        sim.state,
        State::Ready,
        "an open container is not the ending"
    );
    assert!(!sim.field.is_full());

    // Leave exactly one cell free: the next round's scatter takes it and the run
    // is over.
    sim.field.clear();
    for k in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for i in INNER_MIN..=INNER_MAX {
                sim.field.set(i, j, k, Entry::Block(Block { hp: 1 }));
            }
        }
    }
    sim.field.set(INNER_MIN, INNER_MIN, INNER_MIN, Entry::Empty);
    assert!(!sim.field.is_full(), "one cell is still space to grow");

    let seen = sim.events.len();
    play_at(&mut sim, Face::NegZ);

    assert_eq!(
        sim.state,
        State::Lost,
        "the container is full: the run is over"
    );
    assert!(sim.field.is_full());
    assert!(
        sim.events[seen..]
            .iter()
            .any(|event| matches!(event, crate::sim::Event::Grown { .. })),
        "the round that filled the container still scattered its batch"
    );
    assert_eq!(
        sim.rounds_survived(),
        sim.round - 1,
        "the summary counts the round that was played"
    );
}

#[test]
fn restarting_clears_everything_the_last_run_left_behind() {
    let mut sim = Sim::new(4);
    play_at(&mut sim, Face::NegZ);
    play_at(&mut sim, Face::NegZ);
    sim.score = 42;
    sim.restart(8);
    assert_eq!(sim.round, 1);
    assert_eq!(sim.score, 0);
    assert_eq!(sim.magazine, 1);
    assert_eq!(sim.run_secs, 0.0, "and the run's clock starts over");
    assert!(sim.balls.is_empty());
    assert_eq!(
        sim.field.count_blocks(),
        SEED_BLOCKS as usize,
        "a fresh run starts from the seed core alone"
    );
    assert!(
        sim.field
            .entries()
            .iter()
            .all(|entry| entry.block().is_none_or(|block| block.hp == 1)),
        "and every block of the core is one hit point"
    );
}
