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
const CORNER_TO_CORNER: f32 = SIDE * std::f32::consts::SQRT_2;

#[derive(Clone, Debug)]
pub struct FaceParts {
    pub glass: Entity,
    pub frame: Vec<Entity>,
    pub ribs: Vec<Entity>,
}

/// The two ends share a full-length diagonal. Only an opening that cuts the
/// diagonal needs both halves.
#[derive(Component, Clone, Copy)]
struct Rib {
    other: Entity,
    direction: Vec3,
    rotation: Quat,
    half_length: f32,
}

impl Rib {
    fn clip(self, world: &mut World, entity: Entity, radius: f32) {
        let remaining = (self.half_length - radius).max(0.0);
        for (end, sign) in [(entity, -1.0), (self.other, 1.0)] {
            let Some(mut pose) = world.get_mut::<Transform>(end) else {
                continue;
            };
            pose.rotation = self.rotation;
            if radius <= 0.0 && end == entity {
                pose.translation = Vec3::ZERO;
                pose.scale = Vec3::ONE;
            } else if radius <= 0.0 || remaining <= 0.0 {
                pose.scale = Vec3::ZERO;
            } else {
                let half_segment = remaining * 0.5;
                pose.translation = self.direction * (sign * (self.half_length - half_segment));
                pose.scale = Vec3::new(remaining / (self.half_length * 2.0), 1.0, 1.0);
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
                EditorField::new("frame", "Frame RGB", Kind::Vector3, true),
                EditorField::new("rib", "Brace RGB", Kind::Vector3, true),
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
        if !(d.bar > 0.0 && d.bar < SIDE * 0.5) || d.preview_window >= NORMALS.len() {
            return Err("Use a positive frame width below half a side and face 0–5".into());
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
        let brace_width = self.bar * 0.6;
        // Trim by the bar's width so the rotated ends stay inside the square
        // frame instead of poking past the cube's corners.
        let brace_length = CORNER_TO_CORNER - brace_width;
        let mut ribs = Vec::new();
        for rotation in [
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_4),
            Quat::from_rotation_z(-std::f32::consts::FRAC_PI_4),
        ] {
            let mesh = Mesh3D::cuboid(
                Vec3::new(brace_length, brace_width, brace_width),
                Color::rgb(self.rib[0], self.rib[1], self.rib[2]),
            )
            .single_sided();
            let other = world
                .spawn((
                    mesh.clone(),
                    Transform {
                        rotation,
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                    ChildOf(node),
                ))
                .id();
            let rib = Rib {
                other,
                direction: rotation * Vec3::X,
                rotation,
                half_length: brace_length * 0.5,
            };
            ribs.push(
                world
                    .spawn((
                        mesh,
                        Transform {
                            rotation,
                            ..Default::default()
                        },
                        ChildOf(node),
                        rib,
                    ))
                    .id(),
            );
        }
        FaceParts { glass, frame, ribs }
    }

    /// Gameplay selects the window from the current shot, independently of the preview.
    pub fn paint(self, world: &mut World, parts: &FaceParts, open: bool) {
        self.paint_portal(world, parts, if open { 1.0 } else { 0.0 });
    }

    /// A fraction of the centre-to-corner distance, shared by glass and braces.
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
    fn closed_faces_show_two_crossing_diagonals_that_recede_to_the_opening_ring() {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let style = CageStyle::default();
        Cage::apply(&mut world, root, style).unwrap();
        let face = world.get::<Cage>(root).unwrap().faces[0].clone();
        assert_eq!(face.ribs.len(), 2, "a closed face has two braces");
        let directions: Vec<Vec3> = face
            .ribs
            .iter()
            .map(|&entity| world.get::<Transform>(entity).unwrap().rotation * Vec3::X)
            .collect();
        assert!(
            directions[0].dot(directions[1]).abs() < 1e-6,
            "the two braces cross at right angles"
        );
        for direction in &directions {
            assert!(
                (direction.x.abs() - direction.y.abs()).abs() < 1e-6
                    && direction.x.abs() > 0.7
                    && direction.z.abs() < 1e-6,
                "each brace runs corner to corner across its face: {direction:?}"
            );
        }
        for &entity in &face.ribs {
            let pose = world.get::<Transform>(entity).unwrap();
            let mesh = world.get::<Mesh3D>(entity).unwrap();
            for vertex in &mesh.vertices {
                let at =
                    pose.translation + pose.rotation * (pose.scale * Vec3::from(vertex.position));
                assert!(
                    at.x.abs() <= SIDE * 0.5 + 1e-6 && at.y.abs() <= SIDE * 0.5 + 1e-6,
                    "a brace stays inside the square frame: {at:?}"
                );
            }
        }

        style.paint_portal(&mut world, &face, 0.5);
        let radius = CORNER_TO_CORNER * 0.25;
        for &id in &face.ribs {
            let rib = world.get::<Rib>(id).unwrap();
            for (end, sign) in [(id, -1.0), (rib.other, 1.0)] {
                let pose = world.get::<Transform>(end).unwrap();
                let extent = pose.rotation * Vec3::X * (rib.half_length * pose.scale.x);
                let a = pose.translation - extent;
                let b = pose.translation + extent;
                let (inner, outer) = if a.length() < b.length() {
                    (a, b)
                } else {
                    (b, a)
                };
                assert!((inner.length() - radius).abs() < 1e-6);
                assert!((outer - rib.direction * (rib.half_length * sign)).length() < 1e-6);
            }
        }
        style.paint(&mut world, &face, false);
        for &id in &face.ribs {
            let rib = world.get::<Rib>(id).unwrap();
            let pose = world.get::<Transform>(id).unwrap();
            assert_eq!(pose.translation, Vec3::ZERO);
            assert_eq!(pose.scale, Vec3::ONE);
            assert_eq!(world.get::<Transform>(rib.other).unwrap().scale, Vec3::ZERO);
        }
    }
}
