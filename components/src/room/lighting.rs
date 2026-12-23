//! One environment for the entire play space, including the editor preview.
use super::*;
use draclyn::RenderEnvironment;

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RoomLighting {
    pub sky_top: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub sky_bottom: [f32; 3],
    pub energy: f32,
}

impl Default for RoomLighting {
    fn default() -> Self {
        let environment = RenderEnvironment::default();
        Self {
            sky_top: environment.sky_top.to_rgb_array(),
            sky_horizon: environment.sky_horizon.to_rgb_array(),
            sky_bottom: environment.sky_bottom.to_rgb_array(),
            energy: environment.energy,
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
                EditorField::new("sky_top", "Sky top RGB", Kind::Vector3, true),
                EditorField::new("sky_horizon", "Horizon RGB", Kind::Vector3, true),
                EditorField::new("sky_bottom", "Sky bottom RGB", Kind::Vector3, true),
                EditorField::new("energy", "Ambient energy", Kind::Number, true),
            ],
        )
    }

    fn validate(data: &Self) -> Result<(), String> {
        if !data.energy.is_finite() || data.energy < 0.0 {
            return Err("Ambient energy must be non-negative".into());
        }
        crate::check_color(data.sky_top)?;
        crate::check_color(data.sky_horizon)?;
        crate::check_color(data.sky_bottom)
    }

    fn capture(world: &World, entity: Entity) -> Option<Self> {
        world.get::<Self>(entity).cloned()
    }

    fn apply(world: &mut World, entity: Entity, data: Self) -> Result<(), String> {
        // These colours supply diffuse and specular light even when OpenXR
        // clears the eye buffer to black. The player rig owns the rotation.
        let mut environment = world.get_resource_or_insert_with(RenderEnvironment::default);
        environment.sky_top = data.sky_top.into();
        environment.sky_horizon = data.sky_horizon.into();
        environment.sky_bottom = data.sky_bottom.into();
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
