use super::{container::Cage, menu::*, panels::*, prefab_registry, room::*};
use draclyn::ecs::prelude::{Entity, World};
use draclyn::prefab::{Prefab, PrefabAssets, PrefabComponent, Value};
use draclyn::{Color, Mesh3D, RenderEnvironment, Transform, UiText, Vec3};

const MAIN: &str = include_str!("../../assets/prefabs/main.prefab.toml");
const MODE: &str = include_str!("../../assets/prefabs/mode.prefab.toml");
const ROOM: &str = include_str!("../../assets/prefabs/room.prefab.toml");

/// The preview binary supplies these through the asset module. Focused
/// component tests instantiate authored prefabs directly, so they provide the
/// same root and PNG decoder when a prefab references project art.
fn editor_assets(world: &mut World) {
    world.insert_resource(draclyn::prefab::EditorProject {
        assets_root: std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets"),
    });
    let mut loader = draclyn::ImageLoader::default();
    loader.add(draclyn::PngLoader);
    world.insert_resource(loader);
}

#[test]
fn scene_components_can_round_trip_their_defaults() {
    let registry = prefab_registry();
    for key in [
        "camera",
        "mesh3d",
        "light3d",
        Cage::TYPE_KEY,
        PanelButton::TYPE_KEY,
        ScoreRows::TYPE_KEY,
        LevelBar::TYPE_KEY,
        Shelf::TYPE_KEY,
        Title::TYPE_KEY,
        MenuButton::TYPE_KEY,
        Caption::TYPE_KEY,
        CircuitFloor::TYPE_KEY,
        StarField::TYPE_KEY,
        Motes::TYPE_KEY,
        RoomLighting::TYPE_KEY,
    ] {
        let value = registry.default_value(key).expect(key).unwrap();
        assert_eq!(registry.normalize(key, &value).unwrap(), value);
    }
}

fn prefab_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut paths = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            paths.extend(prefab_files(&entry.path()));
        } else if entry.path().to_string_lossy().ends_with(".prefab.toml") {
            paths.push(entry.path());
        }
    }
    paths.sort();
    paths
}

#[test]
fn saving_each_scene_keeps_only_the_authored_objects() {
    let registry = prefab_registry();
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
    for path in prefab_files(&assets.join("prefabs")) {
        let mut world = World::new();
        editor_assets(&mut world);
        let prefab = Prefab::load_in(&assets, &path).unwrap();
        prefab.instantiate(&mut world, &registry).unwrap();
        let saved = Prefab::capture(&mut world, &registry, &prefab.name).unwrap();
        assert_eq!(saved.entities.len(), prefab.entities.len());
        for (before, after) in prefab.entities.iter().zip(&saved.entities) {
            assert_eq!(before.id, after.id);
            assert_eq!(before.parent, after.parent);
            assert_eq!(before.transform.translation, after.transform.translation);
            assert_eq!(before.transform.scale, after.transform.scale);
            assert!(before
                .transform
                .rotation
                .iter()
                .zip(after.transform.rotation)
                .all(|(a, b)| (a - b).abs() < 1e-6));
            assert_eq!(before.components.len(), after.components.len());
            for (a, b) in before.components.iter().zip(&after.components) {
                assert_eq!(a.kind, b.kind);
                assert_eq!(
                    registry.normalize(&a.kind, &a.data_as_value()).unwrap(),
                    b.data_as_value()
                );
            }
        }
        let loaded = Prefab::from_toml(&saved.to_toml().unwrap()).unwrap();
        loaded.instantiate(&mut world, &registry).unwrap();
        assert_eq!(
            Prefab::capture(&mut world, &registry, &saved.name).unwrap(),
            saved
        );
    }
}

#[test]
fn inspector_edits_rebuild_one_label_and_reach_the_game_instance() {
    let registry = prefab_registry();
    let mut editor = World::new();
    Prefab::from_toml(MODE)
        .unwrap()
        .instantiate(&mut editor, &registry)
        .unwrap();
    let (entity, button) = editor
        .query::<(Entity, &MenuButton)>()
        .iter(&editor)
        .find(|(_, button)| button.style.action == MenuAction::Start)
        .unwrap();
    let old_text = button.text;
    let mut style = button.style;
    style.color = [0.5, 0.1, 0.8];
    style.font_size = 36.0;
    let at = Vec3::new(0.2, 0.3, -0.6);
    editor.get_mut::<Transform>(entity).unwrap().translation = at;
    registry
        .apply_value(
            &mut editor,
            entity,
            MenuButton::TYPE_KEY,
            &Value::try_from(style).unwrap(),
        )
        .unwrap();
    assert!(editor.get::<UiText>(old_text).is_none());
    let saved = Prefab::capture(&mut editor, &registry, "Actions")
        .unwrap()
        .to_toml()
        .unwrap();
    let mut game = World::new();
    game.insert_resource(registry);
    let (_, ids) = Prefab::from_toml(&saved)
        .unwrap()
        .spawn_indexed(&mut game, PrefabAssets::default())
        .unwrap();
    let start = ids["start"];
    let button = game.get::<MenuButton>(start).unwrap();
    assert_eq!(
        game.get::<Mesh3D>(start).unwrap().color,
        Color::rgb(0.5, 0.1, 0.8)
    );
    assert_eq!(
        game.get::<UiText>(button.text).unwrap().font_size,
        Some(36.0)
    );
    assert_eq!(game.get::<Transform>(start).unwrap().translation, at);
}

fn set_field(prefab: &mut Prefab, kind: &str, key: &str, value: Value) {
    let component = prefab
        .entities
        .iter_mut()
        .flat_map(|row| &mut row.components)
        .find(|c| c.kind == kind)
        .unwrap();
    component.data.insert(key.into(), value);
}

#[test]
fn room_edits_control_the_preview_lighting_and_star_mesh() {
    let mut edited = Prefab::from_toml(ROOM).unwrap();
    set_field(
        &mut edited,
        RoomLighting::TYPE_KEY,
        "sky_horizon",
        Value::try_from([0.2, 0.3, 0.4]).unwrap(),
    );
    set_field(
        &mut edited,
        RoomLighting::TYPE_KEY,
        "energy",
        Value::Float(0.4),
    );
    set_field(
        &mut edited,
        StarField::TYPE_KEY,
        "count",
        Value::Integer(13),
    );
    let mut world = World::new();
    edited.instantiate(&mut world, &prefab_registry()).unwrap();
    let lighting = world.resource::<RenderEnvironment>();
    assert_eq!(lighting.sky_horizon, Color::rgb(0.2, 0.3, 0.4));
    assert_eq!(lighting.sky_top, Color::rgb(0.45, 0.62, 0.85));
    assert_eq!(lighting.sky_bottom, Color::rgb(0.30, 0.22, 0.18));
    assert_eq!(lighting.energy, 0.4);
    let (_, mesh) = world
        .query::<(&StarField, &Mesh3D)>()
        .single(&world)
        .unwrap();
    assert_eq!(mesh.vertices.len(), 4 * 13);
}

#[test]
fn malformed_fields_fail_before_constructing_unbounded_geometry_or_ui() {
    let cage = include_str!("../../assets/prefabs/container.prefab.toml");
    let settings = include_str!("../../assets/prefabs/panels/settings.prefab.toml");
    let scores = include_str!("../../assets/prefabs/panels/leaderboard.prefab.toml");
    for (source, kind, field, bad) in [
        (cage, Cage::TYPE_KEY, "ribs", Value::Integer(1000000)),
        (cage, Cage::TYPE_KEY, "preview_window", Value::Integer(6)),
        (cage, Cage::TYPE_KEY, "opacity", Value::Float(1.2)),
        (settings, LevelBar::TYPE_KEY, "preview", Value::Float(1.5)),
        (
            settings,
            PanelButton::TYPE_KEY,
            "label_width",
            Value::Float(-1.0),
        ),
        (
            scores,
            ScoreRows::TYPE_KEY,
            "empty_font_size",
            Value::Float(0.0),
        ),
        (scores, ScoreRows::TYPE_KEY, "step", Value::Float(-2.0)),
        (ROOM, CircuitFloor::TYPE_KEY, "tiles", Value::Integer(0)),
        (ROOM, StarField::TYPE_KEY, "count", Value::Integer(1000000)),
        (ROOM, Motes::TYPE_KEY, "count", Value::Integer(99999)),
        (ROOM, RoomLighting::TYPE_KEY, "energy", Value::Float(-2.0)),
        (MAIN, Title::TYPE_KEY, "gap", Value::Float(-1.0)),
        (MAIN, Caption::TYPE_KEY, "font_size", Value::Float(0.0)),
        (
            MODE,
            MenuButton::TYPE_KEY,
            "action",
            Value::String("mistyped".into()),
        ),
    ] {
        let mut world = World::new();
        editor_assets(&mut world);
        world.insert_resource(RenderEnvironment::default());
        let before = world.entities().count_spawned();
        let mut prefab = Prefab::from_toml(source).unwrap();
        set_field(&mut prefab, kind, field, bad);
        assert!(prefab.instantiate(&mut world, &prefab_registry()).is_err());
        assert_eq!(world.entities().count_spawned(), before, "{kind}.{field}");
    }
}

#[test]
fn changing_the_window_rebuilds_only_the_shell_and_gameplay_can_move_it() {
    let mut world = World::new();
    let registry = prefab_registry();
    let mut doc =
        Prefab::from_toml(include_str!("../../assets/prefabs/container.prefab.toml")).unwrap();
    set_field(
        &mut doc,
        Cage::TYPE_KEY,
        "preview_window",
        Value::Integer(1),
    );
    set_field(&mut doc, Cage::TYPE_KEY, "ribs", Value::Integer(3));
    set_field(&mut doc, Cage::TYPE_KEY, "opacity", Value::Float(0.4));
    let root = doc.instantiate(&mut world, &registry).unwrap();
    let cage = world.get::<Cage>(root).unwrap();
    let face = cage.faces[1].clone();
    let style = cage.style;
    assert_eq!(face.ribs.len(), 6);
    assert!(face
        .ribs
        .iter()
        .all(|&rib| world.get::<Transform>(rib).unwrap().scale == Vec3::ZERO));
    style.paint(&mut world, &face, false);
    assert_eq!(world.get::<Mesh3D>(face.glass).unwrap().color.a, 0.4);
    assert!(face
        .ribs
        .iter()
        .all(|&rib| world.get::<Transform>(rib).unwrap().scale == Vec3::ONE));
    let before = world.entities().count_spawned();
    Cage::apply(&mut world, root, style).unwrap();
    assert_eq!(world.entities().count_spawned(), before);
    assert!(world.get_entity(face.glass).is_err());
}

#[test]
fn panel_variants_keep_the_game_bindings_and_shelves_are_independent() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets");
    let load = |name: &str| {
        Prefab::load_in(
            &assets,
            &assets.join(format!("prefabs/panels/{name}.prefab.toml")),
        )
        .unwrap()
    };
    for (base, variant, extra) in [
        ("settings", "settings_frame", 5),
        ("summary", "summary_steam", 2),
    ] {
        let base = load(base);
        let variant = load(variant);
        assert_eq!(variant.entities.len(), base.entities.len() + extra);
        for row in base.entities {
            let other = variant.entities.iter().find(|e| e.id == row.id).unwrap();
            assert_eq!(row.parent, other.parent);
            assert!(row
                .components
                .iter()
                .map(|c| &c.kind)
                .eq(other.components.iter().map(|c| &c.kind)));
        }
    }
    let gallery = load("gallery");
    let mut world = World::new();
    editor_assets(&mut world);
    world.insert_resource(prefab_registry());
    let (root, ids) = gallery
        .spawn_indexed(&mut world, PrefabAssets::default())
        .unwrap();
    for index in 0..9 {
        let slot = ids[&format!("slot_{index}")];
        assert!(world.get::<Shelf>(slot).is_some());
        assert_eq!(
            world
                .get::<draclyn::ecs::prelude::ChildOf>(slot)
                .unwrap()
                .parent(),
            root
        );
    }
}
