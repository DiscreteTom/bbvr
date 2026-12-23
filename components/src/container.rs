//! One shell shared by the editor and the six physical walls of the game.
use draclyn::ecs::prelude::{ChildOf, Component, Entity, World};
use draclyn::prefab::{ComponentSchema, EditorField, EditorFieldKind as Kind, PrefabComponent};
use draclyn::{despawn_recursive, Color, Mesh3D, Quat, ShaderMaterial3D, Transform, Vec2, Vec3};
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

/// The two ends share a full-length mesh. Only a rib cut by the circle needs both.
#[derive(Component, Clone, Copy)]
struct Rib {
    other: Entity,
    center: Vec3,
    axis: Vec3,
}

impl Rib {
    fn clip(self, world: &mut World, entity: Entity, radius: f32) {
        // Half the chord through the opening at this rib's offset from the centre.
        let half = SIDE * 0.5;
        let gap = (radius * radius - self.center.length_squared())
            .max(0.0)
            .sqrt();
        let length = (half - gap).max(0.0);
        for (end, sign) in [(entity, -1.0), (self.other, 1.0)] {
            let Some(mut pose) = world.get_mut::<Transform>(end) else {
                continue;
            };
            if gap == 0.0 && end == entity {
                pose.translation = self.center;
                pose.scale = Vec3::ONE;
            } else if gap == 0.0 || length == 0.0 {
                pose.scale = Vec3::ZERO;
            } else {
                pose.translation = self.center + self.axis * (sign * (half - length * 0.5));
                pose.scale = Vec3::ONE - self.axis * (1.0 - length / SIDE);
            }
        }
    }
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
        let bars = |at: f32, width: f32, [r, g, b]: [f32; 3]| {
            [(Vec3::X * at, Vec3::Y), (Vec3::Y * at, Vec3::X)].map(|(center, axis)| {
                let size = Vec3::splat(width) + axis * (SIDE - width);
                let mesh = Mesh3D::cuboid(size, Color::rgb(r, g, b)).single_sided();
                (center, axis, mesh)
            })
        };
        let inset = (SIDE - self.bar) * 0.5;
        let frame = [-inset, inset]
            .into_iter()
            .flat_map(|at| bars(at, self.bar, self.frame))
            .map(|(center, _, mesh)| {
                world
                    .spawn((
                        mesh,
                        Transform {
                            translation: center,
                            ..Default::default()
                        },
                        ChildOf(node),
                    ))
                    .id()
            })
            .collect();
        let mut ribs = Vec::new();
        for step in 1..=self.ribs {
            let at = (step as f32 / (self.ribs + 1) as f32 - 0.5) * SIDE;
            for (center, axis, mesh) in bars(at, self.bar * 0.6, self.rib) {
                let other = world
                    .spawn((mesh.clone(), Transform::default(), ChildOf(node)))
                    .id();
                let rib = Rib {
                    other,
                    center,
                    axis,
                };
                ribs.push(
                    world
                        .spawn((mesh, Transform::default(), ChildOf(node), rib))
                        .id(),
                );
            }
        }
        FaceParts { glass, frame, ribs }
    }

    /// Gameplay selects the window from the current shot, independently of the preview.
    pub fn paint(self, world: &mut World, parts: &FaceParts, open: bool) {
        self.paint_portal(world, parts, if open { 1.0 } else { 0.0 });
    }

    /// A fraction of the centre-to-corner distance, shared by glass and ribs.
    pub fn paint_portal(self, world: &mut World, parts: &FaceParts, progress: f32) {
        let radius = progress * std::f32::consts::FRAC_1_SQRT_2;
        let moving = progress > 0.0 && progress < 1.0;
        let rgba = |[r, g, b]: [f32; 3], a| Color::rgba(r, g, b, a);
        let closed = rgba(self.glass, self.opacity);
        let open = rgba(self.window_glass, self.window_opacity);
        let bright = rgba(self.window_frame, 1.0);
        if let Some(mut shader) = world.get_mut::<ShaderMaterial3D>(parts.glass) {
            shader.set_param(0, [if moving { radius } else { 0.0 }, 0.0, 0.0, 0.0]);
            if moving {
                shader.set_param(1, closed.srgb_to_linear().to_rgba_array());
                shader.set_param(2, open.srgb_to_linear().to_rgba_array());
                shader.set_param(3, bright.srgb_to_linear().to_rgba_array());
            }
        }
        if let Some(mut glass) = world.get_mut::<Mesh3D>(parts.glass) {
            glass.color = if moving {
                Color::WHITE
            } else if progress >= 1.0 {
                open
            } else {
                closed
            };
        }
        let frame = rgba(self.frame, 1.0).mix(bright, progress);
        let glow = 0.55 * progress;
        for entity in &parts.frame {
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
                mesh.color = frame;
                mesh.emissive = Color::rgb(frame.r * glow, frame.g * glow, frame.b * glow);
            }
        }
        for &entity in &parts.ribs {
            if let Some(rib) = world.get::<Rib>(entity).copied() {
                rib.clip(world, entity, radius * SIDE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_rib_ends_meet_the_circle_and_stay_anchored_to_the_frame() {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let style = CageStyle::default();
        Cage::apply(&mut world, root, style).unwrap();
        let face = world.get::<Cage>(root).unwrap().faces[0].clone();
        style.paint_portal(&mut world, &face, 0.5);
        let half = SIDE * 0.5;
        let radius = Vec2::splat(half).length() * 0.5;
        for &id in &face.ribs {
            let rib = world.get::<Rib>(id).unwrap();
            for (end, sign) in [(id, -1.0), (rib.other, 1.0)] {
                let pose = world.get::<Transform>(end).unwrap();
                let extent = pose.scale * rib.axis * half * sign;
                let inner = pose.translation - extent;
                let outer = pose.translation + extent;
                assert!((inner.length() - radius).abs() < 1e-6);
                assert!((outer - (rib.center + rib.axis * half * sign)).length() < 1e-6);
            }
        }
        style.paint(&mut world, &face, false);
        for &id in &face.ribs {
            let rib = world.get::<Rib>(id).unwrap();
            let pose = world.get::<Transform>(id).unwrap();
            assert_eq!(pose.translation, rib.center);
            assert_eq!(pose.scale, Vec3::ONE);
            assert_eq!(world.get::<Transform>(rib.other).unwrap().scale, Vec3::ZERO);
        }
    }
}
