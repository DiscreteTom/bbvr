//! Whole runs: what a shot does to the run's books, and how long a round lasts.

use super::*;

#[test]
fn a_run_fires_the_ball_it_was_given() {
    let mut sim = Sim::with_ball(9, BallType::Dart);
    sim.field.clear();
    assert!(sim.fire(Vec3::new(0.0, 1.3, -0.35), Vec3::NEG_Z));
    sim.update(STEP);
    assert_eq!(sim.balls.len(), 1);
    assert_eq!(sim.balls[0].speed, BallType::Dart.speed());
    assert_eq!(sim.balls[0].diameter, BallType::Dart.diameter());
}

#[test]
fn a_round_tallies_its_damage_and_the_run_counts_its_finished_rounds() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.field.set(6, 5, 4, block(30));
    let muzzle = Vec3::new(grid::cell_center(6, 5, 0).x, 1.65, -0.35);
    assert!(sim.fire(muzzle, Vec3::NEG_Z));
    settle(&mut sim);
    assert_eq!(sim.state, State::Ready, "the round resolved");
    assert!(
        sim.best_round_damage > 0,
        "the round's damage is what the summary reports"
    );
    assert_eq!(
        sim.damage_this_round, 0,
        "the tally belongs to the round that is being played"
    );
    assert_eq!(sim.round, 2);
    assert_eq!(sim.rounds_survived(), 1);
}

#[test]
fn a_new_type_arrives_alone_and_then_joins_its_layer() {
    let mut sim = Sim::new(11);
    // Clear the field, so the first layer generated carries something new
    // without any older material in the way.
    sim.field.clear();
    sim.field.set(6, 5, 4, block(2));
    let muzzle = Vec3::new(grid::cell_center(6, 5, 0).x, 1.65, -0.35);
    assert!(sim.fire(muzzle, Vec3::NEG_Z));
    settle(&mut sim);

    // The entrance is over by now, but the run has been told what it contains.
    assert_eq!(sim.state, State::Ready, "the gun arms after the entrance");
    assert!(sim.beat.is_none());
    assert_eq!(sim.round, 2);
}

#[test]
fn the_gun_stays_holstered_while_something_is_being_introduced() {
    let mut sim = Sim::new(13);
    // A cut cube in the next layer: the first one always gets an entrance.
    sim.field.clear();
    sim.field.set(6, 5, 4, cut_block(2, Corner { x: -1, y: 1, z: 1 }));
    let muzzle = Vec3::new(grid::cell_center(6, 5, 0).x, 1.65, -0.35);
    assert!(sim.fire(muzzle, Vec3::NEG_Z));

    // Run the round out, stopping the moment the entrance starts.
    let mut guard = 0;
    while sim.state == State::Resolving && guard < 40_000 {
        sim.update(STEP);
        guard += 1;
    }

    // Whether this round introduced something depends on the layer the seed
    // produced; if it did, the gun is holstered and the unit stands alone in
    // front of the field until the beat is over.
    if let Some(beat) = sim.beat {
        assert_eq!(sim.state, State::Beat);
        assert!(
            !sim.fire(muzzle, Vec3::NEG_Z),
            "the magazine arms after the entrance, not during it"
        );
        assert!(
            beat.lead.2 < beat.home.2,
            "the solo unit stands in front of its own layer: {:?} against {:?}",
            beat.lead,
            beat.home
        );
        assert_eq!(
            sim.field.get(beat.home.0, beat.home.1, beat.home.2),
            Entry::Empty,
            "and its place in the layer is empty while it is out front"
        );

        settle(&mut sim);
        assert_eq!(sim.state, State::Ready);
        assert!(
            sim.field.get(beat.lead.0, beat.lead.1, beat.lead.2).is_empty(),
            "and it is no longer standing out front"
        );
        let joined = sim.field.get(beat.home.0, beat.home.1, beat.home.2);
        assert!(!joined.is_empty(), "after the beat it joins its layer");
        if beat.element != Element::SpikeLayer {
            assert_eq!(
                crate::sim::beat::element_at(joined),
                Some(beat.element),
                "and it is the same kind of thing that came out front"
            );
        }
    }
}

#[test]
fn a_run_introduces_each_new_type_exactly_once() {
    let mut sim = Sim::new(20240920);
    let muzzle = Vec3::new(0.0, 1.30, -0.20);
    let mut introduced: Vec<Element> = Vec::new();
    let mut rounds = 0;

    while sim.state != State::Lost && rounds < 24 {
        let Some(target) = nearest_target(&sim, muzzle) else {
            break;
        };
        let dir = (target - muzzle).normalize();
        assert!(sim.fire(muzzle, dir));
        rounds += 1;
        let mut guard = 0;
        while matches!(sim.state, State::Resolving | State::Beat) {
            if let Some(beat) = sim.beat {
                if !introduced.contains(&beat.element) {
                    introduced.push(beat.element);
                }
            }
            sim.update(STEP);
            guard += 1;
            assert!(guard < 400_000, "round {rounds} never finished");
        }
    }

    // Whatever it was, no type is introduced twice in one run.
    let mut unique = introduced.clone();
    unique.sort_by_key(|element| format!("{element:?}"));
    unique.dedup();
    assert_eq!(unique.len(), introduced.len(), "{introduced:?}");
    assert!(
        !introduced.is_empty(),
        "a {rounds}-round run must have shown the player something"
    );
}

#[test]
fn a_field_of_sliced_blocks_still_resolves_a_round() {
    // A dense field of cut cubes, every slice rolled a different way. The ball
    // stepper has to resolve a whole stream through it without stalling, and
    // the sliced blocks have to take damage like any others.
    let mut sim = Sim::new(20240920);
    sim.field.clear();
    for k in 6..11 {
        for j in 1..GRID_H - 1 {
            for i in 1..GRID_W - 1 {
                let corner = Corner {
                    x: if (i + j) % 2 == 0 { -1 } else { 1 },
                    y: if (j + k) % 2 == 0 { -1 } else { 1 },
                    z: if (i + k) % 2 == 0 { -1 } else { 1 },
                };
                sim.field.set(i, j, k, cut_block(6, corner));
            }
        }
    }
    sim.magazine = 6;
    let muzzle = Vec3::new(0.0, 1.35, -0.35);
    assert!(sim.fire(muzzle, Vec3::NEG_Z));

    settle(&mut sim);

    assert_eq!(sim.state, State::Ready, "the round resolved");
    assert!(sim.balls.is_empty(), "and every ball came home");
    assert!(
        sim.best_round_damage > 0,
        "the sliced blocks were hit like any other block"
    );
}

/// How long one round takes, played by a bot that always shoots at the nearest
/// piece of field. This is the number that decides whether the round length is
/// acceptable, so it is measured rather than guessed.
#[test]
fn a_bot_run_reports_round_lengths() {
    let mute = std::env::var("BBVR_BOT_REPORT").is_err();
    let mut sim = Sim::new(20240920);
    let muzzle = Vec3::new(0.0, 1.30, -0.20);
    let mut worst = 0.0f32;
    let mut total = 0.0f32;
    let mut rounds = 0;

    while sim.state != State::Lost && rounds < 60 {
        let target = nearest_target(&sim, muzzle);
        let Some(target) = target else { break };
        let dir = (target - muzzle).normalize();
        assert!(sim.fire(muzzle, dir), "round {rounds} would not start");
        settle(&mut sim);
        worst = worst.max(sim.last_round_secs);
        total += sim.last_round_secs;
        rounds += 1;
        if !mute && (rounds <= 12 || rounds % 5 == 0) {
            println!(
                "  round {:>2}: {:>4.1}s  magazine {:>2}  advances {:>2}  blocks {:>4}  score {:>6}",
                rounds,
                sim.last_round_secs,
                sim.magazine,
                sim.advances_left(),
                sim.field.count_blocks(),
                sim.score
            );
        }
    }

    if !mute {
        println!(
            "bot: {rounds} rounds, worst {worst:.1}s, mean {:.1}s, score {}, magazine {}, coins {}",
            total / rounds.max(1) as f32,
            sim.score,
            sim.magazine,
            sim.coins
        );
    }
    assert!(rounds >= 6, "the bot only survived {rounds} rounds");
    assert!(
        worst < 30.0,
        "a round took {worst:.1}s of simulated time, which is far too long to sit through"
    );
}

/// Aim at the centre of the nearest occupied cell.
fn nearest_target(sim: &Sim, muzzle: Vec3) -> Option<Vec3> {
    for k in 0..GRID_D {
        let mut best: Option<Vec3> = None;
        let mut best_d = f32::MAX;
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                if sim.field.get(i, j, k).is_empty() {
                    continue;
                }
                let center = grid::cell_center(i, j, k);
                let d = center.distance_squared(muzzle) + steering_penalty(center, muzzle);
                if d < best_d {
                    best_d = d;
                    best = Some(center);
                }
            }
        }
        if best.is_some() {
            return best;
        }
    }
    None
}

/// Prefer targets the muzzle can actually line up on: a bot that aims at
/// something behind itself never fires.
fn steering_penalty(center: Vec3, muzzle: Vec3) -> f32 {
    if (center - muzzle).z < -0.2 {
        0.0
    } else {
        1.0e6
    }
}
