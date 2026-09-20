//! The view layer: everything that turns the simulation into something the
//! player can hold.

pub mod aim;
pub mod audio;
pub mod clips;
pub mod components;
pub mod cube;
pub mod effects;
pub mod field;
pub mod flight;
pub mod hud;
pub mod input;
pub mod laser_fx;
pub mod meta;
pub mod panel;
pub mod session;
pub mod settings;
pub mod shape;
pub mod spawn;
pub mod summary;
pub mod sync;
pub mod trail;
pub mod tuning;

use draclyn::App;

use crate::sim::Sim;
use audio::Sfx;
use components::{Aim, CubePose, DesktopRig, Game, Recoil, RigRefs, Views};
use effects::Effects;
use meta::Meta;

/// Build the whole game into an app.
///
/// Called by `AppBuilder::run_xr` on the desktop and by `xr_android_main!` on
/// the device, so both platforms run exactly this.
pub fn build_game(app: &mut App) {
    let (origin, camera) = spawn::spawn_xr_rig(app);
    let light = spawn::spawn_lighting(app);
    let impact_lights = spawn::spawn_impact_lights(app);
    let pose = CubePose::default();
    let cube = spawn::spawn_cube(app, origin, &pose);
    let laser_beams = spawn::spawn_laser_beams(app, cube.root);
    let gun = spawn::spawn_gun(app);
    let hud = spawn::spawn_hud(app);

    app.world.insert_resource(RigRefs {
        origin,
        camera,
        gun: gun.root,
        hud,
        aim_line: gun.aim_line,
        barrel: gun.barrel,
        cube,
        light,
        impact_lights,
        laser_beams,
    });
    app.world.insert_resource(pose);
    let profile = meta::load(&app.world);
    log::info!(
        "profile: best score {}, best round {} damage",
        profile.best_score,
        profile.best_round_damage
    );
    app.world
        .insert_resource(Game(Sim::new(input::fresh_seed())));
    app.world.insert_resource(settings::Settings(profile.options));
    app.world.insert_resource(settings::SettingsPanel::default());
    app.world.insert_resource(Meta {
        profile,
        dirty: false,
    });
    app.world.insert_resource(summary::Summary::default());
    app.world.insert_resource(Views::default());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(DesktopRig::default());
    app.world.insert_resource(Recoil::default());
    app.world.insert_resource(session::Session::default());
    app.world.insert_resource(Effects::default());
    app.world.insert_resource(laser_fx::Lasers::default());
    app.world.insert_resource(flight::Flights::default());
    app.world.insert_resource(trail::Trails::default());
    app.world.insert_resource(Sfx::new());

    // One ordered system drives everything, so the aim, the shot and the
    // meshes can never see each other out of order within a frame.
    app.add_systems(sync::drive_world);

    // `BBVR_OPEN_SUMMARY=1` starts with the end-of-run panel up. Reaching it
    // honestly takes a whole run, which is far too slow to iterate on a layout.
    if std::env::var_os("BBVR_OPEN_SUMMARY").is_some() {
        summary::debug_open(app);
    } else if std::env::var_os("BBVR_OPEN_SETTINGS").is_some() {
        settings::debug_open(app);
    } else if std::env::var_os("BBVR_NO_WELCOME").is_none() {
        // The space check comes before the first round of a sitting.
        session::open_welcome(&mut app.world);
    }
}
