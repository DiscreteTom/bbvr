//! BBVR — a VR brick game for Pico / Quest, built on the Draclyn engine.
//!
//! The crate is split in two:
//!
//! - [`sim`] — the whole rule set as plain Rust: the grid, field generation,
//!   ball flight, lasers and the round flow. It has no engine dependency, so it
//!   is tested headlessly and the design rules live in exactly one place.
//! - [`game`] — the view: the cube, the blocks, the gun and the readouts on the
//!   player's hands, all of which read from [`sim`] and write nothing back into
//!   it.

// The build-time art: `draclyn assets` turns the source `assets/` tree into
// this module (the clips the music plays live here). It is generated, not
// committed — run `draclyn assets` before a build from a fresh checkout.
mod assets;
pub mod game;
pub mod sim;

pub use game::build_game;
pub use sim::Sim;

/// The game's engine configuration, shared by the desktop preview and the
/// device entry so presentation settings cannot drift between them.
pub fn game_config(desktop_preview: bool) -> draclyn::GameConfig {
    draclyn::game_config!()
        .with_title("BBVR")
        .with_xr(draclyn::XrConfig {
            desktop_preview,
            // The gun's laser is the entire aiming read. Drawing a second dot
            // on the surface it reaches only obscures the selected target.
            pointer_cursor: false,
            ..Default::default()
        })
}

// The device entry point (Pico / Quest). The engine declares the `android_main`
// the NativeActivity host looks up and owns everything behind it — the
// `ndk_context` re-point, the native-window hand-off, the looper pump and the
// `android_logger` install. On other targets this line only type-checks
// `build_game`, so it needs no `cfg`.
draclyn::xr_android_main!(
    builder = draclyn::AppBuilder::new().game_config(game_config(false)),
    build = build_game
);

#[cfg(test)]
mod tests {
    #[test]
    fn the_pointer_cursor_is_off_on_every_platform() {
        for preview in [true, false] {
            let config = super::game_config(preview);
            assert!(
                config.xr.as_ref().is_some_and(|xr| !xr.pointer_cursor),
                "the game's laser replaces the engine's hit dot"
            );
        }
    }
}
