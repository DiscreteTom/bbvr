//! The hit points a block wears on the faces the player can see.
//!
//! A block's number belongs to the room rather than to the player's view: one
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
//! The player turns the room with their own hand, so a number pasted into the
//! block's own frame would end up on its side as soon as the room rolled. Each
//! number is instead rolled about its face's normal until its up is the
//! player's up.

use draclyn::ecs::prelude::{Component, Entity, QueryState, Resource, World};
use draclyn::{ChildOf, Mesh3D, Quat, Transform, Vec2, Vec3, Visibility};
use glam::Mat3;

use crate::game::components::{Aim, CubePose, Game};
use crate::game::tuning::*;
use crate::sim::face::Face;
use crate::sim::grid::{cell_at, cell_center, Entry, Field};

use super::digits::NumberPage;

/// Every hit-point number in the room, on one page.
#[derive(Resource)]
pub struct HpText {
    page: NumberPage,
    /// The room rotation the numbers were last rolled for: a room nobody is
    /// turning costs nothing to keep upright.
    rolled_for: Option<Quat>,
}

impl HpText {
    pub fn new() -> Self {
        Self {
            page: NumberPage::build(),
            rolled_for: None,
        }
    }
}

impl Default for HpText {
    fn default() -> Self {
        Self::new()
    }
}

/// One block's numbers: the quad it wears on each axis, the cell it stands in
/// and the face each quad is drawn on right now (`None` while it is taken
/// away).
#[derive(Component, Clone, Debug)]
pub struct HpNumber {
    /// One quad per axis, in axis order (x, y, z).
    quads: [Entity; 3],
    /// The cell the block stands in, which says which neighbours could wall a
    /// number off.
    cell: (i32, i32, i32),
    /// The face each quad is on, or `None` while it is not drawn.
    faces: [Option<Face>; 3],
}

/// Give a block the number it wears on each of its axes.
///
/// `center` is the block's centre in the room's own space: the numbers hang off
/// the block itself, and the cell they stand in is what later says whether the
/// block next door walls one of them off.
pub fn dress(world: &mut World, block: Entity, center: Vec3, hp: i32) {
    let room = world
        .get_resource::<CubePose>()
        .copied()
        .unwrap_or_default();
    // The player is who moves now: a number reads up from where their eyes are,
    // so its up is theirs, taken into the cube's own space.
    let player_up = room.rotation.inverse() * Vec3::Y;
    let tile = world.resource::<HpText>().page.tile(hp);
    let size = number_size(world);
    let offset = block_size() * 0.5 + HP_NUMBER_LIFT;

    // Each quad starts on the positive face of its own axis; `update` moves it
    // and takes it away as soon as the frame runs.
    let mut quads: Vec<Entity> = Vec::with_capacity(3);
    for axis in 0..3 {
        let face = Face::from_axis_sign(axis, 1);
        let mut mesh = Mesh3D::quad(size, HP_NUMBER_COLOR)
            .textured(tile.clone())
            .blended()
            // The back of a number is inside its own block, and a mirrored
            // number seen through a gap would be worse than no number at all.
            .single_sided();
        // A number is a readout rather than a surface: how the room's one light
        // happens to fall on it never changes what it says.
        mesh.unlit = true;
        quads.push(
            world
                .spawn((
                    mesh,
                    Transform {
                        // The number is a child of the block, so it only needs
                        // the step out of the block's own surface.
                        translation: face.normal() * offset,
                        rotation: face_rotation(player_up, face.normal()),
                        ..Default::default()
                    },
                    ChildOf(block),
                ))
                .id(),
        );
    }
    world.entity_mut(block).insert(HpNumber {
        quads: quads.try_into().expect("one quad per axis"),
        cell: cell_at(center),
        faces: [Some(Face::PosX), Some(Face::PosY), Some(Face::PosZ)],
    });
}

/// Rewrite a block's numbers, because it took damage.
pub fn renumber(world: &mut World, block: Entity, hp: i32) {
    let Some(number) = world.get::<HpNumber>(block).cloned() else {
        return;
    };
    let tile = world.resource::<HpText>().page.tile(hp);
    for quad in number.quads {
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(quad) {
            mesh.texture = Some(tile.clone());
        }
    }
}

/// Move every number to the face the player reads it from, roll it up for them,
/// and take away the ones nothing can read.
///
/// The roll is written when the player turns the cube and the move when the
/// face changes: a room that is only being carried costs nothing, and neither
/// does a player who is not walking around it.
pub fn update(world: &mut World) {
    let Some(pose) = world.get_resource::<CubePose>().copied() else {
        return;
    };
    let blocks = collect(world);
    if blocks.is_empty() {
        return;
    }
    let head = world
        .get_resource::<Aim>()
        .map(|aim| pose.to_local(aim.head))
        .unwrap_or(Vec3::Y);
    // The cube stands still and the player moves around it, so the eye that
    // decides which face a number is read from, and the up it rolls to, are the
    // player's --- taken into the cube's own space.
    let player_up = pose.rotation.inverse() * Vec3::Y;
    let turned = world.resource::<HpText>().rolled_for != Some(pose.rotation);
    let offset = block_size() * 0.5 + HP_NUMBER_LIFT;

    // Which of a block's faces are worth wearing a number, worked out with the
    // field in hand (the neighbour test) before anything is written.
    let wanted: Vec<[Option<Face>; 3]> = {
        let field = world.get_resource::<Game>().map(|game| &game.0.field);
        blocks
            .iter()
            .map(|(_, number)| reading_faces(field, head, number))
            .collect()
    };

    for ((block, number), faces) in blocks.iter().zip(&wanted) {
        let mut worn = number.faces;
        for axis in 0..3 {
            let face = faces[axis];
            let quad = number.quads[axis];
            let changed = face != number.faces[axis];
            if changed {
                worn[axis] = face;
                show(world, quad, face.is_some());
                if let Some(mut transform) = world.get_mut::<Transform>(quad) {
                    if let Some(face) = face {
                        transform.translation = face.normal() * offset;
                    }
                }
            }
            if let Some(face) = face {
                if turned || changed {
                    if let Some(mut transform) = world.get_mut::<Transform>(quad) {
                        transform.rotation = face_rotation(player_up, face.normal());
                    }
                }
            }
        }
        if worn != number.faces {
            if let Some(mut number) = world.get_mut::<HpNumber>(*block) {
                number.faces = worn;
            }
        }
    }
    world.resource_mut::<HpText>().rolled_for = Some(pose.rotation);
}

/// Every block the view is wearing numbers on.
fn collect(world: &mut World) -> Vec<(Entity, HpNumber)> {
    let mut query = QueryState::<(Entity, &HpNumber)>::new(world);
    query
        .iter(world)
        .map(|(entity, number)| (entity, number.clone()))
        .collect()
}

/// The faces of one block worth wearing a number on this frame: the one facing
/// the player on each axis, unless they are looking along it or the block next
/// door walls it off.
fn reading_faces(field: Option<&Field>, head: Vec3, number: &HpNumber) -> [Option<Face>; 3] {
    let center = cell_center(number.cell.0, number.cell.1, number.cell.2);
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
        if field.is_some_and(|field| walled_off(field, number.cell, face)) {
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

/// Draw a number, or stop drawing it, without letting it outrank the room it is
/// in: a shown number is left to inherit, so hiding the room still hides it.
fn show(world: &mut World, entity: Entity, shown: bool) {
    let hidden = matches!(world.get::<Visibility>(entity), Some(Visibility::Hidden));
    if shown == !hidden {
        return;
    }
    if shown {
        world.entity_mut(entity).remove::<Visibility>();
    } else {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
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
    // number leaves no up to read it by, so it keeps the room's own.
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
