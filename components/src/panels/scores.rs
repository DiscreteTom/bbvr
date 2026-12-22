//! The editor displays a full column. The game fills the same rows with live scores.
use super::*;
use draclyn::{LabelBuilder, TextAlign};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoreStyle {
    pub position: [f32; 2],
    pub size: [f32; 2],
    pub step: f32,
    pub font_size: f32,
    pub empty_font_size: f32,
}

impl Default for ScoreStyle {
    fn default() -> Self {
        Self {
            position: [70.0, 258.0],
            size: [680.0, 36.0],
            step: 44.0,
            font_size: 28.0,
            empty_font_size: 28.0,
        }
    }
}

#[derive(Component, Clone)]
pub struct ScoreRows {
    pub style: ScoreStyle,
    pub rows: [Entity; 10],
}

impl PrefabComponent for ScoreRows {
    const TYPE_KEY: &'static str = "bbvr::ScoreRows";
    type Data = ScoreStyle;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Score rows",
            "BBVR/Panels",
            vec![
                EditorField::new("position", "First row (px)", Kind::Vector2, true),
                EditorField::new("size", "Row size (px)", Kind::Vector2, true),
                EditorField::new("step", "Row spacing (px)", Kind::Number, true),
                EditorField::new("font_size", "Font size", Kind::Number, true),
                EditorField::new(
                    "empty_font_size",
                    "Empty list font size",
                    Kind::Number,
                    true,
                ),
            ],
        )
    }
    fn validate(data: &Self::Data) -> Result<(), String> {
        if data.step <= 0.0 || !data.step.is_finite() || !Vec2::from(data.position).is_finite() {
            return Err("Use a finite position and positive row spacing".into());
        }
        check_text(data.size, data.empty_font_size)?;
        check_text(data.size, data.font_size)
    }
    fn capture(world: &World, entity: Entity) -> Option<Self::Data> {
        Some(world.get::<Self>(entity)?.style.clone())
    }
    fn apply(world: &mut World, entity: Entity, style: Self::Data) -> Result<(), String> {
        Self::remove(world, entity);
        let rows = std::array::from_fn(|i| {
            let pos = Vec2::from(style.position) + Vec2::Y * style.step * i as f32;
            LabelBuilder::new(format!("{}.    SCORE {}", i + 1, (10 - i) * 1000))
                .colored(Color::rgb(0.86, 0.90, 0.98))
                .aligned(TextAlign::Center)
                .font_size(style.font_size)
                .spawn(world, UiNode::at(pos, style.size.into()), Some(entity))
        });
        world.entity_mut(entity).insert((
            UiNode::full_rect(),
            ComputedRect::default(),
            Self { style, rows },
        ));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        if let Some(old) = world.entity_mut(entity).take::<Self>() {
            for row in old.rows {
                despawn_recursive(world, row);
            }
            world.entity_mut(entity).remove::<(UiNode, ComputedRect)>();
        }
    }
}
