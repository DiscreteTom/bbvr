//! The destructible title is one authored object with independent block children.
use super::*;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TitleStyle {
    gap: f32,
    color: [f32; 3],
}

impl Default for TitleStyle {
    fn default() -> Self {
        Self {
            gap: 0.006,
            color: [1.0; 3],
        }
    }
}

#[derive(Component)]
pub struct Title {
    style: TitleStyle,
    pub blocks: Vec<Entity>,
}

impl PrefabComponent for Title {
    const TYPE_KEY: &'static str = "bbvr::Title";
    type Data = TitleStyle;

    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Block title",
            "BBVR/Menu",
            vec![
                EditorField::new("gap", "Gap (m)", Kind::Number, true),
                EditorField::new("color", "Block RGB", Kind::Vector3, true),
            ],
        )
    }

    fn validate(data: &TitleStyle) -> Result<(), String> {
        if !data.gap.is_finite() || data.gap < 0.0 {
            return Err("Use a non-negative block gap".into());
        }
        check_color(data.color)
    }

    fn capture(world: &World, entity: Entity) -> Option<TitleStyle> {
        Some(world.get::<Self>(entity)?.style.clone())
    }

    fn apply(world: &mut World, entity: Entity, data: TitleStyle) -> Result<(), String> {
        Self::remove(world, entity);
        let [r, g, b] = data.color;
        let color = Color::rgb(r, g, b);
        const LETTERS: [[&str; 7]; 4] = [
            [
                "11110", "10001", "10001", "11110", "10001", "10001", "11110",
            ],
            [
                "11110", "10001", "10001", "11110", "10001", "10001", "11110",
            ],
            [
                "10001", "10001", "10001", "10001", "01010", "01010", "00100",
            ],
            [
                "11110", "10001", "10001", "11110", "10100", "10010", "10001",
            ],
        ];
        let step = BUTTON_SIDE + data.gap;
        let letter_width = 5.0 * step;
        let gap = step * 0.75;
        let total_width = 4.0 * letter_width + 3.0 * gap;
        let mut blocks = Vec::new();
        for (letter_index, letter) in LETTERS.iter().enumerate() {
            let left = -total_width * 0.5 + letter_index as f32 * (letter_width + gap);
            for (row, line) in letter.iter().enumerate() {
                for (column, ink) in line.chars().enumerate() {
                    if ink != '1' {
                        continue;
                    }
                    let base = Vec3::new(
                        left + (column as f32 + 0.5) * step,
                        (3 - row as i32) as f32 * step,
                        0.0,
                    );
                    let entity = world
                        .spawn((
                            Mesh3D::cube(BUTTON_SIDE, color).single_sided(),
                            Transform {
                                translation: base,
                                ..Default::default()
                            },
                            ChildOf(entity),
                        ))
                        .id();
                    blocks.push(entity);
                }
            }
        }

        world.entity_mut(entity).insert(Title {
            style: data,
            blocks,
        });
        Ok(())
    }

    fn remove(world: &mut World, entity: Entity) {
        if let Some(title) = world.entity_mut(entity).take::<Self>() {
            for block in title.blocks {
                despawn_recursive(world, block);
            }
        }
    }
}
