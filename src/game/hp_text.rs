//! The hit points a block wears on its six faces.
//!
//! A block's number belongs to the room rather than to the player's view: one
//! quad per face, lifted just off the block's own surface, wearing the cell for
//! that value from the page in [`super::digits`]. Every face carries the number,
//! so there is always one facing the player, whichever way the room is turned.
//!
//! The player turns the room with their own hand, so a number pasted into the
//! block's own frame would end up on its side as soon as the room rolled. Each
//! face's number is instead rolled about its own normal until its up is the
//! player's up, and only the faces that can actually be seen are drawn: a face
//! on the far side of a block is behind the block itself.

use draclyn::ecs::prelude::{Component, Entity, QueryState, Resource, World};
use draclyn::{ChildOf, Mesh3D, Quat, Transform, Vec2, Vec3, Visibility};
use glam::Mat3;

use crate::game::components::{Aim, CubePose};
use crate::game::tuning::*;
use crate::sim::face::Face;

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

/// One block's six numbers: where the block is in the room's own space, and the
/// quad and outward normal of each of its faces, in [`Face::ALL`] order.
#[derive(Component, Clone, Debug)]
pub struct HpFaces {
    center: Vec3,
    faces: [HpFace; 6],
}

/// One face's number.
#[derive(Clone, Copy, Debug)]
struct HpFace {
    entity: Entity,
    /// The face's outward normal, in the room's own space.
    normal: Vec3,
}

/// Give a block the six numbers it wears, one on each of its faces.
///
/// `center` is the block's centre in the room's own space: the numbers hang off
/// the block itself, and the centre is what later says which of them the player
/// can see.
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

    let mut faces = Vec::with_capacity(Face::ALL.len());
    for face in Face::ALL {
        let normal = face.normal();
        let mut mesh = Mesh3D::quad(size, HP_NUMBER_COLOR)
            .textured(tile.clone())
            .blended()
            // The back of a number is inside its own block, and a mirrored
            // number seen through a gap would be worse than no number at all.
            .single_sided();
        // A number is a readout rather than a surface: how the room's one light
        // happens to fall on it never changes what it says.
        mesh.unlit = true;
        let entity = world
            .spawn((
                mesh,
                Transform {
                    // The number is a child of the block, so it only needs the
                    // step out of the block's own surface.
                    translation: normal * offset,
                    rotation: face_rotation(player_up, normal),
                    ..Default::default()
                },
                ChildOf(block),
            ))
            .id();
        faces.push(HpFace { entity, normal });
    }
    world.entity_mut(block).insert(HpFaces {
        center,
        faces: faces.try_into().expect("one number per face"),
    });
}

/// Rewrite a block's numbers, because it took damage.
pub fn renumber(world: &mut World, block: Entity, hp: i32) {
    let Some(faces) = world.get::<HpFaces>(block).cloned() else {
        return;
    };
    let tile = world.resource::<HpText>().page.tile(hp);
    for face in &faces.faces {
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(face.entity) {
            mesh.texture = Some(tile.clone());
        }
    }
}

/// Roll every number up for the player, and draw only the ones that can be seen.
///
/// A number's own place in its block never changes, so a room that is only
/// being carried costs nothing: the roll is written when the player turns the
/// cube, and whether a face is drawn is decided from where the player's head is.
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
    // decides what can be seen, and the up the numbers roll to, are the
    // player's --- taken into the cube's own space.
    let player_up = pose.rotation.inverse() * Vec3::Y;
    let turned = world.resource::<HpText>().rolled_for != Some(pose.rotation);
    // Every block wears the same six rolls: where a number sits depends on the
    // player's up and on which face it is, and on nothing else.
    let rolls: [Quat; 6] = Face::ALL.map(|face| face_rotation(player_up, face.normal()));

    for faces in &blocks {
        for (slot, face) in faces.faces.iter().enumerate() {
            show(
                world,
                face.entity,
                faces_the_player(head, faces.center, face.normal),
            );
            if !turned {
                continue;
            }
            if let Some(mut transform) = world.get_mut::<Transform>(face.entity) {
                transform.rotation = rolls[slot];
            }
        }
    }
    world.resource_mut::<HpText>().rolled_for = Some(pose.rotation);
}

/// Every block the view is wearing numbers on.
fn collect(world: &mut World) -> Vec<HpFaces> {
    let mut query = QueryState::<&HpFaces>::new(world);
    query.iter(world).cloned().collect()
}

/// How a number has to sit on a face whose outward normal is `normal`, all in
/// the cube's own space, so that its up is the player's up (`player_up`, also in
/// the cube's own space).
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

/// Whether a number on a face could be seen at all.
///
/// A block fills its cell and every one of its faces is flat, so a face that
/// points away from the player is on the far side of the block: nothing can
/// look at it, and drawing it only costs the depth test.
fn faces_the_player(head: Vec3, center: Vec3, normal: Vec3) -> bool {
    (head - center).dot(normal) > 0.0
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

/// How big one number is drawn: as tall as the view asks, and as wide as the
/// page's own cells are, so the ink is never stretched.
fn number_size(world: &World) -> Vec2 {
    let aspect = world.resource::<HpText>().page.aspect();
    Vec2::new(HP_NUMBER_HEIGHT * aspect, HP_NUMBER_HEIGHT)
}

#[cfg(test)]
mod tests;
