//! The field's blocks, drawn as one mesh.
//!
//! One block used to be one mesh. A container packed with a thousand blocks
//! needed a thousand draws, two thousand across a headset's two eyes. That cost
//! was unaffordable for a full container: the frame rate halved while the game's
//! own work stayed under a millisecond (see `perf`, which counts the draws).
//! Every block is the same cube of the same size, so the field is one mesh
//! instead: each block writes only its exposed faces into it — placed in the
//! container's own space and coloured by the hit points it has left — and the
//! whole field costs one draw.
//!
//! The mesh is rebuilt when the field changes and only then. A block keeps its
//! place and its colour in the container's own space, so turning or carrying the
//! container, or walking around it, costs nothing here; what costs is a round
//! arriving, a block breaking, or a hit landing on one.
//!
//! A face touching another settled block writes nothing. Blocks fill their
//! cells, so two settled neighbours meet exactly at the cell boundary and the
//! shared face is fully buried. Omitting it saves both the triangle and its
//! depth-test work. Growing blocks keep their facing faces until they meet.

use draclyn::ecs::prelude::{Component, Entity, QueryState, With, World};
use draclyn::{ChildOf, Color, Mesh3D, MeshVertex, Transform};

use crate::sim::grid::{cell_center, cell_of, Entry, Field};

use super::components::{Game, Views};
use super::tuning::{block_color, block_size};

/// Marks the one entity the whole field's blocks are drawn with.
#[derive(Component)]
pub struct Blocks {
    /// The field's own version the mesh was last built for, so a frame that
    /// changed nothing pays nothing here.
    built_for: Option<u64>,
}

/// One block's own geometry, in the block's frame at the origin: what every
/// block in the field copies, moved and coloured.
struct Cube {
    faces: [Face; 6],
}

struct Face {
    vertices: [MeshVertex; 4],
    indices: [u32; 6],
}

impl Cube {
    fn new() -> Self {
        let cube = Mesh3D::cube(block_size(), Color::WHITE);
        let faces = std::array::from_fn(|face| {
            let vertex = face * 4;
            let index = face * 6;
            Face {
                vertices: cube.vertices[vertex..vertex + 4]
                    .try_into()
                    .expect("a cube face has four vertices"),
                indices: std::array::from_fn(|triangle| {
                    cube.indices[index + triangle] - vertex as u32
                }),
            }
        });
        Self { faces }
    }
}

/// Neighbour direction for each face of `Mesh3D::cube`: +Z, -Z, +X, -X, +Y, -Y.
const NEIGHBOURS: [(i32, i32, i32); 6] = [
    (0, 0, 1),
    (0, 0, -1),
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
];

/// Spawn the field's own mesh, and fill it from the field as it stands.
///
/// It is a child of the container, so it turns with the container and steps aside with it
/// when a panel is the interface: the container's root is hidden, and everything
/// under it goes with it.
pub fn spawn(world: &mut World, container: Entity) -> Entity {
    let entity = world
        .spawn((
            Blocks { built_for: None },
            Mesh3D::new(Vec::new(), Vec::new(), Color::WHITE),
            Transform::default(),
            ChildOf(container),
        ))
        .id();
    sync(world);
    entity
}

/// The entity the field is drawn with, if the view has one.
pub fn mesh(world: &mut World) -> Option<Entity> {
    let mut query = QueryState::<Entity, With<Blocks>>::new(world);
    query.iter(world).next()
}

/// Bring the field's mesh up to date with the field, if it is not already: every
/// block that can be seen, in the container's own space, coloured by the hit points
/// it has left.
///
/// The field's own version is what says whether anything has moved on — a round
/// arriving, a block breaking, a hit landing — so a frame that changed nothing
/// rebuilds nothing.
pub fn sync(world: &mut World) {
    let version = world
        .get_resource::<Views>()
        .map(|views| views.version)
        .unwrap_or(0);
    let Some(entity) = mesh(world) else {
        return;
    };
    let growing = super::growth::needs_rebuild(world);
    if world
        .get::<Blocks>(entity)
        .and_then(|blocks| blocks.built_for)
        == Some(version)
        && !growing
    {
        return;
    }
    rebuild(world, entity);
    if let Some(mut blocks) = world.get_mut::<Blocks>(entity) {
        blocks.built_for = Some(version);
    }
    super::growth::rebuilt(world);
}

/// Build the field's mesh from the field, whole.
fn rebuild(world: &mut World, entity: Entity) {
    let cube = Cube::new();
    let mut vertices: Vec<MeshVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    {
        let field = &world.resource::<Game>().0.field;
        for (at, entry) in field.entries().iter().enumerate() {
            let Entry::Block(block) = entry else {
                continue;
            };
            let (i, j, k) = cell_of(at);
            let center = cell_center(i, j, k);
            let scale = super::growth::scale_for(world, (i, j, k));
            let color = block_color(block.hp);
            for (face, (di, dj, dk)) in cube.faces.iter().zip(NEIGHBOURS) {
                if face_is_hidden(world, field, (i, j, k), (di, dj, dk), scale) {
                    continue;
                }
                let base = vertices.len() as u32;
                for vertex in &face.vertices {
                    vertices.push(MeshVertex {
                        position: [
                            vertex.position[0] * scale + center.x,
                            vertex.position[1] * scale + center.y,
                            vertex.position[2] * scale + center.z,
                        ],
                        color: [color.r, color.g, color.b, 1.0],
                        ..*vertex
                    });
                }
                indices.extend(face.indices.iter().map(|index| index + base));
            }
        }
    }
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.vertices = vertices;
        mesh.indices = indices;
    }
}

/// Whether this face is buried by a block that has already closed the gap.
fn face_is_hidden(
    world: &World,
    field: &Field,
    (i, j, k): (i32, i32, i32),
    (di, dj, dk): (i32, i32, i32),
    scale: f32,
) -> bool {
    let neighbour = (i + di, j + dj, k + dk);
    matches!(
        field.get(neighbour.0, neighbour.1, neighbour.2),
        Entry::Block(_)
    ) && scale >= 0.999
        && super::growth::scale_for(world, neighbour) >= 0.999
}

#[cfg(test)]
mod tests;
