//! Authoring representations of BBVR's stable scene skeletons.
//!
//! Dynamic game objects stay out of these scenes. The editor shows the rig,
//! room, container, menu and gallery anchors that a level designer places;
//! balls, generated blocks and transient effects remain runtime state.

use draclyn::ecs::prelude::{Component, Entity, World};
use draclyn::editor::{
    ComponentSchema, EditorApp, EditorComponent, EditorField, EditorFieldKind, EditorRegistry,
};
use draclyn::{
    ChildOf, Color, LabelBuilder, Mesh3D, TextAlign, Transform, UiNode, UiPresenter, Vec2, Vec3,
};
use serde::{Deserialize, Serialize};

pub fn configure(editor: EditorApp) -> EditorApp {
    editor
        .register::<PlayerRig>()
        .register::<Room>()
        .register::<Container>()
        .register::<GameplayField>()
        .register::<GunAnchor>()
        .register::<MenuEntry>()
        .register::<TitleBlock>()
        .register::<Visual>()
        .register::<WorldLabel>()
}

pub fn register_editor_components(mut registry: EditorRegistry) -> EditorRegistry {
    registry
        .register::<PlayerRig>()
        .register::<Room>()
        .register::<Container>()
        .register::<GameplayField>()
        .register::<GunAnchor>()
        .register::<MenuEntry>()
        .register::<TitleBlock>()
        .register::<Visual>()
        .register::<WorldLabel>();
    registry
}

#[derive(Debug, Clone, Copy, Default, Component, Serialize, Deserialize, EditorComponent)]
#[editor(key = "bbvr::PlayerRig", name = "Player Rig", category = "BBVR")]
pub struct PlayerRig {
    pub eye_height: f32,
    pub yaw_degrees: f32,
}

#[derive(Debug, Clone, Copy, Default, Component, Serialize, Deserialize, EditorComponent)]
#[editor(key = "bbvr::Room", name = "VR Room", category = "BBVR")]
pub struct Room {
    pub visible_in_vr: bool,
    pub passthrough_hides: bool,
}

#[derive(Debug, Clone, Copy, Default, Component, Serialize, Deserialize, EditorComponent)]
#[editor(key = "bbvr::Container", name = "Cube Container", category = "BBVR")]
pub struct Container {
    pub side: f32,
    pub window_face: u8,
}

#[derive(Debug, Clone, Copy, Default, Component, Serialize, Deserialize, EditorComponent)]
#[editor(
    key = "bbvr::GameplayField",
    name = "Gameplay Field",
    category = "BBVR"
)]
pub struct GameplayField {
    pub columns: u32,
    pub rows: u32,
    pub depth: u32,
}

#[derive(Debug, Clone, Copy, Default, Component, Serialize, Deserialize, EditorComponent)]
#[editor(key = "bbvr::GunAnchor", name = "Gun Anchor", category = "BBVR")]
pub struct GunAnchor {
    pub preferred_hand: u8,
}

#[derive(Debug, Clone, Default, Component, Serialize, Deserialize, EditorComponent)]
#[editor(key = "bbvr::MenuEntry", name = "Menu Entry", category = "BBVR")]
pub struct MenuEntry {
    pub label: String,
    pub action: String,
}

#[derive(Debug, Clone, Default, Component, Serialize, Deserialize, EditorComponent)]
#[editor(key = "bbvr::TitleBlock", name = "Title Block", category = "BBVR")]
pub struct TitleBlock {
    pub glyph: String,
}

#[derive(Debug, Clone, Component, Serialize, Deserialize)]
#[serde(default)]
pub struct Visual {
    pub shape: String,
    pub size: [f32; 3],
    pub color: String,
    pub blended: bool,
    pub unlit: bool,
}

impl Default for Visual {
    fn default() -> Self {
        Self {
            shape: "cuboid".to_string(),
            size: [1.0, 1.0, 1.0],
            color: "#ffffff".to_string(),
            blended: false,
            unlit: false,
        }
    }
}

impl EditorComponent for Visual {
    const TYPE_KEY: &'static str = "bbvr::Visual";
    type Data = Self;

    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Visual",
            "BBVR",
            vec![
                field("shape", "Shape", EditorFieldKind::Text),
                field("size", "Size", EditorFieldKind::Vector3),
                field("color", "Color", EditorFieldKind::Color),
                field("blended", "Blended", EditorFieldKind::Boolean),
                field("unlit", "Unlit", EditorFieldKind::Boolean),
            ],
        )
    }

    fn capture(world: &World, entity: Entity) -> Option<Self::Data> {
        world.get::<Self>(entity).cloned()
    }

    fn apply(world: &mut World, entity: Entity, data: Self::Data) -> Result<(), String> {
        let color = Color::hex(&data.color).unwrap_or(Color::WHITE);
        let size = Vec3::from_array(data.size);
        let mut mesh = match data.shape.as_str() {
            "sphere" => Mesh3D::sphere(size.x.max(size.y).max(size.z) * 0.5, color),
            "plane" => Mesh3D::plane(Vec2::new(size.x, size.z), color),
            "quad" => Mesh3D::quad(Vec2::new(size.x, size.y), color),
            _ => Mesh3D::cuboid(size, color),
        };
        if data.blended {
            mesh = mesh.blended();
        }
        if data.unlit {
            mesh = mesh.unlit();
        }
        world.entity_mut(entity).insert((mesh, data));
        Ok(())
    }
}

#[derive(Debug, Clone, Component, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldLabel {
    pub text: String,
    pub width: f32,
    pub height: f32,
    pub font_size: f32,
    pub color: String,
}

impl Default for WorldLabel {
    fn default() -> Self {
        Self {
            text: "Label".to_string(),
            width: 0.5,
            height: 0.08,
            font_size: 44.0,
            color: "#ffffff".to_string(),
        }
    }
}

#[derive(Component)]
struct LabelPresenter(Entity);

impl EditorComponent for WorldLabel {
    const TYPE_KEY: &'static str = "bbvr::WorldLabel";
    type Data = Self;

    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "World Label",
            "BBVR",
            vec![
                field("text", "Text", EditorFieldKind::Text),
                field("width", "Width", EditorFieldKind::Number),
                field("height", "Height", EditorFieldKind::Number),
                field("font_size", "Font Size", EditorFieldKind::Number),
                field("color", "Color", EditorFieldKind::Color),
            ],
        )
    }

    fn capture(world: &World, entity: Entity) -> Option<Self::Data> {
        world.get::<Self>(entity).cloned()
    }

    fn apply(world: &mut World, entity: Entity, data: Self::Data) -> Result<(), String> {
        if let Some(old) = world.get::<LabelPresenter>(entity).map(|label| label.0) {
            if world.get_entity(old).is_ok() {
                draclyn::despawn_recursive(world, old);
            }
        }
        let presenter = world
            .spawn((
                UiPresenter::panel(Vec2::new(640.0, 112.0), Vec2::new(data.width, data.height)),
                Transform::default(),
                ChildOf(entity),
            ))
            .id();
        LabelBuilder::new(&data.text)
            .font_size(data.font_size)
            .colored(Color::hex(&data.color).unwrap_or(Color::WHITE))
            .aligned(TextAlign::Center)
            .spawn(world, UiNode::full_rect(), Some(presenter));
        world
            .entity_mut(entity)
            .insert((data, LabelPresenter(presenter)));
        Ok(())
    }

    fn remove(world: &mut World, entity: Entity) {
        if let Some(presenter) = world.get::<LabelPresenter>(entity).map(|label| label.0) {
            if world.get_entity(presenter).is_ok() {
                draclyn::despawn_recursive(world, presenter);
            }
        }
        if let Ok(mut entity) = world.get_entity_mut(entity) {
            entity.remove::<(Self, LabelPresenter)>();
        }
    }
}

fn field(key: &str, label: &str, kind: EditorFieldKind) -> EditorField {
    EditorField::new(key, label, kind, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::editor::EditorScene;
    use std::path::Path;

    #[test]
    fn every_editor_scene_loads_and_instantiates() {
        let registry = register_editor_components(EditorRegistry::default().with_builtins());
        let scenes = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/scenes");
        let mut files = std::fs::read_dir(scenes)
            .unwrap()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.to_string_lossy().ends_with(".scene.toml"))
            .collect::<Vec<_>>();
        files.sort();
        assert_eq!(files.len(), 3, "BBVR has game, menu and gallery scenes");

        for path in files {
            let scene = EditorScene::load(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            assert!(scene.editor_only);
            let mut world = World::default();
            world.insert_resource(draclyn::editor::EditorProject {
                assets_root: Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"),
            });
            scene
                .instantiate(&mut world, &registry)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let captured = EditorScene::capture(&mut world, &registry, &scene.name).unwrap();
            assert_eq!(captured.nodes.len(), scene.nodes.len());
        }
        registry
            .keys()
            .find(|key| *key == "bbvr::MenuEntry")
            .expect("BBVR menu entries are inspectable");

        let (_app, state) = crate::editor_app().build_headless().unwrap();
        assert!(
            state.selected().is_some(),
            "the editor opens one of BBVR's scenes automatically"
        );
    }
}
