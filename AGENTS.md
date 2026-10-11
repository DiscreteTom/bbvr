# Working Agreement

Short rules for working in this repository.

## 1. Commits use Conventional Commits

Format every message as `type(scope): subject`, for example `feat(gun): lock aim direction on trigger pull`. Use the imperative mood and keep the subject under ~72 characters. Common types: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`.

## 2. Keep files small

Aim to keep every code file under 500 lines. When a file grows past that, split it along business-logic boundaries rather than by technical layer.

## 3. Test what is testable

Add tests for anything that can be tested. Prefer tests that describe behaviour over tests that mirror the implementation, and update them when the behaviour changes.

## 4. Keep the design documents in sync

If implementation changes a design decision, update the affected file in `docs/gdd/` in the same change, or add a new document if the decision does not fit an existing one. When a tunable value changes, update `docs/gdd/10-tuning-values.md` as well.

## 5. Do not commit without permission

Never run `git commit` (or any other history-changing command) unless the user explicitly approves it. Finish the work, report what changed, and wait for confirmation.

## 6. Package the APK when a change is done

When a change is finished, package the APK with `draclyn build-xr`. If `adb devices` lists a connected headset — a Pico, a Quest, or anything else the tooling can install to — install the APK to it as well, so the device runs the change rather than the last build:

```sh
draclyn build-xr
adb install -r target/xr-apk/com.discretetom.bbvr.apk
```

The APK only needs repackaging when the build could have changed; a change to the docs alone needs no rebuild. Report the APK path and whether it was installed.
