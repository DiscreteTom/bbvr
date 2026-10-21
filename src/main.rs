//! Desktop entry point.

/// The desktop build runs the engine's loop and hands its exit status back to
/// the shell. `AppExit` is a process exit code: a run that panicked leaves `101`
/// (see the engine's `crash` guide page), so a script or a CI smoke test reads a
/// crashed run as a failed one instead of a green one.
#[cfg(not(target_os = "android"))]
fn main() -> draclyn::AppExit {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();

    // The preview window mirrors the headset, but it also draws the whole scene
    // a third time (window plus one pass per eye). Set `BBVR_NO_PREVIEW=1` to
    // stop drawing the window while a session is running.
    let config = bbvr::game_config(std::env::var_os("BBVR_NO_PREVIEW").is_none());
    let mut app = draclyn::AppBuilder::new()
        .game_config(config)
        .build_xr_with(bbvr::build_game);
    app.run()
}

#[cfg(target_os = "android")]
fn main() {}
