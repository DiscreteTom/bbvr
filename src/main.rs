#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

//! Desktop entry point.

/// The desktop build runs the engine's loop and hands its exit status back to
/// the shell. `AppExit` is a process exit code: a run that panicked leaves `101`
/// (see the engine's `crash` guide page), so a script or a CI smoke test reads a
/// crashed run as a failed one instead of a green one.
#[cfg(not(target_os = "android"))]
fn main() -> draclyn::AppExit {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    // PC XR presents through OpenXR. The desktop window mirrors the left XR
    // eye; the OpenXR runtime still supplies the head and hands.
    let mut app = draclyn::AppBuilder::new()
        .game_config(bbvr::game_config())
        .build_xr_with(|app| {
            #[cfg(feature = "steam-runtime")]
            bbvr::install_steam(app);
            bbvr::build_game(app);
        });
    app.run()
}

#[cfg(target_os = "android")]
fn main() {}
