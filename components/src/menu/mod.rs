//! The same meshes and world panels are built by the Inspector and game.
mod title;
use draclyn::ecs::prelude::{ChildOf, Component, Entity, World};
use draclyn::prefab::{ComponentSchema, EditorField, EditorFieldKind as Kind, PrefabComponent};
use draclyn::{
    despawn_recursive, Color, ComputedRect, LabelBuilder, Mesh3D, PrefabRegistry, TextAlign,
    Transform, UiNode, UiPresenter, Vec2, Vec3,
};
use serde::{Deserialize, Serialize};
pub use title::Title;

pub(super) fn register(registry: &mut PrefabRegistry) {
    registry
        .register::<MenuButton>()
        .register::<Title>()
        .register::<Caption>();
}

pub const BUTTON_SIDE: f32 = 0.07;
pub const LABEL_DROP: f32 = BUTTON_SIDE * 0.866_025_4 + 0.006 + 0.0805 * 0.5;
pub const OUTLINE: f32 = 2.0;
pub const OUTLINE_COLOR: Color = Color::rgb(0.015, 0.025, 0.04);

/// One action the menu can take.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MenuAction {
    Tutorial,
    Arcade,
    Endless,
    Gallery,
    Start,
    Continue,
    Leaderboard,
    Settings,
    Credits,
    Back,
    Quit,
}

impl MenuAction {
    // The game replaces preview copy with its active translation on binding.
    fn preview(self) -> &'static str {
        match self {
            Self::Tutorial => "TUTORIAL",
            Self::Arcade => "ARCADE MODE",
            Self::Endless => "ENDLESS MODE",
            Self::Gallery => "GALLERY",
            Self::Start => "START NEW GAME",
            Self::Continue => "CONTINUE",
            Self::Leaderboard => "LEADERBOARD",
            Self::Settings => "SETTINGS",
            Self::Credits => "CREDITS",
            Self::Back => "BACK",
            Self::Quit => "QUIT",
        }
    }
}

use crate::check_color;

pub(crate) fn check_text(size: [f32; 2], font: f32) -> Result<(), String> {
    if [size[0], size[1], font]
        .into_iter()
        .all(|v| v.is_finite() && v > 0.0)
    {
        Ok(())
    } else {
        Err("Label width, height and font size must be positive".into())
    }
}

pub(crate) fn label(world: &mut World, parent: Entity, content: &str, font_size: f32) -> Entity {
    LabelBuilder::new(content)
        .font_size(font_size)
        .colored(Color::WHITE)
        .outlined(OUTLINE)
        .outline_color(OUTLINE_COLOR)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::full_rect(), Some(parent))
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct ButtonStyle {
    pub action: MenuAction,
    pub color: [f32; 3],
    pub label_size: [f32; 2],
    pub label_drop: f32,
    pub font_size: f32,
}

impl Default for ButtonStyle {
    fn default() -> Self {
        Self {
            action: MenuAction::Start,
            color: [0.24, 0.74, 1.0],
            label_size: [0.46, 0.0805],
            label_drop: LABEL_DROP,
            font_size: 52.0,
        }
    }
}

#[derive(Component, Clone, Copy)]
pub struct MenuButton {
    pub style: ButtonStyle,
    pub presenter: Entity,
    pub text: Entity,
}

impl PrefabComponent for MenuButton {
    const TYPE_KEY: &'static str = "bbvr::MenuButton";
    type Data = ButtonStyle;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Menu cube",
            "BBVR/Menu",
            vec![
                EditorField::new("action", "Action", Kind::Text, true),
                EditorField::new("color", "Cube RGB", Kind::Vector3, true),
                EditorField::new("label_size", "Label size (m)", Kind::Vector2, true),
                EditorField::new("label_drop", "Label drop (m)", Kind::Number, true),
                EditorField::new("font_size", "Font size", Kind::Number, true),
            ],
        )
    }
    fn validate(data: &ButtonStyle) -> Result<(), String> {
        if !data.label_drop.is_finite() {
            return Err("Invalid label drop".into());
        }
        check_color(data.color)?;
        check_text(data.label_size, data.font_size)
    }
    fn capture(world: &World, entity: Entity) -> Option<ButtonStyle> {
        Some(world.get::<Self>(entity)?.style)
    }
    fn apply(world: &mut World, entity: Entity, style: ButtonStyle) -> Result<(), String> {
        Self::remove(world, entity);
        let [r, g, b] = style.color;
        let presenter = world
            .spawn((
                UiPresenter::panel(Vec2::new(640.0, 112.0), style.label_size.into()),
                Transform::from_xyz(0.0, -style.label_drop, 0.0),
                ChildOf(entity),
            ))
            .id();
        let text = label(world, presenter, style.action.preview(), style.font_size);
        world.entity_mut(entity).insert((
            Mesh3D::cube(BUTTON_SIDE, Color::rgb(r, g, b)).single_sided(),
            UiNode::full_rect(),
            ComputedRect::default(),
            Self {
                style,
                presenter,
                text,
            },
        ));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        if let Some(button) = world.entity_mut(entity).take::<Self>() {
            despawn_recursive(world, button.presenter);
            world
                .entity_mut(entity)
                .remove::<(Mesh3D, UiNode, ComputedRect)>();
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CaptionRole {
    Hint,
    Version,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct CaptionStyle {
    pub role: CaptionRole,
    pub font_size: f32,
    pub size: [f32; 2],
}

impl Default for CaptionStyle {
    fn default() -> Self {
        Self {
            role: CaptionRole::Hint,
            font_size: 44.0,
            size: [0.64, 0.071],
        }
    }
}

#[derive(Component, Clone, Copy)]
pub struct Caption {
    pub style: CaptionStyle,
    pub text: Entity,
}

impl PrefabComponent for Caption {
    const TYPE_KEY: &'static str = "bbvr::Caption";
    type Data = CaptionStyle;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Menu caption",
            "BBVR/Menu",
            vec![
                EditorField::new("role", "Role", Kind::Text, true),
                EditorField::new("size", "Size (m)", Kind::Vector2, true),
                EditorField::new("font_size", "Font size", Kind::Number, true),
            ],
        )
    }
    fn validate(data: &CaptionStyle) -> Result<(), String> {
        check_text(data.size, data.font_size)
    }
    fn capture(world: &World, entity: Entity) -> Option<CaptionStyle> {
        Some(world.get::<Self>(entity)?.style)
    }
    fn apply(world: &mut World, entity: Entity, style: CaptionStyle) -> Result<(), String> {
        Self::remove(world, entity);
        let (canvas, preview) = match style.role {
            CaptionRole::Hint => (Vec2::new(900.0, 100.0), "- PRESS THE TRIGGER TO FIRE -"),
            CaptionRole::Version => (
                Vec2::new(360.0, 64.0),
                concat!("v", env!("CARGO_PKG_VERSION")),
            ),
        };
        let text = label(world, entity, preview, style.font_size);
        world.entity_mut(entity).insert((
            UiPresenter::panel(canvas, style.size.into()),
            Self { style, text },
        ));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        if let Some(caption) = world.entity_mut(entity).take::<Self>() {
            despawn_recursive(world, caption.text);
            world.entity_mut(entity).remove::<UiPresenter>();
        }
    }
}
