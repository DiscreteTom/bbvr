//! One environment for the entire play space, including the editor preview.
use super::*;
use draclyn::RenderEnvironment;

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RoomLighting {
    pub sky: [f32; 3],
    pub energy: f32,
}

impl Default for RoomLighting {
    fn default() -> Self {
        Self {
            sky: [0.0; 3],
            energy: 0.85,
        }
    }
}

impl PrefabComponent for RoomLighting {
    const TYPE_KEY: &'static str = "bbvr::RoomLighting";
    type Data = Self;

    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Room lighting",
            "BBVR/Room",
            vec![
                EditorField::new("sky", "Sky RGB", Kind::Vector3, true),
                EditorField::new("energy", "Ambient energy", Kind::Number, true),
            ],
        )
    }

    fn validate(data: &Self) -> Result<(), String> {
        if !data.energy.is_finite() || data.energy < 0.0 {
            return Err("Ambient energy must be non-negative".into());
        }
        crate::check_color(data.sky)
    }

    fn capture(world: &World, entity: Entity) -> Option<Self> {
        world.get::<Self>(entity).cloned()
    }

    fn apply(world: &mut World, entity: Entity, data: Self) -> Result<(), String> {
        let [r, g, b] = data.sky;
        let sky = Color::rgb(r, g, b);
        let mut environment = world.get_resource_or_insert_with(RenderEnvironment::default);
        environment.sky_top = sky;
        environment.sky_horizon = sky;
        environment.sky_bottom = sky;
        environment.energy = data.energy;
        world.entity_mut(entity).insert(data);
        Ok(())
    }

    fn remove(world: &mut World, entity: Entity) {
        if world.entity_mut(entity).take::<Self>().is_some() {
            let defaults = RenderEnvironment::default();
            let mut environment = world.resource_mut::<RenderEnvironment>();
            environment.sky_top = defaults.sky_top;
            environment.sky_horizon = defaults.sky_horizon;
            environment.sky_bottom = defaults.sky_bottom;
            environment.energy = defaults.energy;
        }
    }
}
