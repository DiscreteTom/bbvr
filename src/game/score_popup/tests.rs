use super::*;
use draclyn::UiText;

use crate::game::components::{Aim, Game};
use crate::game::flow;
use crate::sim::Sim;

fn popup_world() -> World {
    let mut world = World::new();
    let room = world.spawn(Transform::default()).id();
    world.insert_resource(flow::Run::Playing);
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(CubePose::default());
    world.insert_resource(Aim {
        head: Vec3::new(0.0, 1.6, 0.0),
        ..Aim::default()
    });
    let score = super::super::room_score::spawn(&mut world, room);
    world.insert_resource(score);
    world.insert_resource(ScorePopups::new());
    world
}

fn shown_score(world: &mut World) -> String {
    super::super::room_score::update(world, 0.0);
    let line = world
        .get::<UiText>(world.resource::<super::super::room_score::RoomScore>().text)
        .expect("the room panel's run text")
        .content
        .clone();
    line.split("SCORE ")
        .nth(1)
        .and_then(|rest| rest.split("    TIME").next())
        .expect("the score item in the run line")
        .to_string()
}

#[test]
fn every_block_hit_starts_its_own_shard() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 12;

    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4));
    spawn_for_block_hit(&mut world, (5, 4, 4), block_color(7));

    assert_eq!(
        world.resource::<ScorePopups>().active.len(),
        2,
        "two block eliminations make two cubes"
    );
    assert_eq!(
        shown_score(&mut world),
        "0 +10",
        "both hit points are held back until they reach the scoreboard"
    );
}

#[test]
fn the_popup_grows_then_shrinks_while_flying_and_credits_one_point() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 10;
    assert_eq!(shown_score(&mut world), "0 +10");

    world.resource_mut::<Game>().0.score = 11;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4));
    let popup = world.resource::<ScorePopups>().active[0].entity;
    let start = world.resource::<ScorePopups>().active[0].start;
    assert_eq!(
        shown_score(&mut world),
        "0 +10",
        "the UI waits for the popup"
    );

    update(&mut world, ROOM_SCORE_POPUP_SECS * 0.24);
    let grown = *world.get::<Transform>(popup).expect("the popup");
    assert!(
        grown.scale.x > 1.4,
        "the popup enlarges first: {:?}",
        grown.scale
    );
    let target = super::super::room_score::anchor(&world).expect("the score anchor");
    assert!(
        grown.translation.distance(target) < start.distance(target),
        "and it flies toward the scoreboard"
    );

    update(&mut world, ROOM_SCORE_POPUP_SECS * 0.45);
    let shrunk = *world.get::<Transform>(popup).expect("the popup");
    assert!(
        shrunk.scale.x < grown.scale.x,
        "then it shrinks: {:?} after {:?}",
        shrunk.scale,
        grown.scale
    );
    assert_eq!(shown_score(&mut world), "0 +10", "it has not arrived yet");

    update(&mut world, ROOM_SCORE_POPUP_SECS);
    assert!(world.resource::<ScorePopups>().active.is_empty());
    assert_eq!(
        shown_score(&mut world),
        "0 +11",
        "arrival releases exactly one block-hit point into the UI"
    );
}

#[test]
fn two_popups_credit_the_ui_one_at_a_time() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 12;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4));
    update(&mut world, ROOM_SCORE_POPUP_SECS * 0.85);
    spawn_for_block_hit(&mut world, (5, 4, 4), block_color(9));
    assert_eq!(shown_score(&mut world), "0 +10");

    update(&mut world, ROOM_SCORE_POPUP_SECS * 0.2);
    assert_eq!(
        shown_score(&mut world),
        "0 +11",
        "the first popup adds only its own point"
    );

    update(&mut world, ROOM_SCORE_POPUP_SECS);
    assert_eq!(
        shown_score(&mut world),
        "0 +12",
        "the second popup adds the next point"
    );
}

#[test]
fn the_scoreboard_text_pulses_when_a_plus_one_arrives() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4));
    let root = world.resource::<super::super::room_score::RoomScore>().root;

    update(&mut world, ROOM_SCORE_POPUP_SECS);
    super::super::room_score::update(&mut world, 0.0);
    assert_eq!(
        world.get::<Transform>(root).expect("the score panel").scale,
        Vec3::ONE
    );

    super::super::room_score::update(&mut world, ROOM_SCORE_PULSE_SECS * 0.3);
    let grown = world.get::<Transform>(root).expect("the score panel").scale;
    assert!(grown.x > 1.1, "arrival enlarges the score UI: {:?}", grown);

    super::super::room_score::update(&mut world, ROOM_SCORE_PULSE_SECS);
    assert_eq!(
        world.get::<Transform>(root).expect("the score panel").scale,
        Vec3::ONE,
        "and it settles back to its normal size"
    );
}

#[test]
fn a_hit_popup_is_a_small_cube_in_the_struck_blocks_colour() {
    let mut world = popup_world();
    let color = block_color(13);

    spawn_for_block_hit(&mut world, (4, 4, 4), color);

    let popup = world.resource::<ScorePopups>().active[0].entity;
    let mesh = world.get::<Mesh3D>(popup).expect("the popup mesh");
    assert!(
        mesh.texture.is_none(),
        "the popup is geometry, not a +1 bitmap"
    );
    assert_eq!(
        (mesh.color.r, mesh.color.g, mesh.color.b, mesh.color.a),
        (color.r, color.g, color.b, 1.0),
        "the shard keeps the colour of the block it came from"
    );
    assert_eq!(
        mesh.vertices.len(),
        24,
        "the popup is a cube rather than a flat card"
    );
    assert!(!mesh.unlit, "the shard uses the field's lit PBR material");
    assert_eq!(mesh.metallic, 0.0);
    assert_eq!(mesh.roughness, 0.5);
}
