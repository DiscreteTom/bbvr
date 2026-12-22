use super::*;
use draclyn::{ChildOf, UiNode, UiText, Vec2};

use crate::game::components::{Aim, Game};
use crate::game::flow;
use crate::sim::{Sim, State};

const CONTAINER_HUD_CANVAS: Vec2 = Vec2::new(1960.0, 320.0);
const CONTAINER_HUD_STAT_FONT: f32 = 50.0;

fn popup_world() -> World {
    let mut world = World::new();
    let container = world.spawn(Transform::default()).id();
    world.insert_resource(flow::Run::Playing);
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(CubePose::default());
    world.insert_resource(Aim {
        head: Vec3::new(0.0, 1.6, 0.0),
        ..Aim::default()
    });
    let panel = super::super::container_score::spawn(&mut world, container).unwrap();
    world.insert_resource(panel);
    world.insert_resource(ScorePopups::new());
    world
}

fn shown_stats(world: &mut World) -> super::super::container_score::Stats {
    super::super::container_score::update(world, 0.0);
    let panel = *world.resource::<super::super::container_score::ContainerScore>();
    let content = |entity, what| {
        world
            .get::<UiText>(entity)
            .unwrap_or_else(|| panic!("the run panel's {what}"))
            .content
            .clone()
    };
    super::super::container_score::Stats {
        score: content(panel.score_text, "score"),
        score_gain: content(panel.score_gain_text, "score gain"),
        smashed: content(panel.smashed_text, "smashed count"),
        smashed_gain: content(panel.smashed_gain_text, "smashed gain"),
    }
}

fn stats(
    score: &str,
    score_gain: &str,
    smashed: &str,
    smashed_gain: &str,
) -> super::super::container_score::Stats {
    super::super::container_score::Stats {
        score: score.into(),
        score_gain: score_gain.into(),
        smashed: smashed.into(),
        smashed_gain: smashed_gain.into(),
    }
}

#[test]
fn every_block_hit_starts_its_own_shard_for_the_run_panel() {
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
        stats("SCORE 0", "+10", "SMASHED 0", ""),
        "both score points are held back until they reach the run panel"
    );
}

#[test]
fn a_destroying_hit_arrives_at_the_run_panel_and_credits_both_stats() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    world.resource_mut::<Game>().0.blocks_smashed = 1;
    world.resource_mut::<Game>().0.state = State::Resolving;
    assert_eq!(
        shown_stats(&mut world),
        stats("SCORE 0", "+11", "SMASHED 0", "+1")
    );

    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), true);
    assert_eq!(
        shown_stats(&mut world),
        stats("SCORE 0", "+10", "SMASHED 0", ""),
        "the UI waits for the flying block"
    );

    update(&mut world, CONTAINER_SCORE_POPUP_SECS);
    assert_eq!(
        shown_stats(&mut world),
        stats("SCORE 0", "+11", "SMASHED 0", "+1"),
        "one destroying hit credits one score and one smashed block"
    );
}

#[test]
fn the_popup_grows_then_shrinks_while_flying_to_the_run_panel() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    world.resource_mut::<Game>().0.state = State::Resolving;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), false);
    let start = world.resource::<ScorePopups>().active[0].start;

    update(&mut world, CONTAINER_SCORE_POPUP_SECS * 0.24);
    let grown = world.resource::<ScorePopups>().active[0].scale;
    assert!(grown > 1.4, "the popup enlarges first: {:?}", grown);
    let target = super::super::container_score::anchor(&world).expect("the score anchor");
    assert!(
        world.resource::<ScorePopups>().active[0]
            .at
            .distance(target)
            < start.distance(target),
        "and it flies toward the run panel"
    );

    update(&mut world, CONTAINER_SCORE_POPUP_SECS * 0.45);
    let shrunk = world.resource::<ScorePopups>().active[0].scale;
    assert!(
        shrunk < grown,
        "then it shrinks: {:?} after {:?}",
        shrunk,
        grown
    );
    assert_eq!(
        shown_stats(&mut world),
        stats("SCORE 0", "+10", "SMASHED 0", ""),
        "it has not arrived yet"
    );

    update(&mut world, CONTAINER_SCORE_POPUP_SECS);
    assert!(world.resource::<ScorePopups>().active.is_empty());
    assert_eq!(
        shown_stats(&mut world),
        stats("SCORE 0", "+11", "SMASHED 0", ""),
        "arrival releases exactly one score point"
    );
}

#[test]
fn two_popups_credit_the_run_panel_one_at_a_time() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 12;
    world.resource_mut::<Game>().0.state = State::Resolving;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), false);
    update(&mut world, CONTAINER_SCORE_POPUP_SECS * 0.85);
    spawn_for_block_hit(&mut world, (5, 4, 4), block_color(9), false);

    update(&mut world, CONTAINER_SCORE_POPUP_SECS * 0.2);
    assert_eq!(
        shown_stats(&mut world),
        stats("SCORE 0", "+11", "SMASHED 0", ""),
        "the first popup adds only its own point"
    );

    update(&mut world, CONTAINER_SCORE_POPUP_SECS);
    assert_eq!(
        shown_stats(&mut world),
        stats("SCORE 0", "+12", "SMASHED 0", ""),
        "the second popup adds the next point"
    );
}

#[test]
fn the_merged_panel_and_score_gain_pulse_when_a_plus_one_arrives() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    world.resource_mut::<Game>().0.state = State::Resolving;
    let panel = *world.resource::<super::super::container_score::ContainerScore>();
    super::super::container_score::update(&mut world, 0.0);
    assert_eq!(
        world
            .get::<UiNode>(panel.hud_panel)
            .map(|node| node.offset_max - node.offset_min),
        Some(CONTAINER_HUD_CANVAS)
    );
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), false);

    update(&mut world, CONTAINER_SCORE_POPUP_SECS);
    super::super::container_score::update(&mut world, 0.0);
    let font_size = |world: &World, text| {
        world
            .get::<UiText>(text)
            .and_then(|text| text.font_size)
            .expect("the label's font size")
    };
    let panel_size = |world: &World| {
        let node = world
            .get::<UiNode>(panel.hud_panel)
            .expect("the merged panel background");
        node.offset_max - node.offset_min
    };
    assert_eq!(
        world
            .get::<Transform>(panel.hud_root)
            .expect("the merged panel")
            .scale,
        Vec3::ONE
    );
    assert_eq!(
        world
            .get::<Transform>(panel.prompt_root)
            .expect("the operation panel")
            .scale,
        Vec3::ONE
    );
    assert_eq!(
        world.get::<ChildOf>(panel.hud_panel).map(|parent| parent.0),
        Some(panel.hud_root)
    );
    assert_eq!(
        world
            .get::<ChildOf>(draclyn::prefab::widget_owner(&world, panel.score_gain_text))
            .map(|parent| parent.0),
        Some(panel.hud_root),
        "the gain label is a sibling of the fixed panel background"
    );
    for total in [panel.score_text, panel.smashed_text] {
        assert_eq!(font_size(&world, total), CONTAINER_HUD_STAT_FONT);
    }
    for gain in [panel.score_gain_text, panel.smashed_gain_text] {
        assert_eq!(font_size(&world, gain), CONTAINER_HUD_STAT_FONT);
    }
    assert_eq!(panel_size(&world), CONTAINER_HUD_CANVAS);

    super::super::container_score::update(&mut world, CONTAINER_STAT_PULSE_SECS * 0.3);
    assert!(
        (font_size(&world, panel.score_gain_text)
            - CONTAINER_HUD_STAT_FONT * CONTAINER_STAT_PULSE_PEAK)
            .abs()
            < 1e-4,
        "a score-only arrival enlarges the score gain"
    );
    assert_eq!(
        font_size(&world, panel.smashed_gain_text),
        CONTAINER_HUD_STAT_FONT,
        "a score-only arrival leaves the smashed gain at its normal size"
    );
    for total in [panel.score_text, panel.smashed_text] {
        assert_eq!(
            font_size(&world, total),
            CONTAINER_HUD_STAT_FONT,
            "the totals keep their readable size"
        );
    }
    assert_eq!(
        world
            .get::<Transform>(panel.hud_root)
            .expect("the merged panel root")
            .scale,
        Vec3::ONE,
        "the root carrying the text never scales"
    );
    let grown = panel_size(&world);
    let growth = grown - CONTAINER_HUD_CANVAS;
    assert_eq!(
        growth,
        Vec2::splat(CONTAINER_HUD_PULSE_MARGIN * 2.0),
        "the panel grows by the same fixed margin on every side"
    );
    assert_eq!(
        world
            .get::<Transform>(panel.prompt_root)
            .expect("the operation panel")
            .scale,
        Vec3::ONE,
        "the operation panel stays still"
    );

    super::super::container_score::update(&mut world, CONTAINER_STAT_PULSE_SECS);
    for gain in [panel.score_gain_text, panel.smashed_gain_text] {
        assert_eq!(
            font_size(&world, gain),
            CONTAINER_HUD_STAT_FONT,
            "and both gain labels settle back to their normal size"
        );
    }
    assert_eq!(
        panel_size(&world),
        CONTAINER_HUD_CANVAS,
        "and the panel background settles back to its normal size"
    );
}

#[test]
fn a_destroying_hit_pulses_both_gain_labels() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.score = 11;
    world.resource_mut::<Game>().0.blocks_smashed = 1;
    world.resource_mut::<Game>().0.state = State::Resolving;
    spawn_for_block_hit(&mut world, (4, 4, 4), block_color(4), true);
    update(&mut world, CONTAINER_SCORE_POPUP_SECS);
    let panel = *world.resource::<super::super::container_score::ContainerScore>();

    super::super::container_score::update(&mut world, CONTAINER_STAT_PULSE_SECS * 0.3);

    for gain in [panel.score_gain_text, panel.smashed_gain_text] {
        let size = world
            .get::<UiText>(gain)
            .and_then(|text| text.font_size)
            .expect("the gain font size");
        assert!(
            (size - CONTAINER_HUD_STAT_FONT * CONTAINER_STAT_PULSE_PEAK).abs() < 1e-4,
            "a destroying hit enlarges both gains"
        );
    }
}

#[test]
fn rapid_gains_wait_for_the_pulse_rate_cap_before_restarting() {
    let mut world = popup_world();
    let panel = *world.resource::<super::super::container_score::ContainerScore>();
    let font_size = |world: &World| {
        world
            .get::<UiText>(panel.score_gain_text)
            .and_then(|text| text.font_size)
            .expect("the score gain font size")
    };
    super::super::container_score::update(&mut world, 0.0);

    super::super::container_score::credit_score(&mut world, false);
    super::super::container_score::update(&mut world, CONTAINER_STAT_PULSE_MIN_GAP_SECS * 0.5);
    let before = font_size(&world);

    super::super::container_score::credit_score(&mut world, false);
    super::super::container_score::update(&mut world, 0.01);
    let after = font_size(&world);
    assert!(
        after > CONTAINER_HUD_STAT_FONT * 1.1,
        "an arrival inside the cooldown must not restart the pulse: {before} then {after}"
    );

    super::super::container_score::update(&mut world, CONTAINER_STAT_PULSE_MIN_GAP_SECS);
    super::super::container_score::credit_score(&mut world, false);
    super::super::container_score::update(&mut world, 0.0);
    assert_eq!(
        font_size(&world),
        CONTAINER_HUD_STAT_FONT,
        "once the rate cap has passed, the next arrival starts a fresh pulse"
    );
}

#[test]
fn a_hit_popup_is_a_small_cube_in_the_struck_blocks_colour() {
    let mut world = popup_world();
    let color = block_color(13);

    spawn_for_block_hit(&mut world, (4, 4, 4), color, false);
    update(&mut world, 0.0);

    let batch = world
        .resource::<ScorePopups>()
        .batch()
        .expect("the popup batch");
    let mesh = world.get::<Mesh3D>(batch).expect("the popup mesh");
    assert!(
        mesh.texture.is_none(),
        "the popup is geometry, not a +1 bitmap"
    );
    assert_eq!(
        (
            mesh.vertices[0].color[0],
            mesh.vertices[0].color[1],
            mesh.vertices[0].color[2]
        ),
        (color.r, color.g, color.b),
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

#[test]
fn many_hit_popups_stay_in_one_batched_mesh() {
    let mut world = popup_world();
    world.resource_mut::<Game>().0.state = State::Resolving;
    for x in 0..32 {
        spawn_for_block_hit(&mut world, (x, 4, 4), block_color(x), false);
    }
    update(&mut world, 0.0);

    let popups = world.resource::<ScorePopups>();
    assert_eq!(popups.active_len(), 32, "every hit still has its own shard");
    let batch = popups.batch().expect("one shared batch");
    let mesh = world.get::<Mesh3D>(batch).expect("the batched mesh");
    assert_eq!(
        mesh.vertices.len(),
        24 * 32,
        "all shards are merged into one draw-sized mesh"
    );
}
