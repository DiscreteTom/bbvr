use super::*;
use draclyn::ecs::prelude::World;
use draclyn::{Transform, Vec3};

use crate::game::balls::Balls;
use crate::game::components::Aim;
use crate::game::touches::Touches;
use crate::game::tuning::{block_color, CONTAINER_SCORE_POPUP_SECS};
use crate::game::{container_score, flow, score_popup};
use crate::sim::grid::{cell_center, Block, Entry};
use crate::sim::tuning::CUBE_HALF;
use crate::sim::{BallReport, Event, Sim, State};

fn world_with_completed_hit() -> World {
    let cell = (4, 4, 4);
    let mut sim = Sim::new(1);
    sim.field.clear();
    sim.magazine = 1;
    sim.field
        .set(cell.0, cell.1, cell.2, Entry::Block(Block { hp: 2 }));
    let center = cell_center(cell.0, cell.1, cell.2);
    let muzzle = Vec3::new(center.x, center.y, -CUBE_HALF - 0.4);
    assert!(sim.fire(muzzle, Vec3::Z));

    // Let the rules spawn the ball, then report the hit and the completed
    // return together. The volley is home but its score flight has not begun
    // in the view yet.
    sim.update(0.0, &[]);
    let id = sim.balls[0].id;
    sim.update(
        0.0,
        &[BallReport {
            id,
            pos: muzzle,
            dir: Vec3::NEG_Z,
            hits: vec![cell],
        }],
    );
    assert!(sim.balls.is_empty());
    assert_eq!(sim.state, State::Resolving);

    let mut world = World::new();
    let container = world.spawn(Transform::default()).id();
    world.insert_resource(Game(sim));
    world.insert_resource(CubePose::default());
    world.insert_resource(Aim::default());
    world.insert_resource(flow::Run::Playing);
    world.insert_resource(Balls::default());
    world.insert_resource(Touches::default());
    world.insert_resource(score_popup::ScorePopups::new());
    let panel = container_score::spawn(&mut world, container).unwrap();
    world.insert_resource(panel);
    world
}

#[test]
fn the_round_waits_for_every_block_hit_point_to_reach_the_run_panel() {
    let mut world = world_with_completed_hit();
    let cell = (4, 4, 4);

    score_popup::spawn_for_block_hit(&mut world, cell, block_color(2), false);
    score_popup::update(&mut world, CONTAINER_SCORE_POPUP_SECS * 0.8);
    score_popup::spawn_for_block_hit(&mut world, cell, block_color(1), false);
    score_popup::update(&mut world, CONTAINER_SCORE_POPUP_SECS * 0.3);

    assert_eq!(
        world.resource::<score_popup::ScorePopups>().active_len(),
        1,
        "one score cube is still flying"
    );
    advance(&mut world, 0.0);
    assert_eq!(
        world.resource::<Game>().0.state,
        State::Resolving,
        "the round has not ended while a score cube is in flight"
    );
    assert_eq!(world.resource::<Game>().0.round, 1);
    assert!(
        !world
            .resource::<Game>()
            .0
            .events
            .iter()
            .any(|event| matches!(event, Event::RoundEnded { .. })),
        "no round-ending event has been emitted"
    );

    score_popup::update(&mut world, CONTAINER_SCORE_POPUP_SECS);
    assert_eq!(
        world.resource::<score_popup::ScorePopups>().active_len(),
        0,
        "every score cube has arrived"
    );
    container_score::update(&mut world, 0.0);

    advance(&mut world, 0.0);
    assert_eq!(
        world.resource::<Game>().0.state,
        State::Ready,
        "the round ends only after the final score has landed"
    );
    assert_eq!(world.resource::<Game>().0.round, 2);
    assert!(
        world
            .resource::<Game>()
            .0
            .events
            .iter()
            .any(|event| matches!(event, Event::RoundEnded { round: 1, .. })),
        "the completed round is the one that ends"
    );
}
