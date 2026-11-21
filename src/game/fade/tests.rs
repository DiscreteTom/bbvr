//! What carries the run and the panel over it in and out, and when a panel
//! standing down leaves the world.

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

/// The modulate `entity` is wearing, which is how both layers are drawn.
fn worn(world: &World, entity: Entity) -> Option<Modulate> {
    world.get::<Modulate>(entity).copied()
}

/// What a view drawn at `share` of the frame is wearing. Full opacity is what
/// the game itself authored, so it carries no modulate at all.
fn drawn_at(share: f32) -> Option<Modulate> {
    (share < 1.0).then(|| Modulate::alpha(share))
}

/// A pause is a panel arriving **over** a run that stays: the container the player
/// stopped is still in front of them while the pause menu comes up, so the run
/// is drawn at full the whole way through and only the panel moves.
#[test]
fn the_pause_menu_arrives_over_a_run_that_never_moves() {
    let mut world = world_on(flow::Run::Playing);
    assert_eq!(
        (run_alpha(&world), panel_alpha(&world)),
        (1.0, 0.0),
        "a run being played is alone in the frame"
    );

    world.insert_resource(flow::Run::Paused);
    let pause = world.spawn(PanelRoot).id();
    update(&mut world, 0.0);

    let mut frames = 0;
    while panel_alpha(&world) < 1.0 {
        assert_eq!(
            run_alpha(&world),
            1.0,
            "the run is drawn, unmoved, the whole way through"
        );
        assert_eq!(
            worn(&world, pause),
            drawn_at(panel_alpha(&world)),
            "and the pause menu comes up over it"
        );
        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the pause menu arrives");
    }
    assert!(
        (frames as f32 * FRAME - FADE_SECS).abs() <= FRAME,
        "in the time the design gives it: {frames} frames"
    );
}

/// The title's menu is the other case: the run is not there at all, so the menu
/// goes out of the frame *before* the run comes in. The two are never drawn
/// together — crossed at once they put a half-transparent panel over a
/// half-transparent container, which reads as one washed-together double rather than
/// as one thing leaving and another arriving.
#[test]
fn the_title_and_its_run_never_share_the_frame() {
    let mut world = world_on(flow::Run::Title);
    assert_eq!(
        (run_alpha(&world), panel_alpha(&world)),
        (0.0, 1.0),
        "the title screen's menu is the whole frame"
    );

    world.insert_resource(flow::Run::Playing);
    let menu = world.spawn(PanelRoot).id();
    update(&mut world, 0.0);

    let mut frames = 0;
    while run_alpha(&world) < 1.0 {
        let (run, panel) = (run_alpha(&world), panel_alpha(&world));
        assert!(
            run == 0.0 || panel == 0.0,
            "the two are never drawn together: {run} of the run and {panel} of the menu"
        );
        assert_eq!(worn(&world, menu), drawn_at(panel));

        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the run arrives");
    }
    assert_eq!(panel_alpha(&world), 0.0, "the menu is gone before it does");
    assert!(
        (frames as f32 * FRAME - 2.0 * FADE_SECS).abs() <= 2.0 * FRAME,
        "one fade to take the menu out and one to bring the run in: {frames} frames"
    );
}

/// Leaving a run for the title is a fade of the run only: the menu takes the
/// pause menu's place standing, and the container the pause menu has been standing
/// over goes out from under it.
#[test]
fn a_run_left_for_the_menu_fades_out_under_the_panel() {
    let mut world = world_on(flow::Run::Paused);
    assert_eq!(
        (run_alpha(&world), panel_alpha(&world)),
        (1.0, 1.0),
        "a paused run has the pause menu standing over it"
    );

    world.insert_resource(flow::Run::Title);
    let menu = world.spawn(PanelRoot).id();
    update(&mut world, 0.0);

    let mut frames = 0;
    while run_alpha(&world) > 0.0 {
        assert_eq!(
            panel_alpha(&world),
            1.0,
            "the menu is the whole interface while the run goes"
        );
        assert_eq!(worn(&world, menu), None);
        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the run goes");
    }
    assert!(
        (frames as f32 * FRAME - FADE_SECS).abs() <= FRAME,
        "in the time the design gives it: {frames} frames"
    );
}

/// A panel standing down into a run is kept until it has faded, then taken out
/// of the world: fading it out *is* the transition, so there is nothing to fade
/// if it goes the moment it is dismissed.
#[test]
fn a_panel_standing_down_leaves_once_it_has_faded() {
    let mut world = world_on(flow::Run::Paused);
    let pause = world.spawn(PanelRoot).id();
    // The pause menu is fully up, as it is when *continue* is pressed.
    world.insert_resource(flow::Run::Playing);
    dismiss(&mut world, pause);

    assert!(
        world.get_entity(pause).is_ok(),
        "the panel stays to be faded out of"
    );
    let mut frames = 0;
    loop {
        if world.get_entity(pause).is_err() {
            assert_eq!(
                panel_alpha(&world),
                0.0,
                "and it goes once it has faded all the way out, not before"
            );
            break;
        }
        let share = panel_alpha(&world);
        assert_eq!(
            worn(&world, pause),
            drawn_at(share),
            "the panel is drawn at its own share while it goes"
        );
        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the fade carries it out");
    }
    assert_eq!(run_alpha(&world), 1.0, "and the run is left standing");
}

/// A direct dismissal with no replacement still takes the panel down at once.
/// Screen-to-screen replacements call [`replace`] instead, which keeps the
/// outgoing screen standing until the shared fade reaches its seam.
#[test]
fn a_direct_dismissal_needs_no_fade_when_no_screen_replaces_it() {
    let mut world = world_on(flow::Run::Title);
    let menu = world.spawn(PanelRoot).id();

    // The leaderboard opens where the menu stood.
    dismiss(&mut world, menu);

    assert!(
        world.get_entity(menu).is_err(),
        "the menu is gone before the leaderboard is drawn"
    );
}

/// A fade turned back round puts the panel up again rather than leaving the one
/// on its way out standing there beside it.
#[test]
fn a_fade_turned_back_round_does_not_leave_two_panels_standing() {
    let mut world = world_on(flow::Run::Paused);
    let pause = world.spawn(PanelRoot).id();
    // The player resumes, and the pause menu is on its way out over the run.
    world.insert_resource(flow::Run::Playing);
    dismiss(&mut world, pause);
    for _ in 0..5 {
        update(&mut world, FRAME);
    }
    assert!(
        world.get_entity(pause).is_ok(),
        "the pause menu is still on its way out"
    );

    // The player pauses again before it has gone.
    world.insert_resource(flow::Run::Paused);
    let again = world.spawn(PanelRoot).id();
    update(&mut world, 0.0);

    assert!(
        world.get_entity(pause).is_err(),
        "the one on its way out goes rather than fading back up"
    );
    assert!(
        world.get_entity(again).is_ok() && panel_alpha(&world) < 1.0,
        "and the one taking its place fades back up from where the fade had got to"
    );
    assert_eq!(run_alpha(&world), 1.0, "over a run that never moved");
}

/// The fade is the game's own state: with none in the world, the two layers read
/// as the cut it replaced, which is what keeps a hand-driven test honest.
#[test]
fn a_world_with_no_fade_cuts_instead() {
    let mut world = World::new();
    world.insert_resource(flow::Run::Playing);
    assert_eq!((run_alpha(&world), panel_alpha(&world)), (1.0, 0.0));

    world.insert_resource(flow::Run::Paused);
    assert_eq!(
        (run_alpha(&world), panel_alpha(&world)),
        (1.0, 1.0),
        "the pause menu takes its place over the run at once"
    );

    world.insert_resource(flow::Run::Title);
    assert_eq!(
        (run_alpha(&world), panel_alpha(&world)),
        (0.0, 1.0),
        "and a run left for the title is gone at once"
    );

    let menu = world.spawn(PanelRoot).id();
    dismiss(&mut world, menu);
    assert!(
        world.get_entity(menu).is_err(),
        "a panel dismissed there goes at once"
    );
}

/// A faded subtree is drawn from the game's own colours again once the fade is
/// over: the multiply is on the frame's copy, and dropping the mode restores
/// what the game authored.
#[test]
fn the_game_s_own_colours_come_back_when_the_fade_is_over() {
    let mut world = World::new();
    let container = world.spawn(()).id();

    apply(&mut world, container, 0.4);
    assert_eq!(worn(&world, container), Some(Modulate::alpha(0.4)));

    apply(&mut world, container, 1.0);
    assert_eq!(
        worn(&world, container),
        None,
        "a subtree at full opacity carries no modulate at all"
    );
}

/// The game opens on the title screen with its menu already up, so the fade
/// starts settled there: opening the app does not fade its own front end in from
/// the container behind it.
#[test]
fn the_app_opens_on_a_settled_interface_rather_than_fading_in() {
    let mut app = draclyn::App::new_frame_loop();
    crate::game::build_game(&mut app);

    assert_eq!(
        (run_alpha(&app.world), panel_alpha(&app.world)),
        (0.0, 1.0),
        "the title's menu is the whole frame from the first one"
    );
}
