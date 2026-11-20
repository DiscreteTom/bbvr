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

/// The game's engine configuration, shared by the PC and device entries so
/// presentation settings cannot drift between them.
pub fn game_config() -> draclyn::GameConfig {
    draclyn::game_config!()
        .with_title("BBVR")
        .with_xr(draclyn::XrConfig {
            // The gun's laser is the entire aiming read. Drawing a second dot
            // on the surface it reaches only obscures the selected target.
            pointer_cursor: false,
            // Pico's standalone runtime recommends a smaller eye buffer than
            // its panels. 1.25x recovers useful sharpness without the fill-rate
            // cost of rendering every eye at the full 2160px panel size.
            render_scale_percent: 125,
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
    #[test]
    fn every_platform_is_headset_only() {
        let config = super::game_config();
        let xr = config.xr.expect("BBVR is an XR game");
        assert!(!xr.pointer_cursor, "the game's laser replaces the hit dot");
        assert_eq!(
            xr.render_scale_percent, 125,
            "Pico renders at 1.25x the runtime's recommended eye size"
        );
    }
}
