//! BBVR — a VR brick game for Pico / Quest, built on the Draclyn engine.
//!
//! The crate is split in two:
//!
//! - [`sim`] — the whole rule set as plain Rust: the grid, field generation,
//!   ball flight, lasers and the round flow. It has no engine dependency, so it
//!   is tested headlessly and the design rules live in exactly one place.
//! - [`game`] — the view: the cube, its run panel, the blocks and the gun, all
//!   of which read from [`sim`] and write nothing back into it.

// The build-time art: `draclyn assets` turns the source `assets/` tree into
// this module (the clips the music plays live here). It is generated, not
// committed — run `draclyn assets` before a build from a fresh checkout.
mod assets;
pub mod game;
pub mod sim;

pub use game::build_game;
pub use sim::Sim;

/// Browser entry point used by `wasm-pack`/`wasm-bindgen`.
///
/// The desktop binary keeps its normal `main`; a wasm library has no process
/// entry, so this starts the same XR app after the module has loaded.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start_web() {
    console_error_panic_hook::set_once();
    let builder = draclyn::AppBuilder::new().game_config(game_config());
    let mut app = builder.build_xr_with(build_game);
    let _ = app.run();
}

/// The App ID the Steam PC VR and Steam Frame builds pass to Steamworks.
#[cfg(feature = "steam-runtime")]
pub const STEAM_APP_ID: u32 = 4_280_590;

/// Install the Steamworks lifecycle into a Steam PC VR or Steam Frame app.
///
/// The module initializes Steam before the game builds, pumps callbacks once
/// per frame and shuts Steam down with the app. A run without Steam remains
/// playable and publishes `SteamState::Unavailable`.
#[cfg(feature = "steam-runtime")]
pub fn install_steam(app: &mut draclyn::App) {
    app.insert_resource(draclyn::SteamConfig::new(STEAM_APP_ID));
    app.add_module(draclyn::SteamModule);
}

/// Extend BBVR's project-local editor.
///
/// The game's runtime entities are built procedurally from simulation state, so
/// there are no gameplay components to serialize into authored scenes yet. The
/// hook keeps the editor target tied to the game's shared library and gives
/// future editor-only adapters one stable place to register.
#[cfg(feature = "draclyn-editor")]
pub fn register_editor_components(
    editor: draclyn::editor::EditorApp,
) -> draclyn::editor::EditorApp {
    editor
}

/// The game's engine configuration, shared by the PC and device entries so
/// presentation settings cannot drift between them. Name, title and version
/// come from the Draclyn project build; only XR policy belongs to this game.
pub fn game_config() -> draclyn::GameConfig {
    draclyn::GameConfig::default().with_xr(draclyn::XrConfig {
        // The gun's laser is the entire aiming read. Drawing a second dot
        // on the surface it reaches only obscures the selected target.
        pointer_cursor: false,
        // Device presets choose their own supersampling default. The saved
        // player setting overrides it before the first XR session is created.
        render_scale_percent: crate::sim::options::RenderScale::default().percent(),
        // Foveation starts off everywhere. Steam Frame exposes it as a saved
        // Low/Medium/High setting and applies the player's choice after the
        // profile loads, before the XR session is created.
        foveation: None,
        // Eye gaze is a separate OpenXR capability. Steam Frame's saved
        // foveation choice can enable it after startup, so the extension must
        // be requested when the session is created.
        eye_tracking: cfg!(feature = "steam-frame"),
        ..Default::default()
    })
}

// The device entry point (Pico / Quest). The engine declares the `android_main`
// the NativeActivity host looks up and owns everything behind it — the
// `ndk_context` re-point, the native-window hand-off, the looper pump and the
// `android_logger` install. On other targets this line only type-checks
// `build_game`, so it needs no `cfg`.
draclyn::xr_android_main!(
    builder = draclyn::AppBuilder::new().game_config(game_config()),
    build = build_game
);

#[cfg(test)]
mod tests {
    #[cfg(feature = "steam-runtime")]
    #[test]
    fn steam_builds_install_the_steamworks_lifecycle() {
        let mut app = draclyn::App::new_frame_loop();
        super::install_steam(&mut app);

        let config = app
            .world
            .get_resource::<draclyn::SteamConfig>()
            .expect("the Steam build inserts its App ID config");
        assert_eq!(config.app_id, Some(super::STEAM_APP_ID));
        assert!(
            app.world.get_resource::<draclyn::SteamState>().is_some(),
            "SteamModule publishes whether Steam initialized"
        );
    }

    #[test]
    fn every_platform_is_headset_only() {
        let config = super::game_config();
        let xr = config.xr.expect("BBVR is an XR game");
        assert!(!xr.pointer_cursor, "the game's laser replaces the hit dot");
        assert_eq!(
            xr.render_scale_percent,
            crate::sim::options::RenderScale::default().percent(),
            "the build target chooses its default eye-buffer scale"
        );
        assert_eq!(
            xr.foveation, None,
            "players enable foveation from the Steam Frame settings"
        );
        assert_eq!(
            xr.eye_tracking,
            cfg!(feature = "steam-frame"),
            "Steam Frame requests gaze for its runtime-selected foveation profile"
        );
    }

    #[test]
    fn project_metadata_is_not_duplicated() {
        let project = include_str!("../project.draclyn.toml");
        assert!(project.contains("title = \"BBVR\""));
        assert!(!project.contains("name ="));
        assert!(!project.contains("version ="));
    }
}
