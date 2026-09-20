# BBVR

A VR brick game for Pico and Quest, built on the [Draclyn](../draclyn) engine.

You stand in a sealed, gravity-free room. Blocks and devices fill the far end
and march toward you one cell every round. A gun appears in your hand only while
you stand on the launch pad; aim it, pull the trigger, and the whole magazine
streams out along the locked line. The field never retreats and there is no way
to win — only the score you got before the blocks arrived.

The design is in [`docs/gdd/`](./docs/gdd/README.md).

## Layout

| Path | Contents |
| --- | --- |
| `src/sim/` | The whole rule set as plain Rust: the grid, layer generation, ball flight, lasers, the round flow. No engine dependency, tested headlessly |
| `src/game/` | The view: the room, the blocks, the balls, the gun, the HUD and the synthesised sound |
| `docs/gdd/` | The design document |

The split is deliberate. Everything that decides whether the game is any good
lives in `src/sim`, where a test can run it thousands of times a second.
`src/game` only reads it and draws it.

## Desktop

```sh
cargo run
```

With an OpenXR runtime running (SteamVR, Virtual Desktop) the headset is driven
and the window mirrors it; without one, the window is a playable stand-in:

| Input | Action |
| --- | --- |
| Right mouse drag | Look |
| Left click | Fire |
| W A S D | Walk |
| Space | Start a new run after losing |

The first frames are spent starting OpenXR, so the window may sit idle for a few
seconds before anything moves.

`BBVR_NO_PREVIEW=1` stops drawing the window while a session is running, which
removes the third scene draw (the window plus one pass per eye) when measuring.

Headless smoke test:

```sh
cargo run -- --headless --frames 600
```

## Tests

```sh
cargo test
```

The suite drives the simulation directly. Two tests are worth knowing about:

- `a_bot_run_reports_round_lengths` plays a whole run with a bot and asserts
  that no round takes longer than a player would sit through. Set
  `BBVR_BOT_REPORT=1` and add `--nocapture` to print the per-round balance.
- `generated_clips_are_valid_wavs` checks the synthesised sound effects.

## Pico / Quest

One command cross-compiles the `cdylib` and wraps it into a signed APK. It needs
the `aarch64-linux-android` target, `cargo-ndk`, the Android SDK, a JDK 17+ and
`cargo build-xr` (from the engine's `crates/draclyn-build-xr`).

```sh
cargo build-xr --package-name com.discretetom.bbvr --vendor pico --hand-tracking --platform 26 --min-sdk 26
```

The engine's default features stay on — `gamepad`, `cjk-fallback`, `audio`,
`audio-vorbis`, `audio-wav`, `builtin-log` and `runtime-png` — and the game adds
only `xr` on top, so the shipped APK has the same engine as the desktop build.
`--platform 26` is required by the `audio` feature, whose AAudio backend links
`-laaudio`, which only exists from API 26.

The APK lands in `target/xr-apk/com.discretetom.bbvr.apk`. Install it with:

```sh
adb install -r target/xr-apk/com.discretetom.bbvr.apk
```

The desktop preview draws through the host (wgpu) pass, so it cannot tell you
whether the headset's own pass draws: the two share the scene but not a line of
rendering code. Check the world in the headset whenever the engine's XR renderer
changes — a HUD on top of a flat grey world means the world pass submitted its
draws and the driver rejected every one of them. A device run reads back like:

```sh
adb logcat -c && adb shell am start -n com.discretetom.bbvr/android.app.NativeActivity
adb logcat -d -v time | Select-String "bbvr::|draclyn_xr"
```

The headset has to be **worn** for those logs to say anything: with it off, the
runtime reports `should_render=false` and publishes no eye views even when the
app is fine.

`cargo build-xr ... --dry-run` prints every tool invocation without touching the
disk. The Pico runtime needs the vendor manifest (`--vendor pico`) or it treats
the app as a flat window and never opens a session, and it needs the bundled
Khronos `libopenxr_loader.so`, which the packager fetches and stages on its own.
