//! What carries the two views in and out without ever drawing them together,
//! and when a panel standing down leaves the world.

use super::*;

/// One frame at 90 Hz, the rate a headset runs at.
const FRAME: f32 = 1.0 / 90.0;

/// A world with the fade in it, opening on `phase`.
fn world_on(phase: flow::Run) -> World {
    let mut world = World::new();
    world.insert_resource(phase);
    world.insert_resource(Fade::settled(&world));
    world
}

/// The modulate `entity` is wearing, which is how both views are drawn.
fn worn(world: &World, entity: Entity) -> Option<Modulate> {
    world.get::<Modulate>(entity).copied()
}

/// What a view drawn at `share` of the frame is wearing. Full opacity is what
/// the game itself authored, so it carries no modulate at all.
fn drawn_at(share: f32) -> Option<Modulate> {
    (share < 1.0).then(|| Modulate::alpha(share))
}

/// A switch is two legs, one after the other: the view going out fades all the
/// way to nothing over the first, and only then does the one coming in start to
/// come up. **The two are never drawn in the same frame** — crossed at once
/// they put a half-transparent panel over a half-transparent room, and the
/// middle of the switch reads as one washed-together double rather than as one
/// thing leaving and another arriving.
#[test]
fn the_run_goes_out_and_the_panel_comes_in_but_never_together() {
    let mut world = world_on(flow::Run::Playing);
    assert_eq!(play_alpha(&world), 1.0, "the run has the whole frame");
    assert_eq!(panel_alpha(&world), 0.0, "and the panel has none of it");

    // The player pauses: the run stops being what is played, and the menu is
    // put up over it.
    world.insert_resource(flow::Run::Paused);
    let panel = world.spawn(PanelRoot).id();
    let run = world.spawn(()).id();
    // A frame in which no time passes: the views are driven to where the fade
    // already is, without moving it.
    update(&mut world, 0.0);

    let (mut was_run, mut was_panel) = (1.0_f32, 0.0_f32);
    let mut frames = 0;
    while panel_alpha(&world) < 1.0 {
        let run_share = play_alpha(&world);
        let panel_share = panel_alpha(&world);
        assert!(
            run_share == 0.0 || panel_share == 0.0,
            "the two are never drawn together: {run_share} of the run and \
             {panel_share} of the panel"
        );
        assert!(
            run_share <= was_run && panel_share >= was_panel,
            "the run only goes out and the panel only comes in: \
             {run_share} of the run, {panel_share} of the panel"
        );
        (was_run, was_panel) = (run_share, panel_share);

        apply(&mut world, run, run_share);
        assert_eq!(
            (worn(&world, panel), worn(&world, run)),
            (drawn_at(panel_share), drawn_at(run_share)),
            "and each is drawn at its own share of the frame"
        );
        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the fade finishes");
    }
    assert!(
        was_run == 0.0,
        "the run went all the way out before the panel was drawn at all"
    );
    assert!(
        (frames as f32 * FRAME - FADE_SECS).abs() <= FRAME,
        "in the time the design gives it: {frames} frames"
    );
    assert_eq!(play_alpha(&world), 0.0, "the panel has the whole frame");
    assert_eq!(panel_alpha(&world), 1.0);
}

/// The panel standing down into a run is kept until it has faded, then taken
/// out of the world: fading it out *is* the transition, so there is nothing to
/// fade if it goes the moment it is dismissed.
#[test]
fn a_panel_standing_down_leaves_once_it_has_faded() {
    let mut world = world_on(flow::Run::Playing);
    let menu = world.spawn(PanelRoot).id();
    // The menu is fully up, as it is when *start new game* is pressed.
    world.resource_mut::<Fade>().weight = 1.0;

    dismiss(&mut world, menu);
    assert!(
        world.get_entity(menu).is_ok(),
        "the menu stays to be faded out of"
    );

    let mut frames = 0;
    loop {
        if world.get_entity(menu).is_err() {
            assert_eq!(
                panel_alpha(&world),
                0.0,
                "and the menu goes once it has faded all the way out, not before"
            );
            break;
        }
        let share = panel_alpha(&world);
        assert_eq!(
            worn(&world, menu),
            drawn_at(share),
            "the menu is drawn at the panel's share while it goes"
        );
        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the fade carries it out");
    }
    assert!(
        play_alpha(&world) > 0.0,
        "and it is out of the way before the run has finished coming in"
    );
}

/// A panel replaced by another is taken down at once: the two do not cross,
/// because the interface never has two panels standing at the same time.
#[test]
fn a_panel_replaced_by_another_does_not_wait_for_a_fade() {
    let mut world = world_on(flow::Run::Paused);
    let menu = world.spawn(PanelRoot).id();

    // The leaderboard opens where the menu stood.
    dismiss(&mut world, menu);

    assert!(
        world.get_entity(menu).is_err(),
        "the menu is gone before the leaderboard is drawn"
    );
    assert_eq!(weight(&world), 1.0, "and the panel never leaves the frame");
}

/// A fade turned back round puts the panel up again rather than leaving the one
/// on its way out standing there beside it.
#[test]
fn a_fade_turned_back_round_does_not_leave_two_panels_standing() {
    let mut world = world_on(flow::Run::Playing);
    let menu = world.spawn(PanelRoot).id();
    world.resource_mut::<Fade>().weight = 1.0;
    dismiss(&mut world, menu);

    for _ in 0..5 {
        update(&mut world, FRAME);
    }
    assert!(
        world.get_entity(menu).is_ok(),
        "the menu is still on its way out"
    );

    // The player pauses again, and the menu is put back up.
    world.insert_resource(flow::Run::Paused);
    let again = world.spawn(PanelRoot).id();
    update(&mut world, 0.0);

    assert!(
        world.get_entity(menu).is_err(),
        "the one on its way out goes rather than fading back up"
    );
    assert!(
        world.get_entity(again).is_ok() && weight(&world) < 1.0,
        "and the one taking its place fades in from where the fade had got to"
    );
}

/// The fade is the game's own state: with none in the world, the two views read
/// as the cut it replaced, which is what keeps a hand-driven test honest.
#[test]
fn a_world_with_no_fade_cuts_instead() {
    let mut world = World::new();
    world.insert_resource(flow::Run::Playing);
    assert_eq!(play_alpha(&world), 1.0);

    world.insert_resource(flow::Run::Paused);
    assert_eq!(play_alpha(&world), 0.0, "the panel takes the frame at once");
    assert_eq!(weight(&world), 1.0);

    let menu = world.spawn(PanelRoot).id();
    dismiss(&mut world, menu);
    assert!(
        world.get_entity(menu).is_err(),
        "and a panel dismissed there goes at once"
    );
}

/// A faded subtree is drawn from the game's own colours again once the fade is
/// over: the multiply is on the frame's copy, and dropping the mode restores
/// what the game authored.
#[test]
fn the_game_s_own_colours_come_back_when_the_fade_is_over() {
    let mut world = World::new();
    let room = world.spawn(()).id();

    apply(&mut world, room, 0.4);
    assert_eq!(worn(&world, room), Some(Modulate::alpha(0.4)));

    apply(&mut world, room, 1.0);
    assert_eq!(
        worn(&world, room),
        None,
        "a subtree at full opacity carries no modulate at all"
    );
}

/// The game opens on the title screen with its menu already up, so the fade
/// starts settled there: opening the app does not fade its own front end in
/// from the room behind it.
#[test]
fn the_app_opens_on_a_settled_interface_rather_than_fading_in() {
    let mut app = draclyn::App::new_frame_loop();
    crate::game::build_game(&mut app);

    assert_eq!(
        weight(&app.world),
        1.0,
        "the title's menu is the whole frame from the first one"
    );
    assert_eq!(play_alpha(&app.world), 0.0);
    assert_eq!(panel_alpha(&app.world), 1.0);
}
