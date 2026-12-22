//! Reusable controls and dynamic rows inside the helper screens.
mod level;
mod scores;
pub use level::LevelBar;
mod shelf;
pub use scores::ScoreRows;
pub use shelf::{Shelf, SLOT_DEPTH, SLOT_SIDE};

use crate::menu::{check_text, label, BUTTON_SIDE};
use draclyn::ecs::prelude::{ChildOf, Component, Entity, World};
use draclyn::prefab::{ComponentSchema, EditorField, EditorFieldKind as Kind, PrefabComponent};
use draclyn::{
    despawn_recursive, Color, ComputedRect, Mesh3D, PrefabRegistry, Transform, UiNode, UiPresenter,
    Vec2, Vec3,
};
use serde::{Deserialize, Serialize};

pub(super) fn register(registry: &mut PrefabRegistry) {
    registry
        .register::<PanelButton>()
        .register::<LevelBar>()
        .register::<ScoreRows>()
        .register::<Shelf>();
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ControlStyle {
    pub preview: String,
    pub color: [f32; 3],
    pub label_width: f32,
    pub font_size: f32,
    pub drop: f32,
    pub depth: f32,
}

impl Default for ControlStyle {
    fn default() -> Self {
        Self {
            preview: "BACK".into(),
            color: [0.48, 0.56, 0.68],
            label_width: 0.42,
            font_size: 46.0,
            drop: 0.075,
            depth: 0.07,
        }
    }
}

#[derive(Component, Clone)]
pub struct PanelButton {
    pub style: ControlStyle,
    pub presenter: Entity,
    pub text: Entity,
}

impl PrefabComponent for PanelButton {
    const TYPE_KEY: &'static str = "bbvr::PanelButton";
    type Data = ControlStyle;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Panel cube",
            "BBVR/Panels",
            vec![
                EditorField::new("preview", "Preview text", Kind::Text, true),
                EditorField::new("color", "Cube RGB", Kind::Vector3, true),
                EditorField::new("label_width", "Label width (m)", Kind::Number, true),
                EditorField::new("font_size", "Font size", Kind::Number, true),
                EditorField::new("drop", "Label drop (m)", Kind::Number, true),
                EditorField::new("depth", "Label depth (m)", Kind::Number, true),
            ],
        )
    }
    fn validate(data: &Self::Data) -> Result<(), String> {
        crate::check_color(data.color)?;
        check_text([data.label_width, 0.0735], data.font_size)?;
        if !data.drop.is_finite() || !data.depth.is_finite() {
            return Err("Invalid label offset".into());
        }
        Ok(())
    }
    fn capture(world: &World, entity: Entity) -> Option<Self::Data> {
        Some(world.get::<Self>(entity)?.style.clone())
    }
    fn apply(world: &mut World, entity: Entity, style: Self::Data) -> Result<(), String> {
        Self::remove(world, entity);
        let [r, g, b] = style.color;
        let size = Vec2::new(style.label_width, 0.0735);
        // Keep the pixel density of the wide, paired and compact labels.
        let canvas = Vec2::new((640.0 * style.label_width / 0.42).round().max(1.0), 112.0);
        let presenter = world
            .spawn((
                UiPresenter::panel(canvas, size),
                Transform::from_xyz(0.0, -style.drop, style.depth),
                ChildOf(entity),
            ))
            .id();
        let text = label(world, presenter, &style.preview, style.font_size);
        world.entity_mut(entity).insert((
            UiNode::full_rect(),
            ComputedRect::default(),
            Mesh3D::cube(BUTTON_SIDE, Color::rgb(r, g, b)).single_sided(),
            Self {
                style,
                presenter,
                text,
            },
        ));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        if let Some(old) = world.entity_mut(entity).take::<Self>() {
            despawn_recursive(world, old.presenter);
            world
                .entity_mut(entity)
                .remove::<(Mesh3D, UiNode, ComputedRect)>();
        }
    }
}
