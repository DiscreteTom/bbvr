use super::*;
use draclyn::UiText;

use crate::game::components::{Aim, Game};
use crate::game::flow;
use crate::sim::{Sim, State};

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
    let panel = super::super::room_score::spawn(&mut world, room);
    world.insert_resource(panel);
    world.insert_resource(ScorePopups::new());
    world
}

fn shown_stats(world: &mut World) -> (String, String) {
    super::super::room_score::update(world, 0.0);
    let panel = *world.resource::<super::super::room_score::RoomScore>();
    let score = world
        .get::<UiText>(panel.score_text)
        .expect("the first panel's score")
        .content
        .clone();
    let smashed = world
        .get::<UiText>(panel.smashed_text)
        .expect("the first panel's smashed count")
        .content
        .clone();
    (score, smashed)
}

#[test]
fn every_block_hit_starts_its_own_shard_for_the_first_panel() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 12;
    world.resource_mut::<Game>().0.state = State::Resolving;

    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), false);
    spawn_for_block_hit(&mut world, (5, 4, 4), block_color(7), false);

    assert_eq!(
        world.resource::<ScorePopups>().active.len(),
        2,
        "two block hits make two cubes"
    );
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +10".into(), "SMASHED 0 +0".into()),
        "both score points are held back until they reach the first panel"
    );
}

#[test]
fn a_destroying_hit_arrives_at_the_first_panel_and_credits_both_stats() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    world.resource_mut::<Game>().0.blocks_smashed = 1;
    world.resource_mut::<Game>().0.state = State::Resolving;
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +11".into(), "SMASHED 0 +1".into())
    );

    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), true);
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +10".into(), "SMASHED 0 +0".into()),
        "the UI waits for the flying block"
    );

    update(&mut world, ROOM_SCORE_POPUP_SECS);
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +11".into(), "SMASHED 0 +1".into()),
        "one destroying hit credits one score and one smashed block"
    );
}

#[test]
fn the_popup_grows_then_shrinks_while_flying_to_the_first_panel() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    world.resource_mut::<Game>().0.state = State::Resolving;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), false);
    let popup = world.resource::<ScorePopups>().active[0].entity;
    let start = world.resource::<ScorePopups>().active[0].start;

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
        "and it flies toward the first panel"
    );

    update(&mut world, ROOM_SCORE_POPUP_SECS * 0.45);
    let shrunk = *world.get::<Transform>(popup).expect("the popup");
    assert!(
        shrunk.scale.x < grown.scale.x,
        "then it shrinks: {:?} after {:?}",
        shrunk.scale,
        grown.scale
    );
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +10".into(), "SMASHED 0 +0".into()),
        "it has not arrived yet"
    );

    update(&mut world, ROOM_SCORE_POPUP_SECS);
    assert!(world.resource::<ScorePopups>().active.is_empty());
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +11".into(), "SMASHED 0 +0".into()),
        "arrival releases exactly one score point"
    );
}

#[test]
fn two_popups_credit_the_first_panel_one_at_a_time() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 12;
    world.resource_mut::<Game>().0.state = State::Resolving;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), false);
    update(&mut world, ROOM_SCORE_POPUP_SECS * 0.85);
    spawn_for_block_hit(&mut world, (5, 4, 4), block_color(9), false);

    update(&mut world, ROOM_SCORE_POPUP_SECS * 0.2);
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +11".into(), "SMASHED 0 +0".into()),
        "the first popup adds only its own point"
    );

    update(&mut world, ROOM_SCORE_POPUP_SECS);
    assert_eq!(
        shown_stats(&mut world),
        ("SCORE 0 +12".into(), "SMASHED 0 +0".into()),
        "the second popup adds the next point"
    );
}

#[test]
fn only_the_first_panel_pulses_when_a_plus_one_arrives() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    world.resource_mut::<Game>().0.state = State::Resolving;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), false);
    let panel = *world.resource::<super::super::room_score::RoomScore>();

    update(&mut world, ROOM_SCORE_POPUP_SECS);
    super::super::room_score::update(&mut world, 0.0);
    assert_eq!(
        world
            .get::<Transform>(panel.stats_root)
            .expect("the first panel")
            .scale,
        Vec3::ONE
    );
    assert_eq!(
        world
            .get::<Transform>(panel.info_root)
            .expect("the second panel")
            .scale,
        Vec3::ONE
    );

    super::super::room_score::update(&mut world, ROOM_STATS_PULSE_SECS * 0.3);
    let grown = world
        .get::<Transform>(panel.stats_root)
        .expect("the first panel")
        .scale;
    assert!(
        grown.x > 1.1,
        "arrival enlarges the first panel: {:?}",
        grown
    );
    assert_eq!(
        world
            .get::<Transform>(panel.info_root)
            .expect("the second panel")
            .scale,
        Vec3::ONE,
        "the information panel stays still"
    );

    super::super::room_score::update(&mut world, ROOM_STATS_PULSE_SECS);
    assert_eq!(
        world
            .get::<Transform>(panel.stats_root)
            .expect("the first panel")
            .scale,
        Vec3::ONE,
        "and it settles back to its normal size"
    );
}

#[test]
fn a_hit_popup_is_a_small_cube_in_the_struck_blocks_colour() {
    let mut world = popup_world();
    let color = block_color(13);

    spawn_for_block_hit(&mut world, (4, 4, 4), color, false);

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
