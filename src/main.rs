//! Desktop entry point.

#[cfg(not(target_os = "android"))]
fn main() {
    let _ = env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    )
    .try_init();

    // The preview window mirrors the headset, but it also draws the whole scene
    // a third time (window plus one pass per eye). Set `BBVR_NO_PREVIEW=1` to
    // stop drawing the window while a session is running.
    let config = draclyn::game_config!()
        .with_title("BBVR")
        .with_xr(draclyn::XrConfig {
            desktop_preview: std::env::var_os("BBVR_NO_PREVIEW").is_none(),
            ..Default::default()
        });
    draclyn::AppBuilder::new()
        .game_config(config)
        .run_xr(bbvr::build_game);
}

#[cfg(target_os = "android")]
fn main() {}
