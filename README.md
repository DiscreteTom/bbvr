# BBVR

This repository contains the source code for
[BBVR on Steam](https://store.steampowered.com/app/4280590/BBVR/). Prebuilt
versions, including Steam PC VR, Steam Frame, standalone desktop, Pico APK and
Web, are available from
[GitHub Releases](https://github.com/DiscreteTom/bbvr/releases).

A WebXR and VR brick game for browsers, Pico, Quest, Steam PC VR and Steam
Frame. It is the example project for the Draclyn engine. Draclyn is not yet
open source, and its source code is not included in this repository.

You hold a cube-shaped container in one hand and a gun in the other. The
container is a closed box of gravity-free space with one open face: the face
your shot enters through. Aim the gun at a face, pull the trigger, and the whole
magazine pours out along that locked line, like a machine gun. The balls fly in
through that face, ricochet off the five closed ones, take hit points from the
blocks they meet, and find their way back out of the window and home to the gun.

Every round carries a green pickup. Strike it and you get one more ball, live
from the next round, so a run that keeps finding the pickups grows from one ball
to a stream.

The container has two layers: an inner container that the blocks fill, and a
one-cell layer around it that never fills. The field's outer boundary is not a
surface, so a ball crosses it freely and always has that layer in which to fly.

Every round ends with the field growing once the last ball is home and every
block-hit score cube has reached the run panel: a batch of new blocks lands in
random empty cells of the container, along with the round's pickup and up to
three random devices, each block one hit point tougher than the round before.
The batch starts at eight blocks and doubles every ten rounds, up to 128, so blocks
accumulate faster the longer a run lasts. The inner container holds 1,000 cells.
Clearing cells buys space back only until a later scatter claims those cells
again. When every cell holds a block or a device, the container is full: the run
is over and the score is final.

There is no launch zone and no reload: the decision the game asks for is which
face of the cube to open, and with which line.

A new arcade game first shows the loss condition, “DON'T LET THE BLOCKS FILL
THE CONTAINER!”, before the container fades in. When the container does fill,
shooting stops, a failure sound plays over the frozen board, and the summary
fades in after the container leaves.

The design is in [`docs/gdd/`](./docs/gdd/README.md).

## Engine setup

BBVR pins Draclyn to a Git tag in `Cargo.toml`. Building from source requires
SSH access to the private engine repository. Install the CLI from the same
tag and fetch the dependencies from the BBVR root.

```sh
cargo install --git ssh://git@github.com/enxyphalon/draclyn.git --tag v0.2.0 draclyn-app
draclyn --version
cargo fetch --locked
```

If Cargo needs your system Git and SSH configuration, set
`CARGO_NET_GIT_FETCH_WITH_CLI=true` in your environment. When upgrading the
engine, update the CLI and the tag together and commit the resulting
`Cargo.lock` with `Cargo.toml`.

## Layout

Run Draclyn commands from the workspace root. The default Cargo member is
`game/`. All three packages inherit their version from the root `Cargo.toml`.

| Path | Contents |
| --- | --- |
| `game/` | The `bbvr` package, including the `bbvr-desktop` executable and Android and Web entry points |
| `game/src/sim/` | The plain Rust rules for the cube, field generation, flights, lasers, rounds and saves |
| `game/src/game/` | Draclyn integration, physics, controls, visuals, menus, sound and music |
| `components/` | Room and menu components shared by the game and editor |
| `editor/` | The `bbvr-editor` package, built with the `draclyn-editor` feature |
| `assets/` | Source audio, translations, shaders and editable prefabs |
| `game/src/assets/` | Generated Rust modules, ignored by Git |
| `project.draclyn.toml` | Draclyn project title, asset directories, icon and named build presets |
| `docs/gdd/` | The design document |

After a fresh checkout, generate the game modules before the first run,
test or Android build.

```sh
draclyn assets
```

The split is deliberate. Everything that decides whether the game is any good
lives in `game/src/sim`, where a test can run it thousands of times a second. The
rules work entirely in the cube's own space — axis-aligned and centred on the
origin — and so does the physics world, which stays there: the player's rig
carries the inverse of the cube's pose, so turning the container turns the
player around it and nothing inside the world is ever re-posed. `game/src/sim` asks
for balls and reads back where they are; the engine flies them.

## Editor

Open BBVR from the Draclyn project manager, or run:

```sh
draclyn editor
```

Open **Assets → prefabs** and choose a scene. Changes here feed the running
game through the same components registered in `components/src/lib.rs`.

| Prefab | What to adjust |
| --- | --- |
| [main](assets/prefabs/main.prefab.toml) | Position and colour the title blocks and seven buttons. Set letter spacing, label size, font size, label drop, trigger hint and version placement. |
| [mode](assets/prefabs/mode.prefab.toml) | Arrange Continue, Start, Leaderboard, Back and the hint. The preview shows every action. The game hides unavailable actions and centres two-button rows around Start. |
| [room](assets/prefabs/room.prefab.toml) | Set the top, horizon and bottom sky colours and ambient energy on Play space. Select its children for floor size and tiling, star density and radius, and mote count, size, lifetime and spread. |
| [container](assets/prefabs/container.prefab.toml) | Select **Container shell** to edit bar width, rib count, glass tint and opacity, and frame colours. Preview faces 0–5 correspond to +X, −X, +Y, −Y, +Z and −Z. The simulation chooses the actual window. |
| [standard](assets/prefabs/guns/standard.prefab.toml), [draclyn](assets/prefabs/guns/draclyn.prefab.toml) | Expand **Barrel** to adjust its grip and rails. Mesh sizes and positions are in metres. The hand, shot marker and gallery use these models. |
| [run](assets/prefabs/hud/run.prefab.toml), [controls](assets/prefabs/hud/controls.prefab.toml) | Place the live readouts, capacity bar and controls. The game uses the physical panel heights to position both against the container and animate score arrivals. |
| [message](assets/prefabs/hud/message.prefab.toml), [magazine](assets/prefabs/hud/magazine.prefab.toml) | Adjust the shared briefing and notice layout or the ammunition readout. Message translation is relative to the head, with negative Z in front. Magazine translation and rotation are relative to the muzzle. |
| [pause](assets/prefabs/panels/pause.prefab.toml), [help](assets/prefabs/panels/help.prefab.toml), [credits](assets/prefabs/panels/credits.prefab.toml) | Arrange text, backgrounds and controls. The game handles the credits unlock. |
| [gallery](assets/prefabs/panels/gallery.prefab.toml) | Position, rotate and scale the shelves. The game supplies the models, locks, hover cards and selection controls. |
| [settings](assets/prefabs/panels/settings.prefab.toml), [settings_frame](assets/prefabs/panels/settings_frame.prefab.toml) | Edit language and scale choices, level bars and actions. Steam Frame has its own taller layout with foveation choices. |
| [leaderboard](assets/prefabs/panels/leaderboard.prefab.toml), [summary](assets/prefabs/panels/summary.prefab.toml), [summary_steam](assets/prefabs/panels/summary_steam.prefab.toml) | Set column widths, row spacing, fonts and action positions. Steam builds use the second summary layout and show the global leaderboard column. |

1. For menus, use **2D**, turn **Grid** off and scroll up over the centre to
   zoom in. For the room, switch to **3D** and press **Play** to see particles.
2. Select an entity in the hierarchy. Use **W**, **E** and **R** for move,
   rotate and scale, or enter values in **Inspector**. Transforms and physical
   panel sizes use metres. UI nodes, level bars and score rows use canvas pixels.
   BBVR colours use RGB values from 0 to 1. Built-in UI colours use hex.
3. Choose **Save prefab**, then run `draclyn assets` and `draclyn test --locked`.
   Run `draclyn run --preset steam-pcvr` to check the result in XR. Commit the
   source TOML files. Generated modules in `game/src/assets/` are ignored.

Keep menu controls, captions and the title directly under the root. Keep one
of each action and caption role. The game binds by role, so display names can
change. XR places the menu root and anchors the room to the player. The editor
shows static English labels. The game supplies translations from
`assets/strings.i18n.csv`, the build version, animation, face numbers and shot
handling. The game still creates blocks, moving balls and effects as the run
changes.

For a gun, switch to **3D**, select **Barrel**, move the cursor over the
viewport and press **F**. Drag with the middle mouse button to orbit. Keep
`barrel` directly under the muzzle and the grip and rails under the barrel.
The front of the barrel points down local −Z. Keep its front face at the
origin so the art lines up with the shot. The game owns the muzzle pose,
the container root transform and its 84 cm collision boundary.

For a HUD, use **2D** with the grid off and zoom in. Keep the existing IDs
and the root presenter set to `panel`. The game attaches the message panel to
the headset when it opens. Live labels replace sample text. The capacity
bar uses the simulation's cell count and warning colours. The tutorial
temporarily expands the run line, then restores the authored layout.

For a helper screen, search **Assets** for a filename such as
`settings.prefab` under **prefabs → panels**. The custom controls are under
**BBVR/Panels**. Keep the entity IDs in the TOML and keep cubes and shelves
directly under the screen root. You can rename them in the hierarchy. The
game binds each screen by ID and replaces preview text, example scores and
meter values with translations and player data.

To open a screen directly in PC VR, set one development switch in PowerShell.
The other switches are `BBVR_OPEN_GALLERY`, `BBVR_OPEN_LEADERBOARD` and
`BBVR_OPEN_SUMMARY`.

```powershell
$env:BBVR_OPEN_SETTINGS = '1'
draclyn run --preset steam-pcvr
Remove-Item Env:BBVR_OPEN_SETTINGS
```

### Replay editor input

Draclyn accepts a text file with one input event per line. The first number
is the frame. Coordinates depend on window size and panel layout. For example,
this script frames the current selection and zooms in.

```text
10 cursor 705 518
12 key KeyF press
13 key KeyF release
15 wheel 0 2
20 screenshot target/editor-preview.png
```

Save it as `target/preview.txt` and run
`draclyn editor -- --frames 24 --window-size 1500x980 --input-script target/preview.txt`.
Use a longer script to search Assets and select an entity before framing it.

The editor builds independently with the `editor` Cargo profile and caches
previews in `target/draclyn/cache/preview.bin`.

## PC / OpenXR

```sh
draclyn run
```

On Windows, make sure the 64-bit `openxr_loader.dll` is on `PATH` or next
to the executable. Select a headset runtime or simulator as the active
OpenXR runtime before launching.

PC builds require XR input. BBVR opens a desktop preview window that
mirrors the rendered view and has no
mouse-and-keyboard stand-in. The preview uses a fixed 60° vertical field of view
and follows the runtime's left-eye position and orientation, giving the desktop
window the same 6DoF viewpoint without the headset lens's very wide edges. The
first frames are spent starting OpenXR, so presentation may wait a few seconds
before anything appears. When the runtime ends the OpenXR instance, the app
shuts down cleanly rather than remaining alive without an output.

For a Steam PC VR development run, use `draclyn run --preset steam-pcvr`.
Draclyn stages the Steam runtime automatically when building a release bundle.

```powershell
draclyn build --preset steam-pcvr --release
```

This builds a self-contained bundle under
`target/draclyn/dist/<version>/steam-pcvr/release/<target>/` with Steamworks
lifecycle management, `bbvr-desktop.exe` and the required `steam_api64.dll`.
The build pins App ID `4280590` in `STEAM_APP_ID`.

Steam builds mirror the profile and both run slots through Steam Remote Storage.
On launch, each file keeps whichever copy is newer; a local save that has never
reached Steam is uploaded, and saves or deletions made during play are mirrored
immediately. Steam PC VR and Steam Frame use the same file names and both sync
platforms, so a run can move between them. Steam Cloud must be enabled for App
ID `4280590` in Steamworks; without Steam, the game keeps using the local save.

The arcade leaderboard also submits each finished score to the descending
numeric Steam leaderboard `BBVR_ArcadeScore` with keep-best semantics. Its panel
shows the local top ten on the left and the Steam global top ten with player
names on the right; the Steam column exists only in `steam-pcvr` and
`steam-frame` builds. Missing or unavailable Steam data is shown inside that
column without hiding the local board.

Steam builds also mirror these five milestones into Steam achievements:

- `tutorial`: complete the tutorial.
- `bb`: break every block in the title's `BBVR`.
- `50`: reach round 50 in arcade mode.
- `99`: reach round 99 in endless mode.
- `draclyn`: unlock the Draclyn ball from the credits.

The IDs and conditions are defined in `steam_achievements.rs`. On launch the
game does not grant achievements from the loaded profile. Every achievement
must be earned again by reaching its milestone during a session.

### Steam PC VR package

Build the Windows depot artifact with:

```powershell
pwsh -File scripts/package-steam.ps1
```

The script regenerates the baked assets, asks `draclyn build` for a complete
`steam-pcvr` bundle, renames its executable to `bbvr.exe`, adds the Visual C++
runtime DLL, and writes
`target/dist/bbvr-steam-pcvr-<version>.zip`. The ZIP root contains exactly:

- `bbvr.exe`
- `steam_api64.dll`
- `VCRUNTIME140.dll`

Keep those files at the depot root rather than inside a top-level folder, and
replace the versioned ZIP whenever the build changes. The script prints the ZIP
path, size and SHA-256 after validating its entries.

### Steam Frame (Linux ARM64)

Steam Frame is an ARM64 Linux SteamVR target. Use the separate `steam-frame`
feature so the Windows and Steam Frame builds cannot be confused:

```sh
rustup target add aarch64-unknown-linux-gnu
draclyn build --preset steam-frame --release
```

The bundle includes Steamworks' ARM64 `libsteam_api.so` from the target's build
output. The game links with `$ORIGIN` RUNPATH, so that `.so` beside `bbvr` is
found at launch. On a Windows development host, install `cargo-zigbuild` and
Zig, then use
`cargo zigbuild --target aarch64-unknown-linux-gnu.2.31` in place of
`draclyn build`; a native ARM64 Linux host can use the command above directly.
The packaging script forwards BBVR's project identity when it has to call
`cargo zigbuild`. Cross-building the engine's ALSA and gamepad backends also
needs an ARM64 Linux sysroot with `libasound` and `libudev` plus pkg-config
metadata (`PKG_CONFIG_PATH`, `PKG_CONFIG_ALLOW_CROSS=1`).

The standalone build uses `AppBuilder::without_window()`: the headset is its
only presentation output and it does not create a desktop preview window.
BBVR's XR input map gives Steam Frame's LB and RB the same fire/handover action
as LT and RT on the same hand. The raw bumper inputs remain distinct in
Draclyn, so another game can bind them to extra actions or omit the trigger
alias.

The `steam-frame` feature requests eye tracking and exposes Draclyn's
eye-tracked foveated rendering. Foveation starts disabled; the settings panel
offers disabled, low, medium and high, and the saved choice applies live without
recreating the XR session. On Vulkan the runtime supplies a fragment-density map
and the engine moves its clear region with the player's gaze. Other targets
leave eye tracking and foveation disabled; a runtime without the complete
OpenXR/Vulkan foveation chain logs a warning and continues unfoveated.

Steam Frame builds do not enable Draclyn's `xr-foveation-debug` feature, so the
gaze-centre crosshairs and angular guide rings do not appear in the shipped
headset view.

Build the Steam Frame depot artifact with:

```powershell
pwsh -File scripts/package-steam-frame.ps1
```

On a Windows development host, the script requires `cargo-zigbuild`, Zig,
`pkgconf`, and an ARM64 Linux sysroot containing ALSA and udev. WinGet installs
Zig and pkg-config under package directories that are not always on `PATH`, so
prepare the process environment first:

```powershell
winget install --id zig.zig --exact
cargo install cargo-zigbuild
winget install --id pkgconf.pkgconf --exact

$zig = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\zig.zig_*" `
    -Recurse -Filter zig.exe |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1
$pkgConfig = Get-ChildItem "$env:ProgramFiles\pkgconf-*" `
    -Recurse -Filter pkg-config.exe |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1
if (-not $zig -or -not $pkgConfig) {
    throw "Zig and pkgconf must both be installed"
}

$env:PATH = "$($zig.Directory.FullName);$($pkgConfig.Directory.FullName);$env:PATH"
$env:PKG_CONFIG_ALLOW_CROSS = '1'
$env:PKG_CONFIG_PATH = (Resolve-Path 'target\cross-sysroot\lib\pkgconfig').Path
$env:PKG_CONFIG_SYSROOT_DIR = (Resolve-Path 'target\cross-sysroot').Path

pwsh -File scripts/package-steam-frame.ps1
```

The sysroot must provide `lib/pkgconfig/alsa.pc`, `lib/pkgconfig/libudev.pc`,
and the matching libraries under `usr/lib/aarch64-linux-gnu`. The packaging
script does not download that sysroot. If Cargo reports `Failed to find zig`,
the Zig directory is still missing from `PATH`; if `alsa-sys` reports that
pkg-config cannot cross-compile, the three `PKG_CONFIG_*` variables or the
sysroot metadata are missing.

The script regenerates assets, builds the ARM64 Linux executable with
`steam-frame`, stages `bbvr` and the ARM64 `libsteam_api.so`, validates both ELF
headers, and writes `target/dist/bbvr-steam-frame-<version>.zip`. The ZIP root
contains exactly:

- `bbvr`
- `libsteam_api.so`

The game opens on the main menu with the left controller's menu button. It is
where a run is started or continued, and where the help panel
(every headset operation), the settings panel (the language, render scale,
Steam Frame foveation, controller vibration and the rest), the leaderboard
of the player's best runs, and the credits live. Moving between the menu, its
mode screens and those panels fades
the outgoing screen out and the new one in. Opening the menu over a run pauses
the run: its clock and the container both stop, and the container with its two
run panels steps out of view so only the pause menu remains. A pause mid-volley
resumes exactly where it was. The settings and the
leaderboard are saved with the profile. A launch with no profile to read opens
in a supported system language — English, Simplified Chinese, Russian, Spanish,
Portuguese, Japanese, Korean, German or Italian — and otherwise falls back to
English. The settings panel is where it is changed from then on.

On Steam PC VR and Steam Frame, SteamVR opens its own dashboard when the menu
button is pressed. The `steam-pcvr` and `steam-frame` builds also pause the run
behind that dashboard, so closing SteamVR's menu reveals the game's pause menu.
Pico and Quest keep using the controller's menu button directly.

The game opens **in front of the player**: the container and the panel come to
them on the first frame the session reports a head it can place things against.
An app launched from off the play space's own base — or facing away from it —
therefore never starts with the board behind the player. This is the recentre
the system button's long press would make, performed once by the game.

So is the run in progress. *Continue* is the menu's first entry, and it is only
there when there is a run to pick up: the one held under a pause, or the one the
last round ended with. A run is written down at the end of every round, after
every block-hit score has landed — the whole field cell by cell, every block
with the hit points it has left, and the balls in the gun — so closing the app
mid-run costs the round the player was in, which is played again from the
trigger, and nothing else. A run that is over leaves no save behind. Every
finished run goes onto the leaderboard, which the end-of-run summary shows
beside the run's numbers.

The controllers buzz with the game at two moments: the trigger taking and the
ball landing back in the gun, both felt in the hand holding the gun. It can be
turned off in the settings, and a runtime with no controllers drops every pulse.

`BBVR_AUTOPLAY=1` plays the run by itself, which is the quickest way to watch a
whole run. It starts the run at launch rather than stopping on the menu.

With `RUST_LOG=debug`, the game logs a frame meter once a second: the frame's
period, what the game's own systems took, the render pass and everything else,
the physics step, and how much the container contains for drawing. It is the
`bbvr::perf` target on the desktop and the `bbvr::game::perf` tag in `adb
logcat`, so a run read off a headset says where a dropped frame went.

Headless smoke test:

```sh
draclyn run -- --headless --frames 600
```

## In the headset

| Input | Action |
| --- | --- |
| Trigger on the gun hand | Fire into the container, from outside it. A shot the container will not take is refused |
| Trigger on the empty hand | Take the gun in that hand. This pull does not fire; the next pull from that hand does |
| Squeeze a hand on the cube | Take hold of the cube: it follows the hand's position while its rotation stays locked |
| Squeeze, then open | Put the cube down where it is |
| Left or right thumbstick | Turn the container about its own middle, its near face going the way you push: right swings it right, up tips it up. Either stick turns it, including while squeezing; the squeeze is the only way to move it |
| A / B / X / Y (tap) | Swap between the VR view and AR passthrough on every screen |
| A / B / X / Y (hold 0.6 s) | Call every ball of the volley home: a round the container has closed on comes back to the gun |
| System button (long press) | Recenter the play space and put the container and any open panel back in front of you |
| Menu (left hand) | Open the main menu. Over a screen opened from it, closes back to the menu |

## WebXR

The `web` preset packages BBVR's WebXR `cdylib` with `wasm-pack` and builds the
browser entry page from [`web/index.html`](./web/index.html):

```powershell
draclyn build --preset web --release
```

The package is written to
`target/draclyn/dist/<version>/web/release/wasm32-unknown-unknown/`. Serve that
directory over localhost or HTTPS:

```powershell
$web = Get-ChildItem 'target/draclyn/dist/*/web/release/wasm32-unknown-unknown' `
    -Directory | Sort-Object LastWriteTime | Select-Object -Last 1
python -m http.server 8765 --directory $web.FullName
```

Then open `http://localhost:8765/` in a WebXR-capable browser. The preset names
the generated canvas `draclyn-webxr-canvas`, matching the WebXR runner. The
page renders the menu immediately as a monoscopic preview. **Enter VR** and
**Enter AR** request the matching `immersive-vr` or `immersive-ar` session and
use the headset browser's `XRWebGLLayer`; a button must be clicked by the player
because WebXR requires user activation. The engine only shows entry buttons for
modes the browser reports as supported. AR uses an alpha-blended layer and BBVR
automatically drops its opaque sky and floor so the physical room shows through.

The HTML page is a project-owned template. The CLI replaces `{{title}}`,
`{{module}}` and `{{canvas_id}}` when writing the final `index.html`, so the
loading presentation and page chrome can be customized without changing the
game or engine. If the template is removed, Draclyn falls back to its built-in
minimal page.

WebXR fixes the session mode at entry: leave the session with its **Exit VR** /
**Exit AR** button before choosing the other mode. Unlike the OpenXR builds, the
controller face-button live toggle cannot replace a running browser session.

The web build needs `wasm-pack` and the `wasm32-unknown-unknown` target. The
project manifest defines this target as the `web` preset, so
`draclyn build --preset web` is the canonical packaging command;
`scripts/build-web.ps1` is a thin convenience wrapper around it.
Progress and settings are stored in browser `localStorage`. Music and effects
use Web Audio; browsers may keep audio suspended until the first click, key or
touch, and then resume it automatically. Hand tracking is not exposed by the
WebXR backend, and the direct layer path does not run MSAA, post-processing,
bloom or foveation. Controller poses, standard gamepad buttons/axes and browser
haptics are mapped to BBVR's existing XR input APIs.

## All-platform package

Build every release package with:

```powershell
pwsh -NoProfile -File scripts/package-all.ps1
```

The script builds desktop, Steam PCVR, Steam Frame, Pico and Web in order,
validates their entry points, packages the Pico APK at the ZIP root, and
writes:

- `target/dist/bbvr-desktop-<version>.zip`
- `target/dist/bbvr-steam-pcvr-<version>.zip`
- `target/dist/bbvr-steam-frame-<version>.zip`
- `target/dist/bbvr-pico-<version>.zip`
- `target/dist/bbvr-web-<version>.zip`

It prints the size and SHA-256 of every artifact. Add `-InstallPico` to install
the APK when exactly one adb device is connected; if no device is connected the
Pico package still builds and the script continues with a warning.

## Licensing

BBVR's source code is licensed under the
[GNU Affero General Public License v3.0 only](LICENSE). If you distribute a
modified build or make a modified version available to users over a network,
you must provide its corresponding source under the AGPL.

Original BBVR artwork, icons, music edits, sound effects and other non-code
media are dedicated to the public domain under
[CC0 1.0 Universal](LICENSES/CC0-1.0.txt). You may reuse, modify and sell them
without attribution. The exact scope and third-party exceptions are recorded in
[ASSET_LICENSES.md](ASSET_LICENSES.md).

## Tests

```sh
draclyn test
```

`draclyn test` selects the game and components packages and enables the
`draclyn-test` feature, so all unit and integration
test executables share one dynamic engine library instead of embedding another
engine copy in each binary. Arguments are forwarded to Cargo before `--` and to
the test harness after it, for example:

```sh
draclyn test -- --nocapture
```

Run `./scripts/test-workspace.ps1` in PowerShell to check the package and
distribution targets.

The suite drives the rules directly, and drives the engine's physics world
against them for the things that need a real solver: the window, the closed
faces, gaps, impacts, and turning the container. Two tests are worth knowing
about:

- `every_round_of_a_bot_run_finishes_in_a_time_a_player_would_sit_through`
  plays a 24-round slice of a run with a bot and asserts that no round takes
  longer than a player would sit through. Set `BBVR_BOT_REPORT=1` and add
  `--nocapture` to print the per-round balance.
- `generated_clips_are_valid_wavs` checks the synthesised sound effects.

## Pico / Quest

One command cross-compiles the `cdylib` and wraps it into a signed APK. It needs
the `aarch64-linux-android` target, `cargo-ndk`, the Android SDK, a JDK 17+, and
the `draclyn` CLI. Draclyn and its CLI are not included in this repository;
development builds require access to the engine separately. Once `draclyn` is
installed and on `PATH`, run:

```sh
draclyn build --preset pico --release
```

The APK settings live in the `pico` preset in
[`project.draclyn.toml`](./project.draclyn.toml): the vendor manifest Pico needs
to open a session, the application id, hand tracking, and API 26. `quest`
inherits the same settings and changes the vendor; any field can still be
overridden for a single build, e.g. `draclyn build --preset pico
--vendor quest`.

`draclyn run` is the development loop: it supplies `project.draclyn.toml` to the
build, enables `draclyn-dev` (the engine linked as a shared library plus the
runtime debug server), and recompiles only the game crate. Use `draclyn build`
rather than plain `cargo build` so the same project metadata is embedded in
release artifacts.

The engine's default features stay on — `gamepad`, `cjk-fallback`, `audio`,
`audio-vorbis`, `audio-wav`, `builtin-log` and `runtime-png` — and the game adds
`xr` on top, so the shipped APK has the same engine as the desktop build. API 26,
the `platform` in the file, is required by the `audio` feature, whose AAudio
backend links `-laaudio`, which only exists from API 26. The game also asks for
`panic-names` — off by default in the engine's entry crate, because the names
stay in the binary and a shipped game should not carry its internals, but a
crash log read off a sideloaded headset wants the report to name the system that
failed. It costs ~92 KB; see `draclyn::guide::crash`.

The APK lands in
`target/draclyn/dist/<version>/pico/release/android-arm64-v8a/com.discretetom.bbvr.apk`.
Install it with:

```sh
$apk = Get-ChildItem 'target/draclyn/dist/*/pico/release/android-arm64-v8a/com.discretetom.bbvr.apk' |
    Sort-Object LastWriteTime |
    Select-Object -Last 1
adb install -r $apk.FullName
```

The headset draws the container panels and the menus through the engine's shared
UI pipeline. Check the world in the headset whenever the engine's XR renderer
changes — container panels and menus drawn over a flat grey world mean the world
pass submitted its draws and the driver rejected every one of them. A device run
reads back like:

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

`draclyn build --preset pico --dry-run` prints every tool
invocation without touching the disk. A standalone build bundles the Khronos
`libopenxr_loader.so` that ships inside the CLI, so it stages the loader with no
download.
