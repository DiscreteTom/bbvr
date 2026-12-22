//! One recessed exhibit. The game adds the selected ball or its lock.
use super::*;
pub const SLOT_SIDE: f32 = 0.17;
pub const SLOT_DEPTH: f32 = 0.014;
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShelfStyle {
    fill: [f32; 3],
    edge: [f32; 3],
}
impl Default for ShelfStyle {
    fn default() -> Self {
        Self {
            fill: [0.055, 0.075, 0.11],
            edge: [0.22, 0.38, 0.52],
        }
    }
}
#[derive(Component)]
pub struct Shelf {
    style: ShelfStyle,
    parts: Vec<Entity>,
}
impl PrefabComponent for Shelf {
    const TYPE_KEY: &'static str = "bbvr::Shelf";
    type Data = ShelfStyle;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Gallery shelf",
            "BBVR/Panels",
            vec![
                EditorField::new("fill", "Recess RGB", Kind::Vector3, true),
                EditorField::new("edge", "Edge RGB", Kind::Vector3, true),
            ],
        )
    }
    fn validate(data: &Self::Data) -> Result<(), String> {
        crate::check_color(data.fill)?;
        crate::check_color(data.edge)
    }
    fn capture(world: &World, entity: Entity) -> Option<Self::Data> {
        Some(world.get::<Self>(entity)?.style.clone())
    }
    fn apply(world: &mut World, entity: Entity, style: Self::Data) -> Result<(), String> {
        Self::remove(world, entity);
        let parts = build(world, entity, &style);
        world.entity_mut(entity).insert(Self { style, parts });
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        if let Some(old) = world.entity_mut(entity).take::<Self>() {
            for part in old.parts {
                despawn_recursive(world, part);
            }
        }
    }
}

fn build(world: &mut World, slot: Entity, style: &ShelfStyle) -> Vec<Entity> {
    let mut parts = Vec::new();
    parts.push(
        world
            .spawn((
                Mesh3D::cuboid(
                    Vec3::new(SLOT_SIDE, SLOT_SIDE, SLOT_DEPTH),
                    Color::rgb(style.fill[0], style.fill[1], style.fill[2]),
                )
                .single_sided(),
                Transform::default(),
                ChildOf(slot),
            ))
            .id(),
    );
    let edge = 0.008;
    for (at, size) in [
        (
            Vec3::new(0.0, SLOT_SIDE * 0.5, 0.012),
            Vec3::new(SLOT_SIDE, edge, edge),
        ),
        (
            Vec3::new(0.0, -SLOT_SIDE * 0.5, 0.012),
            Vec3::new(SLOT_SIDE, edge, edge),
        ),
        (
            Vec3::new(SLOT_SIDE * 0.5, 0.0, 0.012),
            Vec3::new(edge, SLOT_SIDE, edge),
        ),
        (
            Vec3::new(-SLOT_SIDE * 0.5, 0.0, 0.012),
            Vec3::new(edge, SLOT_SIDE, edge),
        ),
    ] {
        parts.push(
            world
                .spawn((
                    Mesh3D::cuboid(
                        size,
                        Color::rgb(style.edge[0], style.edge[1], style.edge[2]),
                    )
                    .single_sided(),
                    Transform {
                        translation: at,
                        ..Default::default()
                    },
                    ChildOf(slot),
                ))
                .id(),
        );
    }
    parts
}
