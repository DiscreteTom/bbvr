//! The title and a run share the same ball feedback.

use draclyn::ecs::prelude::{QueryState, World};
use draclyn::{AudioStreamPlayer2D, PlaybackSettings};

use super::*;
use crate::game::audio::Sfx;
use crate::game::components::{Aim, CubePose, Game, Views};
use crate::game::effects::Effects;
use crate::sim::Sim;

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Sfx::new());
    world.insert_resource(Effects::default());
    world.insert_resource(Views::default());
    world.insert_resource(CubePose::default());
    world.insert_resource(Aim::default());
    world.insert_resource(Game(Sim::new(1)));
    world
}

fn voices(world: &mut World) -> Vec<(Vec<u8>, f32)> {
    let mut players = QueryState::<(&AudioStreamPlayer2D, &PlaybackSettings)>::new(world);
    players
        .iter(world)
        .map(|(player, settings)| (player.stream.as_bytes().to_vec(), settings.speed))
        .collect()
}

#[test]
fn a_menu_impact_uses_the_run_s_collision_voice() {
    let at = Vec3::new(0.1, 0.2, -0.8);
    let mut run = world();
    block_hit(&mut run, crate::sim::grid::cell_at(at), true);

    let mut menu = world();
    impact(&mut menu, at, true);

    assert_eq!(
        voices(&mut menu),
        voices(&mut run),
        "the menu reuses the run's collision clip and pitch"
    );
}

#[test]
fn a_hit_shard_uses_the_blocks_colour_before_damage() {
    let mut world = world();
    let cell = (4, 4, 4);
    {
        let mut game = world.resource_mut::<Game>();
        game.0.field.clear();
        game.0.field.set(
            cell.0,
            cell.1,
            cell.2,
            crate::sim::grid::Entry::Block(crate::sim::grid::Block { hp: 7 }),
        );
    }

    assert_eq!(
        hit_color(&world, cell, false),
        crate::game::tuning::block_color(8),
        "one hit leaves seven points, so the shard wears the colour the block had on contact"
    );
    assert_eq!(
        hit_color(&world, cell, true),
        crate::game::tuning::block_color(1),
        "a destroyed block can only have been on its last hit point"
    );
}

#[test]
fn damage_that_leaves_a_block_standing_still_starts_a_score_flight() {
    let mut world = world();
    world.insert_resource(crate::game::score_popup::ScorePopups::new());
    let container = world.spawn(draclyn::Transform::default()).id();
    let score = crate::game::container_score::spawn(&mut world, container).unwrap();
    world.insert_resource(score);

    block_hit(&mut world, (4, 4, 4), false);

    assert_eq!(
        world
            .resource::<crate::game::score_popup::ScorePopups>()
            .active_len(),
        1,
        "every hit point earns a point and its +1 flight, even when the block survives"
    );
}
