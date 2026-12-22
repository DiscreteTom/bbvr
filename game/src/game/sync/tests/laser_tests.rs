//! The muzzle laser's ownership of the run and interface fade layers.

use super::*;
use draclyn::Modulate;

/// The muzzle laser is not part of the gun model's permanent interface. It
/// waits out the arcade briefing, then fades with the room. On the way back to
/// the title it fades with the outgoing interface and returns with the new menu.
#[test]
fn the_muzzle_laser_follows_the_room_and_the_menu_layer() {
    let mut app = App::new_frame_loop();
    crate::game::build_game(&mut app);
    flow::start_run_in(&mut app.world, crate::sim::GameMode::Arcade);
    let refs = app.world.resource::<RigRefs>().clone();
    app.world
        .insert_resource(crate::game::fade::Fade::settled(&app.world));

    step_aside(&mut app.world);
    assert!(
        refs.aim_line
            .iter()
            .all(|line| app.world.get::<Modulate>(*line) == Some(&Modulate::alpha(0.0))),
        "the laser waits while the arcade objective is the interface"
    );

    flow::set(&mut app.world, flow::Run::Playing);
    crate::game::fade::update(&mut app.world, crate::game::tuning::FADE_SECS);
    crate::game::fade::update(&mut app.world, 0.04);
    step_aside(&mut app.world);
    let room = crate::game::fade::run_alpha(&app.world);
    assert!(room > 0.0 && room < 1.0, "the room is fading in");
    assert!(
        refs.aim_line
            .iter()
            .all(|line| app.world.get::<Modulate>(*line) == Some(&Modulate::alpha(room))),
        "the laser fades in at the room's own opacity"
    );

    flow::set(&mut app.world, flow::Run::Failing);
    app.world
        .insert_resource(crate::game::fade::Fade::settled(&app.world));
    flow::set(&mut app.world, flow::Run::AwaitingSummary);
    crate::game::fade::update(&mut app.world, 0.04);
    step_aside(&mut app.world);
    let failing = crate::game::fade::run_alpha(&app.world);
    assert!(
        failing > 0.0 && failing < 1.0,
        "the failed room is fading out"
    );
    assert!(
        refs.aim_line
            .iter()
            .all(|line| app.world.get::<Modulate>(*line) == Some(&Modulate::alpha(failing))),
        "the failure laser clears with the failed board"
    );

    flow::set(&mut app.world, flow::Run::Paused);
    app.world
        .insert_resource(crate::game::fade::Fade::settled(&app.world));
    flow::set(&mut app.world, flow::Run::ReturningToTitle);
    crate::game::fade::update(&mut app.world, 0.04);
    step_aside(&mut app.world);
    let leaving = crate::game::fade::panel_alpha(&app.world);
    assert!(
        leaving > 0.0 && leaving < 1.0,
        "the pause interface is fading out"
    );
    assert!(
        refs.aim_line
            .iter()
            .all(|line| app.world.get::<Modulate>(*line) == Some(&Modulate::alpha(leaving))),
        "the laser fades out instead of switching abruptly"
    );

    while flow::get(&app.world) == flow::Run::ReturningToTitle {
        crate::game::fade::update(&mut app.world, 0.04);
    }
    crate::game::menu::update(&mut app.world);
    crate::game::fade::update(&mut app.world, 0.04);
    step_aside(&mut app.world);
    let arriving = crate::game::fade::panel_alpha(&app.world);
    assert!(arriving > 0.0 && arriving < 1.0, "the title is fading in");
    assert!(
        refs.aim_line
            .iter()
            .all(|line| app.world.get::<Modulate>(*line) == Some(&Modulate::alpha(arriving))),
        "the title's own laser arrives with its menu"
    );
}
