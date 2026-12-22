//! A settings meter creates its percentage label at construction time.
use super::*;
use draclyn::ProgressBarBuilder;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LevelStyle {
    position: [f32; 2],
    size: [f32; 2],
    preview: f32,
}
impl Default for LevelStyle {
    fn default() -> Self {
        Self {
            position: [1040.0, 606.0],
            size: [300.0, 28.0],
            preview: 0.6,
        }
    }
}

#[derive(Component)]
pub struct LevelBar {
    style: LevelStyle,
    pub bar: Entity,
}
impl PrefabComponent for LevelBar {
    const TYPE_KEY: &'static str = "bbvr::LevelBar";
    type Data = LevelStyle;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Settings level",
            "BBVR/Panels",
            vec![
                EditorField::new("position", "Position (px)", Kind::Vector2, true),
                EditorField::new("size", "Size (px)", Kind::Vector2, true),
                EditorField::new("preview", "Preview level", Kind::Number, true),
            ],
        )
    }
    fn validate(data: &Self::Data) -> Result<(), String> {
        if !(0.0..=1.0).contains(&data.preview)
            || data.position.iter().any(|n| !n.is_finite())
            || data.size.iter().any(|n| !n.is_finite() || *n <= 0.0)
        {
            return Err(
                "Use a finite position, positive size and preview level from 0 to 1".into(),
            );
        }
        Ok(())
    }
    fn capture(world: &World, entity: Entity) -> Option<Self::Data> {
        Some(world.get::<Self>(entity)?.style.clone())
    }
    fn apply(world: &mut World, entity: Entity, style: Self::Data) -> Result<(), String> {
        Self::remove(world, entity);
        let bar = ProgressBarBuilder::new(style.preview, 1.0)
            .show_percentage()
            .background(Color::rgba(0.10, 0.14, 0.20, 0.96))
            .corner_radius(10.0)
            .spawn(
                world,
                UiNode::at(style.position.into(), style.size.into()),
                Some(entity),
            );
        world.entity_mut(entity).insert((
            UiNode::full_rect(),
            ComputedRect::default(),
            Self { style, bar },
        ));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        if let Some(old) = world.entity_mut(entity).take::<Self>() {
            despawn_recursive(world, old.bar);
            world.entity_mut(entity).remove::<(UiNode, ComputedRect)>();
        }
    }
}
