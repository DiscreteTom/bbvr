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

// The device entry point (Pico / Quest). The engine declares the `android_main`
// the NativeActivity host looks up and owns everything behind it — the
// `ndk_context` re-point, the native-window hand-off, the looper pump and the
// `android_logger` install. On other targets this line only type-checks
// `build_game`, so it needs no `cfg`.
draclyn::xr_android_main!(build_game);
