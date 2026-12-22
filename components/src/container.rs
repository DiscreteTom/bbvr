//! One shell shared by the editor and the six physical walls of the game.
use draclyn::ecs::prelude::{ChildOf, Component, Entity, World};
use draclyn::prefab::{ComponentSchema, EditorField, EditorFieldKind as Kind, PrefabComponent};
use draclyn::{despawn_recursive, Color, Mesh3D, Quat, Transform, Vec2, Vec3};
use serde::{Deserialize, Serialize};

// The simulation checks both the extent and normal order against its grid.
pub const SIDE: f32 = 0.84;
pub const NORMALS: [Vec3; 6] = [
    Vec3::X,
    Vec3::NEG_X,
    Vec3::Y,
    Vec3::NEG_Y,
    Vec3::Z,
    Vec3::NEG_Z,
];

#[derive(Clone, Debug)]
pub struct FaceParts {
    pub glass: Entity,
    pub frame: Vec<Entity>,
    pub ribs: Vec<Entity>,
}

#[derive(Component)]
pub struct Cage {
    pub style: CageStyle,
    pub faces: [FaceParts; 6],
    nodes: [Entity; 6],
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct CageStyle {
    bar: f32,
    ribs: usize,
    frame: [f32; 3],
    rib: [f32; 3],
    glass: [f32; 3],
    opacity: f32,
    window_frame: [f32; 3],
    window_glass: [f32; 3],
    window_opacity: f32,
    preview_window: usize,
}

impl Default for CageStyle {
    fn default() -> Self {
        Self {
            bar: 0.012,
            ribs: 2,
            frame: [0.31, 0.67, 0.88],
            rib: [0.18, 0.39, 0.58],
            glass: [0.06, 0.17, 0.29],
            opacity: 0.24,
            window_frame: [0.38, 0.96, 1.0],
            window_glass: [0.46, 0.94, 1.0],
            window_opacity: 0.08,
            preview_window: 4,
        }
    }
}

impl PrefabComponent for Cage {
    const TYPE_KEY: &'static str = "bbvr::Cage";
    type Data = CageStyle;
    fn schema() -> ComponentSchema {
        ComponentSchema::new(
            "Container shell",
            "BBVR/Play",
            vec![
                EditorField::new("bar", "Frame width (m)", Kind::Number, true),
                EditorField::new("ribs", "Ribs per axis", Kind::Integer, true),
                EditorField::new("frame", "Frame RGB", Kind::Vector3, true),
                EditorField::new("rib", "Rib RGB", Kind::Vector3, true),
                EditorField::new("glass", "Glass RGB", Kind::Vector3, true),
                EditorField::new("opacity", "Glass opacity", Kind::Number, true),
                EditorField::new("window_frame", "Window frame RGB", Kind::Vector3, true),
                EditorField::new("window_glass", "Window glass RGB", Kind::Vector3, true),
                EditorField::new("window_opacity", "Window opacity", Kind::Number, true),
                EditorField::new("preview_window", "Preview face (0–5)", Kind::Integer, true),
            ],
        )
    }
    fn validate(d: &Self::Data) -> Result<(), String> {
        for rgb in [d.frame, d.rib, d.glass, d.window_frame, d.window_glass] {
            crate::check_color(rgb)?;
        }
        if !(0.0..=1.0).contains(&d.opacity) || !(0.0..=1.0).contains(&d.window_opacity) {
            return Err("Use glass opacity between 0 and 1".into());
        }
        if !(d.bar > 0.0 && d.bar < SIDE * 0.5) || d.ribs > 32 || d.preview_window >= NORMALS.len()
        {
            return Err(
                "Use a positive frame width below half a side, 0–32 ribs and face 0–5".into(),
            );
        }
        Ok(())
    }
    fn capture(world: &World, entity: Entity) -> Option<Self::Data> {
        Some(world.get::<Self>(entity)?.style)
    }
    fn apply(world: &mut World, entity: Entity, style: Self::Data) -> Result<(), String> {
        Self::remove(world, entity);
        let nodes = NORMALS.map(|normal| {
            world
                .spawn((
                    Transform {
                        translation: normal * (SIDE * 0.5),
                        rotation: Quat::from_rotation_arc(Vec3::Z, normal),
                        ..Default::default()
                    },
                    ChildOf(entity),
                ))
                .id()
        });
        let faces = std::array::from_fn(|index| {
            let parts = style.build_face(world, nodes[index]);
            style.paint(world, &parts, index == style.preview_window);
            parts
        });
        world.entity_mut(entity).insert(Self {
            style,
            faces,
            nodes,
        });
        Ok(())
    }
    fn remove(world: &mut World, entity: Entity) {
        if let Some(old) = world.entity_mut(entity).take::<Self>() {
            for node in old.nodes {
                despawn_recursive(world, node);
            }
        }
    }
}

impl CageStyle {
    fn build_face(self, world: &mut World, node: Entity) -> FaceParts {
        let glass = world
            .spawn((
                Mesh3D::quad(Vec2::splat(SIDE), Color::rgb(1., 1., 1.))
                    .blended()
                    .unlit(),
                Transform::default(),
                ChildOf(node),
            ))
            .id();
        let mut bars = |at: f32, width: f32, [r, g, b]: [f32; 3]| {
            [
                (Vec3::X * at, Vec3::new(width, SIDE, width)),
                (Vec3::Y * at, Vec3::new(SIDE, width, width)),
            ]
            .map(|(translation, size)| {
                world
                    .spawn((
                        Mesh3D::cuboid(size, Color::rgb(r, g, b)).single_sided(),
                        Transform {
                            translation,
                            ..Default::default()
                        },
                        ChildOf(node),
                    ))
                    .id()
            })
        };
        let inset = (SIDE - self.bar) * 0.5;
        let frame = [-inset, inset]
            .into_iter()
            .flat_map(|at| bars(at, self.bar, self.frame))
            .collect();
        let ribs = (1..=self.ribs)
            .flat_map(|step| {
                let at = (step as f32 / (self.ribs + 1) as f32 - 0.5) * SIDE;
                bars(at, self.bar * 0.6, self.rib)
            })
            .collect();
        FaceParts { glass, frame, ribs }
    }

    /// Gameplay selects the window from the current shot, independently of the preview.
    pub fn paint(self, world: &mut World, parts: &FaceParts, open: bool) {
        let ([r, g, b], alpha) = if open {
            (self.window_glass, self.window_opacity)
        } else {
            (self.glass, self.opacity)
        };
        if let Some(mut glass) = world.get_mut::<Mesh3D>(parts.glass) {
            glass.color = Color::rgba(r, g, b, alpha);
        }
        let [r, g, b] = if open { self.window_frame } else { self.frame };
        let glow = if open { 0.55 } else { 0.0 };
        for entity in &parts.frame {
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
                mesh.color = Color::rgb(r, g, b);
                mesh.emissive = Color::rgb(r * glow, g * glow, b * glow);
            }
        }
        for entity in &parts.ribs {
            if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
                transform.scale = if open { Vec3::ZERO } else { Vec3::ONE };
            }
        }
    }
}
