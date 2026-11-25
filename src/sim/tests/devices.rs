//! Devices: things a shot passes through, and what one round does with them.
//!
//! A device has no volume and no collision: it is a cell a ball crosses into,
//! and crossing in is the whole trigger. So a laser fires for every ball that
//! reaches it, a scrambler sends every ball somewhere new, and the guaranteed
//! pickup is the one that is settled on the spot. A laser or a scrambler the
//! round was used on leaves the field when that round ends; one that nothing
//! reached waits where it is.

use super::super::devices::{self, Device};
use super::super::face::Face;
use super::super::grid::{self, cell_center, Entry};
use super::*;

/// Fire a volley of `balls` straight through the cell `at`.
fn volley_through(sim: &mut Sim, at: (i32, i32, i32), balls: u32) -> Flight {
    sim.magazine = balls;
    assert!(sim.fire(muzzle_for(at), Vec3::Z), "the round armed");
    let mut flight = Flight::default();
    for _ in 0..600 {
        flight.step(sim, STEP);
        if sim.pending == 0
            && flight
                .balls
                .iter()
                .all(|ball| ball.pos.z > cell_center(at.0, at.1, at.2).z)
        {
            break;
        }
    }
    flight
}

#[test]
fn a_ball_passes_through_every_kind_of_device() {
    for device in [
        Device::laser(&mut Rng::new(1)),
        Device::BallPickup,
        Device::scrambler(),
    ] {
        let mut sim = at_rest_sim();
        sim.field.clear();
        sim.field.set(4, 4, 4, Entry::Device(device));
        let flight = volley_through(&mut sim, (4, 4, 4), 1);

        assert!(!sim.events.is_empty(), "{device:?} was triggered");
        let ball = flight.balls.first().expect("the ball is still out");
        assert!(
            ball.pos.z > cell_center(4, 4, 4).z,
            "the ball is past {device:?}: a shot passes through, it does not bounce"
        );
        if !matches!(device, Device::Scrambler { .. }) {
            assert!(
                ball.dir.z > 0.0,
                "the ball was turned around by {device:?}: {:?}",
                ball.dir
            );
        }
    }
}

#[test]
fn a_laser_fires_for_every_ball_that_reaches_it() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    sim.field
        .set(4, 4, 4, Entry::Device(Device::laser(&mut Rng::new(1))));
    volley_through(&mut sim, (4, 4, 4), 4);

    let fired = sim
        .events
        .iter()
        .filter(|event| matches!(event, Event::Laser { .. }))
        .count();
    assert_eq!(fired, 4, "every ball that reaches a laser fires it");
}

#[test]
fn a_laser_names_only_the_cells_whose_blocks_it_shatters() {
    let mut field = Field::new();
    field.clear();
    field.set(4, 4, 1, Entry::Block(crate::sim::Block { hp: 1 }));
    field.set(4, 4, 10, Entry::Block(crate::sim::Block { hp: 2 }));

    let shot = devices::fire_laser(&mut field, (4, 4, 4), devices::AXIS_Z);

    assert!(shot.cells.contains(&(4, 4, 1)));
    assert!(shot.cells.contains(&(4, 4, 10)));
    assert_eq!(shot.destroyed, 1);
    assert_eq!(
        shot.destroyed_cells,
        vec![(4, 4, 1)],
        "the surviving two-hit-point block is not named as broken"
    );
}

#[test]
fn a_laser_scores_every_block_it_hits() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    sim.field.set(
        4,
        4,
        4,
        Entry::Device(Device::Laser {
            axes: devices::AXIS_Z,
            triggered: false,
        }),
    );
    sim.field
        .set(4, 4, 1, Entry::Block(crate::sim::Block { hp: 1 }));
    sim.field
        .set(4, 4, 10, Entry::Block(crate::sim::Block { hp: 2 }));
    let before = sim.score;

    volley_through(&mut sim, (4, 4, 4), 1);

    assert_eq!(sim.damage_this_round, 2, "both struck blocks take damage");
    assert_eq!(
        sim.blocks_smashed, 1,
        "only the block the laser destroys counts as smashed"
    );
    assert_eq!(sim.smashed_this_round(), 1);
    assert_eq!(
        sim.score - before,
        2 * SCORE_PER_BLOCK_HIT,
        "the surviving and shattered blocks each score one point, while the laser itself adds nothing"
    );
}

#[test]
fn a_scrambler_sends_every_ball_that_reaches_it_somewhere_new() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    sim.field.set(4, 4, 4, Entry::Device(Device::scrambler()));
    volley_through(&mut sim, (4, 4, 4), 4);

    let scrambled = scrambles(&sim);
    assert_eq!(
        scrambled, 4,
        "every ball that reaches a scrambler is sent somewhere new"
    );
}

/// How many times a scrambler has thrown a ball off, by the rules' own count:
/// the anti-loop's own scrambler is a different event and is not one of them.
fn scrambles(sim: &Sim) -> usize {
    sim.events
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
        .count()
}

/// Fly the ball at `slot` from `from` to `to` over one frame, the way the
/// physics world reports it, and answer whether that crossing threw it off.
///
/// The rules read a device by the cells the reported segment passes through, so
/// this is a crossing and nothing else: the ball is put where the test wants
/// it, and the line it is flying stays the test's business.
fn cross(sim: &mut Sim, slot: usize, from: Vec3, to: Vec3) -> bool {
    sim.balls[slot].pos = from;
    let id = sim.balls[slot].id;
    let dir = sim.balls[slot].dir;
    let before = scrambles(sim);
    sim.update(
        STEP,
        &[BallReport {
            id,
            pos: to,
            dir,
            hits: Vec::new(),
        }],
    );
    scrambles(sim) > before
}

/// A ball a scrambler has just thrown off is left alone until it has flown
/// clear of that scrambler.
///
/// This is the cure for a ball boxed in by blocks. A scramble keeps a share of
/// the travel the ball came in with, so a ball turned into the block beyond the
/// scrambler comes straight back into the scrambler's own cell — and a
/// scrambler that sent it on again, and again, would be holding the shot it is
/// meant to throw off.
#[test]
fn a_scrambler_leaves_the_ball_it_has_just_thrown_off_alone() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    sim.field.set(4, 4, 5, Entry::Device(Device::scrambler()));
    sim.balls.push(Ball::with_ball_type(
        0,
        cell_center(4, 4, 4),
        Vec3::Z,
        BallType::Standard,
    ));
    sim.state = State::Resolving;

    assert!(
        cross(&mut sim, 0, cell_center(4, 4, 4), cell_center(4, 4, 5)),
        "the ball reached the scrambler and was thrown off"
    );
    assert!(
        !cross(&mut sim, 0, cell_center(4, 4, 6), cell_center(4, 4, 5)),
        "the ball came straight back into the cell it was thrown off in, and the \
         scrambler threw it off a second time inside its clear run"
    );

    // It is a clear *run*: it lasts as long as this ball takes to fly it, and
    // then the scrambler is a scrambler again.
    let run = SCATTER_LOCK_CELLS * CELL / BallType::Standard.speed();
    for _ in 0..(run / STEP).ceil() as usize + 2 {
        sim.update(STEP, &[]);
    }
    assert!(
        cross(&mut sim, 0, cell_center(4, 4, 6), cell_center(4, 4, 5)),
        "once the ball has flown clear, a crossing is a crossing again"
    );
}

/// The clear run is kept against the scrambler that gave it, not against the
/// ball: a shot that crosses a second scrambler is thrown off again as it
/// always was, even the moment after the first.
#[test]
fn a_second_scrambler_still_throws_the_ball_off() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    // The nearest two scramblers can stand: neighbouring cells, one cell apart.
    sim.field.set(4, 4, 4, Entry::Device(Device::scrambler()));
    sim.field.set(4, 4, 5, Entry::Device(Device::scrambler()));
    sim.balls.push(Ball::with_ball_type(
        0,
        cell_center(4, 4, 3),
        Vec3::Z,
        BallType::Standard,
    ));
    sim.state = State::Resolving;

    assert!(
        cross(&mut sim, 0, cell_center(4, 4, 3), cell_center(4, 4, 4)),
        "the first scrambler threw the shot off"
    );
    assert!(
        cross(&mut sim, 0, cell_center(4, 4, 4), cell_center(4, 4, 5)),
        "and the one next door threw it off again: the run is not the ball's own"
    );
}

/// The clear run is a distance, and the ball's own speed is what turns it into
/// the time the scrambler holds off for: the same three cells of flight for
/// every ball, so a quick one is free of the scrambler first.
#[test]
fn the_clear_run_is_a_distance_the_ball_flies() {
    for ball in BallType::ALL {
        let mut sim = at_rest_sim();
        sim.field.clear();
        sim.field.set(4, 4, 4, Entry::Device(Device::scrambler()));
        sim.balls
            .push(Ball::with_ball_type(0, cell_center(4, 4, 3), Vec3::Z, ball));
        sim.state = State::Resolving;
        assert!(cross(
            &mut sim,
            0,
            cell_center(4, 4, 3),
            cell_center(4, 4, 4)
        ));

        let run = sim.balls[0].scatter.secs * ball.speed();
        assert!(
            (run - SCATTER_LOCK_CELLS * CELL).abs() < 1e-4,
            "{ball:?} was given {run} m of clear run, not the design's {} m",
            SCATTER_LOCK_CELLS * CELL
        );
        assert!(
            run > 2.0 * CELL,
            "the run has to outlast the shortest trip back into the scrambler's \
             own cell, which is one cell out and one cell back"
        );
    }
}

#[test]
fn a_scramble_is_a_cone_around_the_line_the_ball_came_in_on() {
    let mut rng = Rng::new(5);
    let mut seen: Vec<Vec3> = Vec::new();

    for _ in 0..512 {
        let dir = devices::scattered_direction(Vec3::X, SCATTER_CONE, &mut rng);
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
    let inward = devices::scattered_direction(Vec3::NEG_Z, SCATTER_CONE, &mut rng);
    assert!(
        inward.z < 0.0,
        "a ball that came in through the +Z face keeps going -Z: {inward:?}"
    );
}

#[test]
fn a_pickup_is_settled_once_and_the_next_ball_flies_through_nothing() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    sim.field.set(4, 4, 4, Entry::Device(Device::BallPickup));
    let flight = volley_through(&mut sim, (4, 4, 4), 2);

    let collected = sim
        .events
        .iter()
        .filter(|event| matches!(event, Event::BallPickup { .. }))
        .count();
    assert_eq!(collected, 1, "the pickup is worth one ball, once");
    assert!(
        sim.field.get(4, 4, 4).is_empty(),
        "and the pickup is settled on the spot"
    );
    assert!(
        flight.balls.iter().all(|ball| ball.dir.z > 0.0),
        "a ball flies straight through the empty cell"
    );
}

#[test]
fn the_golden_mystery_ball_is_consumed_and_reported() {
    let mut sim = at_rest_sim();
    sim.field.clear();
    sim.field.set(4, 4, 4, Entry::Device(Device::golden()));

    volley_through(&mut sim, (4, 4, 4), 1);

    assert_eq!(
        sim.events
            .iter()
            .filter(|event| matches!(event, Event::GoldenFound { .. }))
            .count(),
        1
    );
    assert!(
        sim.field.get(4, 4, 4).is_empty(),
        "the placeholder is settled when reached"
    );
}

#[test]
fn a_laser_that_fired_is_gone_by_the_next_round() {
    let mut sim = at_rest_sim();
    sim.field
        .set(4, 4, 4, Entry::Device(Device::laser(&mut Rng::new(1))));
    sim.magazine = 1;
    assert!(sim.fire(muzzle_for((4, 4, 4)), Vec3::Z));

    play_round(&mut sim);

    assert!(
        sim.events
            .iter()
            .any(|event| matches!(event, Event::Laser { .. })),
        "the shot reached the laser"
    );
    assert!(
        !matches!(
            sim.field.get(4, 4, 4),
            Entry::Device(Device::Laser {
                triggered: true,
                ..
            })
        ),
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

/// The sweep that takes a device out and the scatter that grows the field are
/// two halves of the one call that ends a round, so the cell a laser fired from
/// can hold a block by the end of the frame — with no frame in between in which
/// the container says it is empty.
///
/// The container is the view's to draw cell by cell, and what stands in a cell is
/// the whole of what the cell is: a block's collision, or a device's own
/// drawing. A transition the field makes in one frame is one the view has to
/// rebuild the cell for, which is what
/// `crate::game::field::tests::a_block_grown_over_a_device_takes_the_cell_from_it`
/// holds up.
#[test]
fn a_round_can_grow_a_block_into_the_cell_a_laser_fired_from() {
    let at = (4, 4, 4);
    let away = (5, 5, 5);

    // One round, played from the end it is written down at: the container holds
    // everything but two cells, one of which is where a laser of this round
    // fired its last shot from.
    let round_ending = |seed: u64| {
        let mut sim = Sim::new(seed);
        sim.field.clear();
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    if (i, j, k) != at && (i, j, k) != away {
                        sim.field.set(i, j, k, block(1));
                    }
                }
            }
        }
        sim.field.set(
            at.0,
            at.1,
            at.2,
            Entry::Device(Device::Laser {
                axes: devices::AXIS_X,
                triggered: true,
            }),
        );
        // The volley is home: the next frame is the one that ends the round.
        sim.state = State::Resolving;
        sim.round_contact = true;
        sim.update(STEP, &[]);
        assert!(
            sim.finish_completed_round(),
            "the test has no score panel to wait for"
        );
        sim
    };

    // The sweep leaves two cells, and the round's pickup and its first block
    // take one each, drawn one after the other. Which way round that falls is
    // the container's own business; the test is about the round that lands the block
    // in the laser's cell.
    let seed = (0..64)
        .find(|seed| {
            matches!(
                round_ending(*seed).field.get(at.0, at.1, at.2),
                Entry::Block(_)
            )
        })
        .expect("64 rounds, and not one grew a block over the laser: the draw is stuck");
    let sim = round_ending(seed);

    assert_eq!(sim.round, 2, "the round ended");
    assert_eq!(
        sim.state,
        State::Lost,
        "and its scatter filled the container's last cell"
    );
    assert!(
        matches!(sim.field.get(at.0, at.1, at.2), Entry::Block(_)),
        "the laser's own cell holds the block the round grew into it: {:?}",
        sim.field.get(at.0, at.1, at.2)
    );
    assert!(
        matches!(
            sim.field.get(away.0, away.1, away.2),
            Entry::Device(Device::BallPickup)
        ),
        "and the pickup the round deals went to the cell next to it"
    );
}

#[test]
fn a_scrambler_that_scrambled_is_gone_by_the_next_round() {
    let mut sim = at_rest_sim();
    sim.field.set(4, 4, 4, Entry::Device(Device::scrambler()));
    let muzzle = muzzle_for((4, 4, 4));
    assert!(sim.fire(muzzle, Vec3::Z));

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
        !matches!(
            sim.field.get(4, 4, 4),
            Entry::Device(Device::Scrambler { triggered: true })
        ),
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
    sim.balls.push(Ball::with_ball_type(
        0,
        cell_center(4, 4, 4),
        Vec3::Z,
        BallType::Standard,
    ));
    sim.state = State::Resolving;
    // The anti-loop intervention stands in for a round that reached something;
    // this test is about the triggered scrambler leaving with that round.
    sim.round_contact = true;

    sim.update(STEP, &[]);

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
    sim.update(STEP, &[]);

    assert!(
        sim.finish_completed_round(),
        "the test has no score panel to wait for"
    );
    assert_eq!(sim.round, 2, "the round ended");
    assert!(
        !matches!(
            sim.field.get(4, 4, 4),
            Entry::Device(Device::Scrambler { triggered: true })
        ),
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

/// The intervention is one throw. The scrambler the cube puts on a stalled
/// ball's path is the one that has just thrown that ball off, so it owes the
/// ball the same clear run any other scrambler does — and the ball keeps the
/// line the cube gave it rather than being thrown off again by the very cell
/// the cube put in its way.
#[test]
fn the_anti_loop_s_own_scrambler_leaves_the_ball_it_threw_off_alone() {
    let mut sim = at_rest_sim();
    // A scrambler of the round's own, one cell beyond the stalled ball.
    sim.field.set(4, 4, 5, Entry::Device(Device::scrambler()));
    sim.since_impact = LOOP_TIMEOUT;
    sim.balls.push(Ball::with_ball_type(
        0,
        cell_center(4, 4, 4),
        Vec3::Z,
        BallType::Standard,
    ));
    sim.state = State::Resolving;

    sim.update(STEP, &[]);

    let placed = sim.events.iter().find_map(|event| match event {
        Event::Scrambled {
            spawned_at: Some(cell),
            ..
        } => Some(*cell),
        _ => None,
    });
    assert_eq!(
        placed,
        Some((4, 4, 4)),
        "the cube put its own scrambler on the stalled ball's path"
    );

    assert!(
        !cross(&mut sim, 0, cell_center(4, 4, 3), cell_center(4, 4, 4)),
        "the intervention's scrambler threw the same ball off a second time"
    );
    assert!(
        cross(&mut sim, 0, cell_center(4, 4, 4), cell_center(4, 4, 5)),
        "the round's own scrambler is a different cell, and still counts"
    );
}

#[test]
fn the_anti_loop_waits_for_a_ball_to_be_in_the_container() {
    let mut sim = at_rest_sim();
    // A ball on its way in from a container the player holds far away, with the
    // count already long past the timeout: there is nothing out there for the
    // cube to nudge, and nowhere legal for a scrambler to go.
    sim.since_impact = LOOP_TIMEOUT * 4.0;
    sim.balls.push(Ball::with_ball_type(
        0,
        Face::NegZ.normal() * (CUBE_HALF + 0.2),
        Vec3::Z,
        BallType::Standard,
    ));
    sim.state = State::Resolving;

    sim.update(STEP, &[]);

    assert!(
        !sim.events
            .iter()
            .any(|event| matches!(event, Event::Scrambled { .. })),
        "a ball still outside the container is left alone"
    );
    assert_eq!(
        sim.balls[0].phase,
        Phase::Approach,
        "and it is still on its way in"
    );
    assert_eq!(
        sim.since_impact, 0.0,
        "the count waits for the ball, so it gets the whole timeout on arrival"
    );
}

#[test]
fn the_anti_loop_never_places_anything_in_the_outer_layer() {
    let mut sim = at_rest_sim();
    // A ball bouncing around the layer the field never grows into.
    sim.balls.push(Ball::with_ball_type(
        0,
        cell_center(0, INNER_MIN, INNER_MIN),
        Vec3::Z,
        BallType::Standard,
    ));
    sim.since_impact = LOOP_TIMEOUT;
    sim.state = State::Resolving;

    sim.update(STEP, &[]);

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
