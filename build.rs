fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Linux does not search the executable's directory for shared libraries.
    // Steam Frame ships `libsteam_api.so` in the depot root beside `bbvr`, so
    // make the loader find it there without requiring a wrapper script or a
    // launcher-owned LD_LIBRARY_PATH.
    let linux = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux");
    let steam = std::env::var_os("CARGO_FEATURE_STEAM_RUNTIME").is_some();
    if linux && steam {
        println!("cargo:rustc-link-arg-bins=-Wl,-rpath,$ORIGIN");
    }
}
