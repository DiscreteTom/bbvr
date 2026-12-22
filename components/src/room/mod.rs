//! Player-relative scenery shared with the editor. Only the game binds it to XR.
mod circuit;
mod floor;
mod lighting;
pub use lighting::RoomLighting;
mod sky;

use draclyn::ecs::prelude::{Component, Entity, World};
use draclyn::prefab::{ComponentSchema, EditorField, EditorFieldKind as Kind, PrefabComponent};
use draclyn::{
    Color, EmissionShape3D, Mesh3D, ParticleProcessMaterial3D, Particles3D, PrefabRegistry,
    RenderGroup, Vec2, Vec3,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Composition order for the room's two backdrop layers.
///
/// Both sit below [`draclyn::RenderGroup::WORLD`], whose order is zero. The
/// stars are the deepest layer; the floor follows them and is blended so it
/// writes no depth. Game content therefore draws after and over the floor even
/// when a seated player's eye places that content below the floor plane. The
/// eye's opaque black clear supplies the sky behind the stars.
pub const AMBIENCE_SKY_RENDER_ORDER: i32 = -2;
pub const CIRCUIT_FLOOR_RENDER_ORDER: i32 = -1;
pub const CIRCUIT_FLOOR_SIZE: f32 = 50.0;
pub const CIRCUIT_FLOOR_TEXTURE_PX: u32 = 512;
pub const CIRCUIT_FLOOR_TILES_PER_EDGE: usize = 16;
pub const CIRCUIT_FLOOR_FADE_START: f32 = 3.0;
pub const CIRCUIT_FLOOR_FADE_END: f32 = 20.0;
pub const CIRCUIT_FLOOR_FAR_LIGHT: f32 = 0.18;
pub const FLOATING_MOTE_COUNT: usize = 220;
pub const FLOATING_MOTE_LIFETIME: f32 = 8.0;
pub const FLOATING_MOTE_SIZE: f32 = 0.018;
pub const FLOATING_MOTE_AREA: Vec3 = Vec3::new(5.0, 1.8, 5.0);
pub const FLOATING_MOTE_CENTER_Y: f32 = 1.8;
pub const FLOATING_MOTE_VELOCITY_MIN: f32 = 0.025;
pub const FLOATING_MOTE_VELOCITY_MAX: f32 = 0.09;
pub const FLOATING_MOTE_COLOR: Color = Color::rgba(0.52, 0.84, 1.0, 0.82);
pub const FLOATING_MOTE_END_COLOR: Color = Color::rgba(0.26, 0.50, 1.0, 0.0);
pub const STAR_SKY_RADIUS: f32 = 80.0;
pub const STAR_COUNT: usize = 480;
pub const STAR_SIZE_MIN: f32 = 0.045;
pub const STAR_SIZE_MAX: f32 = 0.25;
pub const STAR_DIM: f32 = 0.55;

pub(super) fn register(registry: &mut PrefabRegistry) {
    registry
        .register::<RoomLighting>()
        .register::<CircuitFloor>()
        .register::<StarField>()
        .register::<Motes>();
}

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CircuitFloor {
    pub width: f32,
    pub tiles: usize,
}

impl Default for CircuitFloor {
    fn default() -> Self {
        Self {
            width: CIRCUIT_FLOOR_SIZE,
            tiles: CIRCUIT_FLOOR_TILES_PER_EDGE,
        }
    }
}

impl PrefabComponent for CircuitFloor {
    const TYPE_KEY: &'static str = "bbvr::CircuitFloor";
    type Data = Self;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Circuit floor",
            "BBVR/Room",
            vec![
                EditorField::new("width", "Width (m)", Kind::Number, true),
                EditorField::new("tiles", "Tiles per side", Kind::Integer, true),
            ],
        )
    }
    fn validate(data: &Self) -> Result<(), String> {
        if !data.width.is_finite() || data.width <= 0.0 || !(1..=128).contains(&data.tiles) {
            return Err("Use a positive floor width and 1 to 128 tiles per side".into());
        }
        Ok(())
    }
    fn capture(world: &World, entity: Entity) -> Option<Self> {
        world.get::<Self>(entity).cloned()
    }
    fn apply(world: &mut World, entity: Entity, data: Self) -> Result<(), String> {
        let tile = Arc::new(circuit::texture(CIRCUIT_FLOOR_TEXTURE_PX));
        let mesh = floor::mesh(tile, data.width, data.tiles);
        world.entity_mut(entity).insert((
            data,
            mesh,
            RenderGroup::world(CIRCUIT_FLOOR_RENDER_ORDER),
        ));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        world
            .entity_mut(entity)
            .remove::<(Self, Mesh3D, RenderGroup)>();
    }
}

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct StarField {
    pub count: usize,
    pub radius: f32,
}

impl Default for StarField {
    fn default() -> Self {
        Self {
            count: STAR_COUNT,
            radius: STAR_SKY_RADIUS,
        }
    }
}

impl PrefabComponent for StarField {
    const TYPE_KEY: &'static str = "bbvr::StarField";
    type Data = Self;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Star field",
            "BBVR/Room",
            vec![
                EditorField::new("count", "Stars", Kind::Integer, true),
                EditorField::new("radius", "Radius (m)", Kind::Number, true),
            ],
        )
    }
    fn validate(data: &Self) -> Result<(), String> {
        if !(1..=16384).contains(&data.count) || !data.radius.is_finite() || data.radius <= 0.0 {
            return Err("Use 1 to 16384 stars and a positive radius".into());
        }
        Ok(())
    }
    fn capture(world: &World, entity: Entity) -> Option<Self> {
        world.get::<Self>(entity).cloned()
    }
    fn apply(world: &mut World, entity: Entity, data: Self) -> Result<(), String> {
        let mesh = sky::stars(data.count, data.radius);
        world.entity_mut(entity).insert((
            data,
            mesh,
            RenderGroup::world(AMBIENCE_SKY_RENDER_ORDER),
        ));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        world
            .entity_mut(entity)
            .remove::<(Self, Mesh3D, RenderGroup)>();
    }
}

#[derive(Component, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Motes {
    pub count: usize,
    pub lifetime: f32,
    pub size: f32,
    pub extents: [f32; 3],
}

impl Default for Motes {
    fn default() -> Self {
        Self {
            count: FLOATING_MOTE_COUNT,
            lifetime: FLOATING_MOTE_LIFETIME,
            size: FLOATING_MOTE_SIZE,
            extents: FLOATING_MOTE_AREA.to_array(),
        }
    }
}

impl Motes {
    fn particles(&self) -> Particles3D {
        let material = ParticleProcessMaterial3D {
            direction: Vec3::Y,
            spread_deg: 180.0,
            initial_velocity_min: FLOATING_MOTE_VELOCITY_MIN,
            initial_velocity_max: FLOATING_MOTE_VELOCITY_MAX,
            linear_accel_min: 0.006,
            linear_accel_max: 0.022,
            damping_min: 0.015,
            damping_max: 0.04,
            scale_min: 0.55,
            scale_max: 1.25,
            scale_end_factor: 0.30,
            color: FLOATING_MOTE_COLOR,
            color_end: Some(FLOATING_MOTE_END_COLOR),
            emission_shape: EmissionShape3D::Box,
            emission_box_extents: self.extents.into(),
            emission_shape_offset: Vec3::new(0.0, FLOATING_MOTE_CENTER_Y, 0.0),
            ..Default::default()
        };
        let mut motes = Particles3D::new(self.count)
            .with_lifetime(self.lifetime)
            .with_size(Vec2::splat(self.size))
            .with_material(material)
            .with_seed(0x0BB0_5EED)
            .local_coords();
        motes.randomness_ratio = 1.0;
        motes.lifetime_randomness = 0.62;
        motes
    }
}

impl PrefabComponent for Motes {
    const TYPE_KEY: &'static str = "bbvr::Motes";
    type Data = Self;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Floating motes",
            "BBVR/Room",
            vec![
                EditorField::new("count", "Particles", Kind::Integer, true),
                EditorField::new("lifetime", "Lifetime (s)", Kind::Number, true),
                EditorField::new("size", "Size (m)", Kind::Number, true),
                EditorField::new("extents", "Half extents (m)", Kind::Vector3, true),
            ],
        )
    }
    fn validate(data: &Self) -> Result<(), String> {
        if !(1..=4096).contains(&data.count)
            || data
                .extents
                .iter()
                .chain([&data.size, &data.lifetime])
                .any(|v| !v.is_finite() || *v <= 0.0)
        {
            return Err("Use 1 to 4096 motes with positive lifetime, size and extents".into());
        }
        Ok(())
    }
    fn capture(world: &World, entity: Entity) -> Option<Self> {
        world.get::<Self>(entity).cloned()
    }
    fn apply(world: &mut World, entity: Entity, data: Self) -> Result<(), String> {
        world.entity_mut(entity).insert((data.particles(), data));
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        world.entity_mut(entity).remove::<(Self, Particles3D)>();
    }
}
