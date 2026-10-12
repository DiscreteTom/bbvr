# BBVR

A VR brick game for Pico and Quest, built on the [Draclyn](../draclyn) engine.

You hold a small cube room in one hand and a gun in the other. The cube is a
closed box of gravity-free space with one face open: the face your shot goes in
through. Aim the gun at a face, pull the trigger, and the whole magazine pours
out along that locked line, like a machine gun. The balls fly in through that
face, ricochet off the five closed ones, take hit points off the blocks they
meet, and find their way back out of the window and home to the gun.

Every round carries a green pickup. Strike it and you get one more ball, live
from the next round, so a run that keeps finding the pickups grows from one ball
to a stream.

The room is two layers: an inner room the blocks fill, and a one-cell layer
around it that never fills. The blocks' own wall is not a surface, so a ball
crosses it freely and always has that layer to fly in.

Every round ends with the field growing: eight new blocks land at random empty
cells of the room, along with the round's pickup and up to three random devices,
one hit point tougher than the round before. The inner room holds 1000 cells.
Clearing cells buys room back only until a later scatter wants them again, and
when every cell holds a block or a device the room is full, the run is over and
the score is final.

There is no launch zone and no reload: the decision the game asks for is which
face of the cube to open, and with which line.

The design is in [`docs/gdd/`](./docs/gdd/README.md).

## Layout

| Path | Contents |
| --- | --- |
| `src/sim/` | The whole rule set as plain Rust: the cube, field generation, what a flight means, lasers, the round flow. No engine dependency, tested headlessly |
| `src/game/` | The engine side: the physical world the balls fly in, the blocks and the room's collision, the gun, the grab, the readout on the player's hand, the main menu and its screens, and the synthesised sound |
| `docs/gdd/` | The design document |

The split is deliberate. Everything that decides whether the game is any good
lives in `src/sim`, where a test can run it thousands of times a second. The
rules work entirely in the cube's own space — axis-aligned and centred on the
origin — and so does the physics world, which stays there: the player's rig
carries the inverse of the cube's pose, so turning the room turns the player
around it and nothing inside the world is ever re-posed. `src/sim` asks for
balls and reads back where they are; the engine flies them.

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
| Middle mouse drag | Turn the cube |
| O or Esc | Open the main menu: start, continue, settings, credits, quit |
| X | Swap the hand the gun is in |
| P | Swap between the VR view and AR passthrough (with a headset running) |
| R | Put the cube back in front of you |
| W A S D | Walk |

The first frames are spent starting OpenXR, so the window may sit idle for a few
seconds before anything moves.

The game opens on the main menu — `O`/`Esc`, or the left controller's menu
button. It is where a run is started or continued, and where the settings panel
(the language, the aim line, the controller vibration and the rest) and the
credits live. Opening it over a run pauses the run: its clock and the room both
stop, so a pause mid-volley resumes exactly where it was. The settings are saved
with the profile.

The controllers buzz with the game: the trigger taking, ball hits, bounces, the
laser, the pickup, the round's growth and the end of the run each have their own
pulse, felt in the hand doing the work. It can be turned off in the settings,
and the desktop preview (no controllers) simply drops every pulse.

`BBVR_NO_PREVIEW=1` stops drawing the window while a session is running, which
removes the third scene draw (the window plus one pass per eye) when measuring.
`BBVR_AUTOPLAY=1` plays the run by itself, which is the quickest way to watch a
whole run. It starts the run at launch rather than stopping on the menu.

Headless smoke test:

```sh
cargo run -- --headless --frames 600
```

## In the headset

| Input | Action |
| --- | --- |
| Trigger | Fire into the room, from outside it. A shot the room will not take is refused |
| Squeeze a hand on the cube | Take hold of the cube: it moves and turns with the hand |
| Squeeze, then open | Put the cube down where it is |
| Left or right thumbstick | Turn the room about its own middle, its near face going the way you push: right swings it right, up tips it up. Either stick turns it, and moving the room is the squeeze's job |
| A (right hand) or X (left hand) | Swap the hand the gun is in |
| Y (left hand) | Put the room back in front of you |
| B (right hand) | Swap between the VR view and AR passthrough |
| Menu (left hand) | Open the main menu. Over a screen opened from it, closes back to the menu |

## Tests

```sh
cargo test
```

The suite drives the rules directly, and drives the engine's physics world
against them for the things that need a real solver: the window, the closed
faces, gaps, impacts, and turning the room. Two tests are worth knowing about:

- `every_round_of_a_bot_run_finishes_in_a_time_a_player_would_sit_through`
  plays a 24-round slice of a run with a bot and asserts that no round takes
  longer than a player would sit through. Set `BBVR_BOT_REPORT=1` and add
  `--nocapture` to print the per-round balance.
- `generated_clips_are_valid_wavs` checks the synthesised sound effects.

## Pico / Quest

One command cross-compiles the `cdylib` and wraps it into a signed APK. It needs
the `aarch64-linux-android` target, `cargo-ndk`, the Android SDK, a JDK 17+, and
the engine's `draclyn` CLI, installed once from the engine checkout:

```sh
cargo install --path ../draclyn/crates/draclyn-app
draclyn build-xr
```

The APK settings live in [`build-xr.toml`](./build-xr.toml), so the command
carries no flags: `vendor = "pico"` (the manifest a Pico needs to open a
session), the application id, hand tracking, and API 26. Any of them can still
be overridden for a single build, e.g. `draclyn build-xr --vendor quest`.

`draclyn run` is the same tool's development loop (`cargo run` with the engine
linked as a shared library, so only the game crate recompiles).

The engine's default features stay on — `gamepad`, `cjk-fallback`, `audio`,
`audio-vorbis`, `audio-wav`, `builtin-log` and `runtime-png` — and the game adds
`xr` on top, so the shipped APK has the same engine as the desktop build. API 26,
the `platform` in the file, is required by the `audio` feature, whose AAudio
backend links `-laaudio`, which only exists from API 26. The game also asks for
`panic-names` — off by default in the engine's entry crate, because the names
stay in the binary and a shipped game should not carry its internals, but a
crash log read off a sideloaded headset wants the report to name the system that
failed. It costs ~92 KB; see `draclyn::guide::crash`.

The APK lands in `target/xr-apk/com.discretetom.bbvr.apk`. Install it with:

```sh
adb install -r target/xr-apk/com.discretetom.bbvr.apk
```

The desktop preview draws through the host (wgpu) pass, and since the engine
moved UI onto one shared vertex layout and shader the headset draws the readout
and the menus with the host's own UI pipeline: what the window shows for UI is
what the headset shows. The world pass is still the headset's own, so a good
window frame does not prove the headset's world pass draws. Check the world in
the headset whenever the engine's XR renderer changes — the readout and the
menus drawing over a flat grey world means the world pass submitted its draws
and the driver rejected every one of them. A device run reads back like:

```sh
adb logcat -c && adb shell am start -n com.discretetom.bbvr/android.app.NativeActivity
adb logcat -d -v time | Select-String "bbvr::|draclyn_xr"
```

The headset has to be **worn** for those logs to say anything: with it off, the
runtime reports `should_render=false` and publishes no eye views even when the
app is fine.

A crash is not a signal death any more: the engine logs the report (`panic:` with
the message, the `file:line` and a backtrace, then `the frame loop caught a
crash:` with the system — under `panic-names` — and the phase), and stops the app
with exit code 101, tearing the XR session down on the way out instead of being
killed by the host. There is no on-screen report: the log is the report. The line
to grep in `adb logcat` is `the frame loop caught a crash:`.

`draclyn build-xr --dry-run` prints every tool invocation without touching the
disk. A standalone build bundles the Khronos `libopenxr_loader.so` that ships
inside the CLI, so it stages the loader with no download.
