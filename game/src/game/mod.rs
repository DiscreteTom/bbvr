//! The view layer: everything that turns the simulation into something the
//! player can hold.

pub mod aim;
pub mod ambience;
pub mod ar;
pub mod arcade_intro;
pub mod audio;
pub mod balls;
pub mod block_ui;
pub mod blocks;
pub mod break_fx;
pub mod clips;
mod cloud;
pub mod components;
pub mod container_score;
pub mod controller_map;
pub mod credits;
pub mod cube;
pub mod device_fx;
pub mod digits;
pub mod effects;
pub mod face_buttons;
pub mod fade;
pub mod feedback;
pub mod field;
pub mod flight;
pub mod flow;
pub mod gallery;
pub mod ghost;
pub mod growth;
pub mod haptics;
pub mod help;
pub mod highlight;
pub mod hold;
pub mod hp_text;
mod hud;
pub mod i18n;
pub mod input;
pub mod laser_fx;
pub mod leaderboard;
pub mod locale;
pub mod loss;
pub mod magazine;
pub mod marker;
pub mod menu;
pub mod menu_cube;
pub mod meta;
pub mod music;
pub mod muzzle_fx;
pub mod notice;
pub mod panel;
pub mod pause;
pub mod perf;
pub mod physics;
pub mod pickup_text;
pub mod preview;
pub mod recall;
pub mod recenter;
pub mod rules;
pub mod score_popup;
pub mod scrambler_text;
pub mod settings;
pub mod spawn;
#[cfg(feature = "steam-runtime")]
pub mod steam_achievements;
#[cfg(feature = "steam-runtime")]
pub mod steam_leaderboard;
pub mod summary;
pub mod sync;
pub mod touches;
pub mod trails;
pub mod tuning;
pub mod tutorial;

#[cfg(test)]
mod tests;

use draclyn::ecs::schedule::IntoScheduleConfigs;
use draclyn::{App, AudioBusLayout, I18n, I18nModule, PhysicsSet3D, UiTheme};

use crate::sim::options::Language;
use crate::sim::Sim;
use audio::Sfx;
use components::{
    Aim, ContainerMotion, CubePose, Game, OffHandMarker, PreferredHand, Recoil, RigRefs, Views,
};
use effects::Effects;
use meta::Meta;

/// Build the whole game into an app.
///
/// Called by `AppBuilder::run_xr` on the desktop and by `xr_android_main!` on
/// the device, so both platforms run exactly this.
pub fn build_game(app: &mut App) {
    app.insert_resource(project_components::prefab_registry());

    // Every word is read over either the dark container or the player's own camera
    // feed. The theme's glyph-shaped outline keeps text crisp in AR without
    // putting a rectangular card behind each label; menu words override it
    // with their slightly heavier stroke.
    if let Some(mut theme) = app.world.get_resource_mut::<UiTheme>() {
        theme.font_outline_size = tuning::TEXT_OUTLINE;
        theme.font_outline_color = tuning::TEXT_OUTLINE_COLOR;
    }
    // The engine's i18n: the locale resource and the system that keeps every
    // `Translated` label on the current language.
    app.add_module(I18nModule::<i18n::Key, Language>::default());
    // Physical XR inputs stay separate in Draclyn; this maps BBVR's trigger
    // aliases (including Steam Frame LB/RB) onto the game's fire action.
    app.world
        .insert_resource(controller_map::XrActions::default());
    // The physical world: the container's collision, its layers, and a gravity-free
    // space that is the cube's own.
    physics::install(app);

    cloud::reconcile(&app.world);
    #[cfg(feature = "steam-runtime")]
    steam_leaderboard::install(&mut app.world);
    let profile = meta::load(&app.world);
    #[cfg(feature = "steam-runtime")]
    steam_achievements::install(&mut app.world);
    if let Some(mut xr) = app.world.get_resource_mut::<draclyn::XrRuntime>() {
        let percent = profile.options.xr_render_scale.percent();
        if let Err(error) = xr.set_render_scale_percent(percent) {
            log::warn!("could not apply saved render scale {percent}%: {error}");
        }
    }
    #[cfg(feature = "steam-frame")]
    settings::apply_live_foveation(&mut app.world, profile.options.foveation);
    let (origin, camera) = spawn::spawn_xr_rig(app);
    let off_hand = spawn::spawn_off_hand(app, origin);
    let ambience = ambience::spawn(app, origin);
    let light = spawn::spawn_lighting(app, origin);
    let pose = CubePose::default();
    let sim = Sim::with_ball(input::fresh_seed(), profile.selected_ball);
    let cage = physics::spawn_container(app, sim.window);
    let cube = spawn::spawn_cube(app);
    trails::install(&mut app.world);
    // The container's own root, kept out of the rig's hands: the field's drawing
    // hangs off it below, after the resources it reads are in the world.
    let container = cube.root;
    let container_score = container_score::spawn(&mut app.world, container);
    let impact_flashes = spawn::spawn_impact_flashes(app, cube.root);
    let laser_beams = spawn::spawn_laser_beams(app, cube.root);
    let gun = spawn::spawn_gun(app, origin);
    let (gun_ghost, ghost_styles) = spawn::spawn_gun_ghost(app, cube.root);
    let aim_highlight = highlight::spawn(&mut app.world);
    let magazine = magazine::spawn(&mut app.world, gun.root);

    app.world.insert_resource(RigRefs {
        origin,
        camera,
        gun: gun.root,
        aim_line: gun.aim_line,
        barrel: gun.barrel,
        cube,
        cage,
        light,
        impact_flashes,
        laser_beams,
    });
    app.world.insert_resource(spawn::GunModels {
        player: gun.styles,
        ghost: ghost_styles,
        active: crate::sim::GunType::Standard,
    });
    app.world.insert_resource(pose);
    app.world.insert_resource(ambience);
    app.world.insert_resource(ContainerMotion::default());
    // Each mode's run is loaded independently, so continuing one never
    // overwrites the other.
    let runs = meta::load_runs(&app.world);
    // The player picked their language once, so the game opens in it.
    app.world
        .resource_mut::<I18n<Language>>()
        .set_locale(profile.options.language);
    log::info!(
        "profile: best score {}, best round {} damage, language {}",
        profile.best_score,
        profile.best_round_damage,
        profile.options.language.name()
    );
    spawn::apply_gun_type(&mut app.world, crate::sim::GunType::Standard);
    app.world.insert_resource(Game(sim));
    app.world
        .insert_resource(settings::Settings(profile.options));
    app.world
        .insert_resource(settings::SettingsPanel::default());
    // Where the game is: the title screen until a run starts, and the pause the
    // menu puts over one. The menu, the settings and the summary all read it.
    app.world.insert_resource(flow::Run::default());
    // Where the interface stands while it is up, so its own screens stand where
    // the one they replace stood (see [`panel::stand`]).
    app.world.insert_resource(panel::Interface::default());
    // Whether the game has already come to the player: the app's own recentre,
    // made once, the first frame the session can see them (see
    // [`recenter::settle_in`]).
    app.world.insert_resource(recenter::Opening::default());
    app.world.insert_resource(menu::MainMenu::default());
    app.world.insert_resource(menu::MenuShot::default());
    app.world
        .insert_resource(arcade_intro::ArcadeIntro::default());
    app.world.insert_resource(tutorial::Tutorial::default());
    app.world
        .insert_resource(notice::NoticeHud::with_profile(&profile));
    app.world.insert_resource(pause::Pause::default());
    app.world.insert_resource(help::Help::default());
    app.world.insert_resource(gallery::Gallery::default());
    app.world.insert_resource(credits::Credits::default());
    app.world
        .insert_resource(leaderboard::Leaderboard::default());
    app.world.insert_resource(Meta {
        profile,
        dirty: false,
        runs,
    });
    app.world.insert_resource(summary::Summary::default());
    if let Some(magazine) = magazine {
        app.world.insert_resource(magazine);
    }
    app.world.insert_resource(ghost::Ghost::new(gun_ghost));
    app.world.insert_resource(growth::Growth::default());
    app.world.insert_resource(aim_highlight);
    if let Some(container_score) = container_score {
        app.world.insert_resource(container_score);
    }
    app.world.insert_resource(Views::default());
    app.world.insert_resource(hp_text::HpText::new());
    // The field's own drawing: every block is one mesh, and every hit-point
    // number another. Both hang off the container, so they turn with it and step
    // aside with it (see [`blocks`] and [`hp_text`]), and both are spawned here
    // because both read what the game has already put in the world: the field
    // they draw, and the page the numbers come from.
    blocks::spawn(&mut app.world, container);
    hp_text::spawn(&mut app.world, container);
    app.world.insert_resource(pickup_text::PickupText::new());
    app.world.insert_resource(score_popup::ScorePopups::new());
    app.world
        .insert_resource(scrambler_text::ScramblerIcon::new());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(PreferredHand::default());
    app.world.insert_resource(OffHandMarker(off_hand));
    app.world
        .insert_resource(face_buttons::FaceButtons::default());
    // The trigger is the interface's only extra click on engine panels. Face
    // buttons have their own shared tap/hold actions and never confirm a menu.
    app.world.insert_resource(Recoil::default());
    app.world.insert_resource(Effects::default());
    app.world.insert_resource(break_fx::BreakBursts::default());
    app.world
        .insert_resource(muzzle_fx::MuzzleBursts::default());
    app.world.insert_resource(laser_fx::Lasers::default());
    app.world.insert_resource(flight::Flights::default());
    app.world.insert_resource(touches::Touches::default());
    app.world.insert_resource(balls::Balls::default());
    app.world.insert_resource(block_ui::BlockUi::default());
    app.world.insert_resource(Sfx::new());
    // The frame meter: one debug line a second when diagnostics are enabled, so
    // a run says where the frame went without adding routine INFO noise.
    app.world.insert_resource(perf::Perf::default());
    // The game's background music: the intro and its loop, played across the
    // session (see [`music`]).
    app.world.insert_resource(music::Music::default());
    // The music and the effects have a mixing bus each, so the panel's two
    // levels move apart without touching a rule. The engine's layout holds only
    // `Master` until a game asks for more, and a headless run has no audio
    // module at all, so the buses are only added when there is a layout to add
    // them to: both still play without one, falling back to `Master`.
    if let Some(mut buses) = app.world.get_resource_mut::<AudioBusLayout>() {
        buses.add_bus(music::MUSIC_BUS);
        buses.add_bus(audio::SFX_BUS);
    }
    // The levels the player picked, onto the mix before the first sound of the
    // session is played.
    audio::apply_levels(&mut app.world);

    // One ordered system drives everything, so the aim, the shot and the
    // meshes can never see each other out of order within a frame. It runs
    // after the physics step's own per-frame work, which is where this frame's
    // collision events are collected.
    app.add_systems(sync::drive_world.after(PhysicsSet3D::Step));
    // The runtime's Home/system menu takes focus instead of always delivering
    // a controller press. Keep this outside the focused-app gate so the loss
    // can still put up the game's pause menu.
    app.add_systems_always(menu::pause_when_focus_lost);
    // The contacts are the one thing read per *step* rather than per frame: the
    // engine announces a contact on the step it begins, and a frame can run
    // several steps, so only a fixed-update system sees every contact however
    // fast the display is running.
    app.add_fixed_update_systems(touches::sample.after(PhysicsSet3D::Step));
    // The frame meter's own half: the physics pipeline is timed from before the
    // character sweep to the end of the step batch, so one frame's numbers say
    // what the solver and its collision collection cost it.
    app.add_fixed_update_systems(perf::physics_begin.before(PhysicsSet3D::MoveCharacters));
    app.add_fixed_update_systems(perf::physics_end.after(PhysicsSet3D::Step));
    // And its other half: the engine's own render pass, marked off as it settles
    // so the line can say what of a full container's frame is the picture.
    app.add_render_systems(perf::render_end);

    // The app opens on the title screen: the run's own state is there, but
    // nothing drives it and the menu is the interface until the player starts.
    // The development switches below skip that; `BBVR_AUTOPLAY` is the one a
    // whole run is watched with, and it has to start the run to have one.
    if std::env::var_os("BBVR_OPEN_SUMMARY").is_some() {
        // `BBVR_OPEN_SUMMARY=1` starts with the end-of-run panel up. Reaching it
        // honestly takes a whole run, which is far too slow to iterate on a
        // layout.
        flow::set(&mut app.world, flow::Run::Over);
        summary::debug_open(app);
    } else if std::env::var_os("BBVR_OPEN_SETTINGS").is_some() {
        settings::debug_open(app);
    } else if std::env::var_os("BBVR_OPEN_LEADERBOARD").is_some() {
        // `BBVR_OPEN_LEADERBOARD=1` starts with the leaderboard up, for
        // iterating on its layout without a finished run to open it from.
        leaderboard::debug_open(app);
    } else if std::env::var_os("BBVR_OPEN_GALLERY").is_some() {
        gallery::debug_open(app);
    } else if input::autoplay() {
        flow::begin(&mut app.world);
    }

    // The fade between a run and the panel standing over it, settled where the
    // interface already is — the title's menu, or whichever screen a development
    // switch above opened — so the app does not fade its own opening in (see
    // [`fade`]).
    let fade = fade::Fade::settled(&app.world);
    app.world.insert_resource(fade);
}
