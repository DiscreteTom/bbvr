//! The view layer: everything that turns the simulation into something the
//! player can stand in.

pub mod aim;
pub mod audio;
pub mod components;
pub mod clips;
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
pub mod shop;
pub mod shape;
pub mod spawn;
pub mod sync;
pub mod trail;
pub mod tuning;

use draclyn::App;

use crate::sim::Sim;
use audio::Sfx;
use components::{Aim, DesktopRig, Game, Recoil, RigRefs, Views};
use effects::Effects;
use meta::Meta;
use shop::Shop;

/// Build the whole game into an app.
///
/// Called by `AppBuilder::run_xr` on the desktop and by `xr_android_main!` on
/// the device, so both platforms run exactly this.
pub fn build_game(app: &mut App) {
    let (origin, camera) = spawn::spawn_xr_rig(app);
    let light = spawn::spawn_lighting(app);
    let impact_lights = spawn::spawn_impact_lights(app);
    let laser_beams = spawn::spawn_laser_beams(app);
    let flight_marks = spawn::spawn_flight_marks(app);
    spawn::spawn_room(app);
    let gun = spawn::spawn_gun(app);
    let hud = spawn::spawn_hud(app);

    app.world.insert_resource(RigRefs {
        origin,
        camera,
        gun: gun.root,
        hud,
        aim_line: gun.aim_line,
        barrel: gun.barrel,
        magazine: gun.magazine,
        flight_marks,
        light,
        impact_lights,
        laser_beams,
    });
    let profile = meta::load(&app.world);
    log::info!(
        "profile: {} coins, {} ball(s) owned, {:?} equipped",
        profile.coins,
        profile.owned.len(),
        profile.equipped
    );
    app.world.insert_resource(Game(Sim::with_ball(
        input::fresh_seed(),
        profile.equipped,
    )));
    app.world.insert_resource(settings::Settings(profile.options));
    app.world.insert_resource(settings::SettingsPanel::default());
    app.world.insert_resource(Meta {
        profile,
        dirty: false,
    });
    app.world.insert_resource(Shop::default());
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

    // `BBVR_OPEN_SHOP=1` starts with the shop up. Reaching it honestly takes a
    // whole run, which is far too slow to iterate on a panel layout.
    if std::env::var_os("BBVR_OPEN_SHOP").is_some() {
        shop::debug_open(app);
    } else if std::env::var_os("BBVR_OPEN_SETTINGS").is_some() {
        settings::debug_open(app);
    } else if std::env::var_os("BBVR_NO_WELCOME").is_none() {
        // The space check comes before the first round of a sitting.
        session::open_welcome(&mut app.world);
    }
}
