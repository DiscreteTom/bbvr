//! The field's blocks, drawn as one mesh.
//!
//! One block used to be one mesh. A container packed with a thousand blocks
//! needed a thousand draws, two thousand across a headset's two eyes. That cost
//! was unaffordable for a full container: the frame rate halved while the game's
//! own work stayed under a millisecond (see `perf`, which counts the draws).
//! Every block is the same cube of the same size, so the field is one mesh
//! instead: each block writes its own twenty-four vertices into it — placed in
//! the container's own space, coloured by the hit points it has left — and the
//! whole field costs one draw.
//!
//! The mesh is rebuilt when the field changes and only then. A block keeps its
//! place and its colour in the container's own space, so turning or carrying the
//! container, or walking around it, costs nothing here; what costs is a round
//! arriving, a block breaking, or a hit landing on one.
//!
//! A block nothing can see writes nothing at all. A block with all six
//! neighbours filled is walled in by blocks that touch it — the slot between two
//! touching blocks is 2.8 mm of nothing — so not one of its faces is ever in
//! view. In a container that has filled up, that is half of them.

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
    vertices: Vec<MeshVertex>,
    indices: Vec<u32>,
}

impl Cube {
    fn new() -> Self {
        let cube = Mesh3D::cube(block_size(), Color::WHITE);
        Self {
            vertices: cube.vertices,
            indices: cube.indices,
        }
    }
}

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
            if !seen(field, i, j, k) {
                continue;
            }
            let center = cell_center(i, j, k);
            let scale = super::growth::scale_for(world, (i, j, k));
            let color = block_color(block.hp);
            let base = vertices.len() as u32;
            for vertex in &cube.vertices {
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
            indices.extend(cube.indices.iter().map(|index| index + base));
        }
    }
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.vertices = vertices;
        mesh.indices = indices;
    }
}

/// Whether any of this block's faces can be seen from outside the container: it is
/// drawn unless all six of its neighbours are blocks.
///
/// The container's own outer layer is never grown into, so a block at the field's
/// own edge always has the clear layer on one side and is always drawn.
fn seen(field: &Field, i: i32, j: i32, k: i32) -> bool {
    [
        (1, 0, 0),
        (-1, 0, 0),
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
    ]
    .iter()
    .any(|(di, dj, dk)| !matches!(field.get(i + di, j + dj, k + dk), Entry::Block(_)))
}

#[cfg(test)]
mod tests;
