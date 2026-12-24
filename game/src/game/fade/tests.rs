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

/// A pause replaces the run with the pause menu. The run first clears from the
/// frame, then the menu fades in; the paused simulation stays exactly as it was.
#[test]
fn the_pause_menu_replaces_the_run() {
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
        assert!(
            run_alpha(&world) == 0.0 || panel_alpha(&world) == 0.0,
            "the run clears before the pause menu arrives"
        );
        assert_eq!(
            worn(&world, pause),
            drawn_at(panel_alpha(&world)),
            "the pause menu is drawn at its own share"
        );
        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the pause menu arrives");
    }
    assert_eq!(run_alpha(&world), 0.0, "the run has stepped aside");
    assert!(
        (frames as f32 * FRAME - 2.0 * FADE_SECS).abs() <= 2.0 * FRAME,
        "one fade clears the run and one brings the menu in: {frames} frames"
    );
}

/// A failed run stays on screen through its hold, then clears before the
/// summary fades in.
#[test]
fn the_failed_board_clears_before_the_summary_arrives() {
    let mut world = world_on(flow::Run::Failing);
    assert_eq!(
        (run_alpha(&world), panel_alpha(&world)),
        (1.0, 0.0),
        "the final board is still visible while its loss sound plays"
    );
    let summary = world.spawn(PanelRoot).id();
    world.insert_resource(flow::Run::Over);
    update(&mut world, 0.0);

    let mut frames = 0;
    while panel_alpha(&world) < 1.0 {
        assert!(
            run_alpha(&world) == 0.0 || panel_alpha(&world) == 0.0,
            "the container clears before the summary arrives"
        );
        assert_eq!(
            worn(&world, summary),
            drawn_at(panel_alpha(&world)),
            "the summary is drawn at its own share"
        );
        update(&mut world, FRAME);
        frames += 1;
        assert!(frames < 1000, "the summary arrives");
    }
    assert_eq!(run_alpha(&world), 0.0, "the failed container is gone");
    assert!(
        (frames as f32 * FRAME - 2.0 * FADE_SECS).abs() <= 2.0 * FRAME,
        "the container clears and then the summary fades in: {frames} frames"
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

/// A paused run is already out of the frame, so the title menu takes over
/// without bringing the container back first.
#[test]
fn a_paused_run_stays_hidden_when_the_title_takes_over() {
    let mut world = world_on(flow::Run::Paused);
    assert_eq!(
        (run_alpha(&world), panel_alpha(&world)),
        (0.0, 1.0),
        "the pause menu has the frame to itself"
    );

    world.insert_resource(flow::Run::Title);
    let menu = world.spawn(PanelRoot).id();
    update(&mut world, 0.0);

    assert_eq!(run_alpha(&world), 0.0, "the run stays out of the frame");
    assert_eq!(
        panel_alpha(&world),
        1.0,
        "and the title menu is the interface"
    );
    assert_eq!(worn(&world, menu), None, "drawn at its authored opacity");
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
    assert_eq!(
        run_alpha(&world),
        0.0,
        "at the seam the run is still hidden"
    );
    while run_alpha(&world) < 1.0 {
        update(&mut world, FRAME);
    }
    assert_eq!(panel_alpha(&world), 0.0, "then the run returns alone");
}

/// A screen fades once at its root. Its controls already sit below that root,
/// so a second modulate on a button label or number would multiply the fade and
/// make them jump bright on the last frame.
#[test]
fn a_panel_fades_as_one_subtree_without_compounding_child_opacity() {
    let mut world = world_on(flow::Run::ReturningToTitle);
    let root = world.spawn(PanelRoot).id();
    let button = crate::game::block_ui::button(
        &mut world,
        root,
        draclyn::Vec3::ZERO,
        &crate::game::block_ui::number_tile(),
        crate::game::i18n::Key::Back,
    );
    world.insert_resource(flow::Run::Title);

    update(&mut world, FRAME);

    let share = panel_alpha(&world);
    assert!(
        share > 0.0 && share < 1.0,
        "the panel is partway through its fade"
    );
    assert_eq!(worn(&world, root), drawn_at(share));
    for child in [
        button.cube,
        button.presenter,
        button.label,
        button.hp[0],
        button.hp[1],
        button.hp[2],
    ] {
        assert_eq!(
            worn(&world, child),
            None,
            "a child inherits the panel root's fade instead of multiplying it"
        );
    }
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
    // The player resumes, and the pause menu is on its way out to reveal the run.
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
    assert_eq!(
        run_alpha(&world),
        0.0,
        "with the paused run still out of frame"
    );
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
        (0.0, 1.0),
        "the pause menu takes the run's place at once"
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
