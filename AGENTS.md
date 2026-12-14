# Working Agreement

Short rules for working in this repository.

## 1. Commits

Format every message as `type(scope): subject`, for example `feat(gun): lock aim direction on trigger pull`. Use the imperative mood and keep the subject under ~72 characters. Common types: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`.

Never run `git commit`, `git push`, or another history-changing command unless the user explicitly approves it. When approval is given, write the message to a file and commit with `git commit -F <file>`, then read it back with `git log -1 --format=%B` to catch shell-escaping mistakes.

## 2. Read the Draclyn guide before changing game code

The `intro` page of Draclyn's user-facing guide is required reading. It summarizes the engine architecture, frame model, and debug workflow. Find the source tree of the `draclyn` dependency and read `src/guide/intro.md`; in this checkout it is `../draclyn/crates/draclyn/src/guide/intro.md`. The remaining guide pages live next to it under `src/guide/`.

## 3. Keep files small

Aim to keep every code file under 500 lines. When a file grows past that, split it along business-logic boundaries rather than by technical layer.

## 4. Tests guard every change

Add a test for every bug fix or behaviour change that can be tested, to prevent regressions. When testing is not practical, explain why in the final report. Prefer tests that describe behaviour over tests that mirror the implementation, and update them when the behaviour changes.

Use `draclyn test`, not plain `cargo test`, for the local test loop. It enables
`draclyn-test` so every test harness shares one engine dylib.

## 5. Keep the design documents in sync

If implementation changes a design decision, update the affected file in `docs/gdd/` in the same change, or add a new document if the decision does not fit an existing one. When a tunable value changes, update `docs/gdd/10-tuning-values.md` as well.

## 6. Package the APK when a change is done

When a change is finished, package the APK with `draclyn build --preset pico --release`. If `adb devices` lists a connected headset — a Pico, a Quest, or anything else the tooling can install to — install the APK to it as well, so the device runs the change rather than the last build:

```sh
draclyn build --preset pico --release
$apk = Get-ChildItem 'target/draclyn/dist/*/pico/release/android-arm64-v8a/com.discretetom.bbvr.apk' |
    Sort-Object LastWriteTime |
    Select-Object -Last 1
adb install -r $apk.FullName
```

The APK only needs repackaging when the build could have changed; a change to the docs alone needs no rebuild. Report the APK path and whether it was installed.

## 7. Package Steam PC VR releases with the script

When asked for a Steam upload artifact, run `pwsh -File scripts/package-steam.ps1`. It regenerates assets, builds the release executable with `steam-pcvr`, stages the required runtime DLLs, validates the ZIP entries and writes `target/dist/bbvr-steam-pcvr-<version>.zip`. Report the ZIP path and SHA-256.

## 8. Prepare the Windows Steam Frame cross-build environment

`scripts/package-steam-frame.ps1` needs `cargo-zigbuild`, Zig, pkg-config
(`pkgconf`) and the ARM64 sysroot described in the README. WinGet may install
Zig and pkg-config without adding their directories to `PATH`, and Cargo's
build script for ALSA/udev does not infer the target sysroot.

Before packaging on Windows, add both tool directories to `PATH` and set
`PKG_CONFIG_ALLOW_CROSS=1`, `PKG_CONFIG_PATH` and `PKG_CONFIG_SYSROOT_DIR` as
shown in the README. The sysroot must contain `lib/pkgconfig/*.pc` plus the
ARM64 `libasound.so` and `libudev.so`. Keep those generated files under
`target/`; do not commit them.

“Failed to find zig” or “pkg-config has not been configured to support
cross-compilation” are environment errors, not source failures. Fix the
environment and rerun the packaging script.
