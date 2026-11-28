# Project-local editor scenes

BBVR has a separate `draclyn-editor` feature and an `editor` binary. It does not
enable the `draclyn-dev` feature set: editor iteration and runtime debugging are
independent build choices.

```sh
draclyn editor
```

The editor scans the project's `assets/` tree and opens `.scene.toml` files from
its asset browser. Scene selection is part of the editor; there is no startup
scene flag.

## What is authored

The editor scenes describe stable scene skeleton and layout:

- `assets/scenes/game.scene.toml`: XR play-space origin, room anchors, cube
  container, sample field blocks, gun anchor and key light;
- `assets/scenes/menu.scene.toml`: the world-space title, four primary menu
  entries and the trigger hint;
- `assets/scenes/gallery.scene.toml`: the gallery grid, four ball exhibits and
  the back control.

These files set `editor_only = true`. `draclyn assets` deliberately skips them,
because custom authoring components do not yet have a generated runtime
constructor. The game continues to create its live scene from Rust.

## What is not authored

Simulation-owned objects remain runtime state:

- balls in flight, trails and recalled balls;
- generated blocks, devices and destroyed-cell effects;
- transient particles, muzzle flashes, score popups and laser sweeps;
- per-frame widget contents, save data, current menu highlight and fade state.

Putting these in a scene would turn a transient game state into an asset and
make opening the editor change gameplay.

## Custom authoring components

`src/editor_scene.rs` registers BBVR-specific components:

- `bbvr::PlayerRig`, `bbvr::Room`, `bbvr::Container` and
  `bbvr::GameplayField` mark stable scene roles;
- `bbvr::GunAnchor`, `bbvr::MenuEntry` and `bbvr::TitleBlock` carry editor data
  without requiring a running game;
- `bbvr::Visual` gives the editor a mesh proxy for layout;
- `bbvr::WorldLabel` creates a world-space text proxy.

The editor binary imports these types from BBVR's library target. The shipping
game binary does not enable or link the editor feature.
