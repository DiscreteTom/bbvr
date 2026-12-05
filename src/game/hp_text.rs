//! The hit points a block wears on the faces the player can see.
//!
//! A block's number belongs to the container rather than to the player's view: one
//! quad per axis, lifted just off the block's own surface, wearing the cell for
//! that value from the page in [`super::digits`]. A block is a solid cube, so
//! exactly three of its faces can be seen at once --- one per axis, the one
//! facing the player --- and each of those wears the number, so it reads from
//! wherever the cube is turned.
//!
//! A face is left without a number when nothing can read it: when the player is
//! looking along it (a face edge-on to the eye is a line), and when the block
//! next door walls it off. A number floats 1.2 mm off its own block, which is
//! inside the slot two touching blocks leave between them, and nothing can see
//! into a slot that thin.
//!
//! The player turns the container with their own hand, so a number pasted into the
//! block's own frame would end up on its side as soon as the container rolled. Each
//! number is instead rolled about its face's normal until its up is the
//! player's up.
//!
//! # One mesh, every number
//!
//! A number used to be a quad of its own, and a full container wore hundreds of
//! them: every one was a draw of its own, which is most of why a full container cost
//! more than the display's frame (see [`super::blocks`] for the other half, and
//! `perf` for the counts). They all come from **one** page of one texture, so
//! they are one mesh now: each number writes four vertices with the cell it
//! wears baked into them, and the whole container's numbers are one draw.
//!
//! The mesh is rebuilt when something a number depends on changes, and not
//! otherwise. Three things can: the container's own turn, which rolls every number;
//! the slab the player's head is in, which decides which face of a block they
//! can read — and a face only turns when their head crosses the plane through
//! the middle of a cell, not on every step; and the field itself, which decides
//! which blocks are there and what each is worth.

use draclyn::ecs::prelude::{Component, Entity, QueryState, Resource, With, World};
use draclyn::{ChildOf, Color, Mesh3D, MeshVertex, PbrMap, Quat, Transform, Vec2, Vec3};
use glam::Mat3;

use crate::sim::face::Face;
use crate::sim::grid::{cell_at, cell_center, cell_of, Entry, Field};
use crate::sim::tuning::CELL;

use super::components::{Aim, CubePose, Game, Views};
use super::digits::NumberPage;
use super::tuning::*;

/// Marks the one entity the container's numbers are drawn with.
#[derive(Component)]
pub struct Numbers;

/// Every hit-point number in the container, on one page.
#[derive(Resource)]
pub struct HpText {
    page: NumberPage,
    /// What the mesh was last built for: the container's own turn, the slab the
    /// player's head is in, and the field's own version. Nothing else can move a
    /// number, so nothing else needs the mesh rebuilt.
    built_for: Option<(Quat, (i32, i32, i32), u64)>,
}

impl HpText {
    pub fn new() -> Self {
        Self {
            page: NumberPage::build(),
            built_for: None,
        }
    }
}

impl Default for HpText {
    fn default() -> Self {
        Self::new()
    }
}

/// Spawn the container's numbers as one mesh, as a child of the container: it turns with
/// the container and steps aside with it, and it wears no geometry until the first
/// frame reads the field.
pub fn spawn(world: &mut World, container: Entity) -> Entity {
    let page = world.resource::<HpText>().page.page();
    world
        .spawn((
            Numbers,
            Mesh3D::new(Vec::new(), Vec::new(), HP_NUMBER_COLOR)
                .textured(page)
                // The seven-segment page is already antialiased at its authored
                // resolution. Letting a small, often oblique number fall to a
                // coarser mip makes it look soft, so this readout stays on level
                // zero while the floor keeps its full mip chain.
                .sampler(PbrMap::BaseColor, super::digits::texture_sampler())
                // A number is a readout, not a surface: it is drawn on the side
                // it is read from, lit by nothing, and blended where it crosses
                // the container's glass.
                .blended()
                .unlit()
                .single_sided(),
            Transform::default(),
            ChildOf(container),
        ))
        .id()
}

/// The entity the numbers are drawn with, if the view has one.
pub fn mesh(world: &mut World) -> Option<Entity> {
    let mut query = QueryState::<Entity, With<Numbers>>::new(world);
    query.iter(world).next()
}

/// Move every number to the face the player reads it from, roll it up for them,
/// and take away the ones nothing can read --- as one mesh, rebuilt when any of
/// that changes.
pub fn update(world: &mut World) {
    let Some(pose) = world.get_resource::<CubePose>().copied() else {
        return;
    };
    let head = world
        .get_resource::<Aim>()
        .map(|aim| pose.to_local(aim.head))
        .unwrap_or(Vec3::Y);
    let field_version = world
        .get_resource::<Views>()
        .map(|views| views.version)
        .unwrap_or(0);
    // A face turns when the head crosses the plane through the middle of a cell,
    // so that is the slab a rebuild is keyed on --- half a cell over from the
    // cell the head is standing in.
    let slab = cell_at(head - Vec3::splat(CELL * 0.5));
    let signature = (pose.rotation, slab, field_version);
    if world.resource::<HpText>().built_for == Some(signature) {
        return;
    }
    let Some(entity) = mesh(world) else {
        return;
    };

    let (vertices, indices) = build(world, head, pose.rotation);
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.vertices = vertices;
        mesh.indices = indices;
    }
    world.resource_mut::<HpText>().built_for = Some(signature);
}

/// Every number the container wears right now: the vertices and triangles of the one
/// mesh they are drawn with, in the container's own space.
fn build(world: &mut World, head: Vec3, container: Quat) -> (Vec<MeshVertex>, Vec<u32>) {
    // The player's up, taken into the container's own space: every number is rolled
    // about its own face until it wears that as its up, so the container can be
    // turned and the numbers still read the way the player is holding it.
    let player_up = container.inverse() * Vec3::Y;
    let quad = Mesh3D::quad(number_size(world), Color::WHITE);
    let offset = block_size() * 0.5 + HP_NUMBER_LIFT;
    let mut vertices: Vec<MeshVertex> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    {
        let page = &world.resource::<HpText>().page;
        let field = &world.resource::<Game>().0.field;
        for (at, entry) in field.entries().iter().enumerate() {
            let Entry::Block(block) = entry else {
                continue;
            };
            let cell = cell_of(at);
            let center = cell_center(cell.0, cell.1, cell.2);
            let tile = page.tile_uvs(block.hp);
            for face in reading_faces(field, head, cell).into_iter().flatten() {
                let normal = face.normal();
                let rotation = face_rotation(player_up, normal);
                let base = vertices.len() as u32;
                for vertex in &quad.vertices {
                    vertices.push(MeshVertex {
                        // The number stands on the face it is read from, in the
                        // container's own space, and turns with the container.
                        position: {
                            let placed =
                                rotation * Vec3::from(vertex.position) + normal * offset + center;
                            [placed.x, placed.y, placed.z]
                        },
                        normal: {
                            let turned = rotation * Vec3::from(vertex.normal);
                            [turned.x, turned.y, turned.z]
                        },
                        // The cell of the page this number's value is painted
                        // in, baked into the vertices: one mesh cannot ask the
                        // map for a cell per face, so the UVs carry it.
                        uv: [
                            tile[0] + vertex.uv[0] * (tile[2] - tile[0]),
                            tile[1] + vertex.uv[1] * (tile[3] - tile[1]),
                        ],
                        ..*vertex
                    });
                }
                indices.extend(quad.indices.iter().map(|index| index + base));
            }
        }
    }
    (vertices, indices)
}

/// The faces of one block worth wearing a number this frame: the one facing the
/// player on each axis, unless they are looking along it or the block next door
/// walls it off.
fn reading_faces(field: &Field, head: Vec3, cell: (i32, i32, i32)) -> [Option<Face>; 3] {
    let center = cell_center(cell.0, cell.1, cell.2);
    let towards = (head - center).normalize_or(Vec3::Z);
    let mut faces = [None; 3];
    for (axis, slot) in faces.iter_mut().enumerate() {
        let along = towards[axis];
        // Exactly edge-on: the player is looking along the face, so there is
        // no side of it to read a number on.
        if along == 0.0 {
            continue;
        }
        let face = Face::from_axis_sign(axis, if along > 0.0 { 1 } else { -1 });
        if walled_off(field, cell, face) {
            continue;
        }
        *slot = Some(face);
    }
    faces
}

/// Whether the block in the cell just off this face walls it off.
///
/// A number floats 1.2 mm off its own block, and two blocks that touch leave a
/// slot 2.8 mm wide between them: the number is inside it, and a slot that thin
/// is read from nowhere. A device in the next cell is not a wall --- a pickup is
/// a small sphere in the middle of its cell --- so only a block walls a face off.
fn walled_off(field: &Field, cell: (i32, i32, i32), face: Face) -> bool {
    let normal = face.normal();
    matches!(
        field.get(
            cell.0 + normal.x as i32,
            cell.1 + normal.y as i32,
            cell.2 + normal.z as i32,
        ),
        Entry::Block(_)
    )
}

/// How a quad has to sit on a surface whose outward normal is `normal` so that
/// its up is the player's up (`player_up`). Both are read in whichever space the
/// caller works in; the turn itself is the same either way.
///
/// The `+1` a pickup wears is the same problem with the way to the eye for a
/// normal: a quad that has to be rolled so the player can read it.
pub fn face_rotation(player_up: Vec3, normal: Vec3) -> Quat {
    look_along(normal, upright(normal, player_up))
}

/// The way a number's up points on a face looking along `out`: the player's up,
/// laid into the face's own plane.
fn upright(out: Vec3, player_up: Vec3) -> Vec3 {
    let up = player_up - out * player_up.dot(out);
    if up.length_squared() > 1e-6 {
        return up.normalize();
    }
    // The face is flat on to the player's up: looking straight down at a
    // number leaves no up to read it by, so it keeps the container's own.
    let fallback = Vec3::NEG_Z;
    (fallback - out * fallback.dot(out)).normalize_or(Vec3::NEG_Z)
}

/// The rotation that points a quad's face along `out` with its up along `up`.
///
/// Shared with the `+1` a pickup wears, which is the same problem: a quad that
/// has to be rolled so the player can read it.
pub(crate) fn look_along(out: Vec3, up: Vec3) -> Quat {
    Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out))
}

/// How big one number is drawn: as tall as the view asks, and as wide as the
/// page's own cells are, so the ink is never stretched.
fn number_size(world: &World) -> Vec2 {
    let aspect = world.resource::<HpText>().page.aspect();
    Vec2::new(HP_NUMBER_HEIGHT * aspect, HP_NUMBER_HEIGHT)
}

#[cfg(test)]
mod tests;
