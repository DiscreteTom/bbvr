//! The `+1` a ball pickup wears.
//!
//! A block wears its hit points on its own faces; a pickup wears the one thing
//! it does, on the one thing the player is looking for. The marker is painted by
//! the same hand as the numbers — see [`super::digits`].
//!
//! It is kept level, and it keeps being readable, whatever the room is doing:
//! the marker turns about the vertical to face the player, and never tips off it,
//! so its up is always the world's up and its face is always square on to the
//! player, wherever they are standing and however they have turned the room.
//!
//! Like the hit-point numbers, the quad is a child of the thing it belongs to,
//! so it moves with the room and goes when the pickup is collected; only its
//! roll has to be written, because the room is free to turn and the marker is
//! not.

use draclyn::ecs::prelude::{Component, Entity, QueryState, Resource, World};
use draclyn::{ChildOf, Mesh3D, Quat, Transform, Vec2, Vec3};

use crate::game::components::{Aim, CubePose};
use crate::game::digits::NumberPage;
use crate::game::hp_text::look_along;
use crate::game::tuning::*;

/// Every `+1` in the room, on one page.
#[derive(Resource)]
pub struct PickupText {
    page: NumberPage,
}

impl PickupText {
    pub fn new() -> Self {
        Self {
            page: NumberPage::build(),
        }
    }
}

impl Default for PickupText {
    fn default() -> Self {
        Self::new()
    }
}

/// One pickup's `+1`: the quad, and where the pickup is in the room's own space.
#[derive(Component, Clone, Copy, Debug)]
pub struct PlusOne {
    label: Entity,
    center: Vec3,
}

/// Give a pickup the `+1` it wears.
///
/// `center` is the pickup's place in the room's own space, which is what later
/// says which way the marker has to be turned to be read from where the player
/// is.
pub fn dress(world: &mut World, device: Entity, center: Vec3) {
    let (size, tile) = {
        let text = world.resource::<PickupText>();
        (number_size(&text.page), text.page.plus_one())
    };
    let mut mesh = Mesh3D::quad(size, PICKUP_NUMBER_COLOR)
        .textured(tile)
        .blended()
        // The back of the marker faces down into the pickup, and a mirrored
        // marker seen through the floor of it would be worse than none.
        .single_sided();
    // A marker is a readout rather than a surface: how the room's one light
    // falls on it never changes what it says.
    mesh.unlit = true;
    let label = world
        .spawn((
            mesh,
            Transform {
                translation: Vec3::Y * PICKUP_NUMBER_LIFT,
                ..Default::default()
            },
            ChildOf(device),
        ))
        .id();
    world.entity_mut(device).insert(PlusOne { label, center });
}

/// Keep every `+1` level and facing the player.
pub fn update(world: &mut World) {
    let Some(pose) = world.get_resource::<CubePose>().copied() else {
        return;
    };
    let head = world
        .get_resource::<Aim>()
        .map(|aim| aim.head)
        .unwrap_or(Vec3::Y);
    let pluses = collect(world);
    if pluses.is_empty() {
        return;
    }
    // The room is free to turn; the marker is not, so the room's own turn is
    // taken back out of it.
    let room = pose.rotation.inverse();
    for plus in pluses {
        let at = pose.to_world(plus.center);
        let facing = facing_from(at, head);
        if let Some(mut transform) = world.get_mut::<Transform>(plus.label) {
            transform.rotation = room * facing;
        }
    }
}

/// Every pickup wearing a marker.
fn collect(world: &mut World) -> Vec<PlusOne> {
    let mut query = QueryState::<&PlusOne>::new(world);
    query.iter(world).copied().collect()
}

/// The turn that stands a quad up facing the player: square on to them across
/// the room, and never tipped off the vertical, so its text is always upright
/// and always read the right way round.
///
/// The player exactly above or below it leaves no direction to face, so the
/// marker falls back to the room's own forward.
fn facing_from(at: Vec3, head: Vec3) -> Quat {
    let to_player = head - at;
    let out = (to_player - Vec3::Y * to_player.dot(Vec3::Y)).normalize_or(Vec3::NEG_Z);
    look_along(out, Vec3::Y)
}

/// How big the marker is drawn: as tall as the view asks, and as wide as the
/// page's own cells are, so the marker is never stretched.
fn number_size(page: &NumberPage) -> Vec2 {
    Vec2::new(PICKUP_NUMBER_HEIGHT * page.aspect(), PICKUP_NUMBER_HEIGHT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::Entity;

    /// A room with one pickup in the middle of it, and a player in front.
    fn world_with_pickup() -> (World, Entity) {
        let mut world = World::new();
        world.insert_resource(PickupText::new());
        world.insert_resource(CubePose::default());
        let center = Vec3::ZERO;
        let device = world.spawn(Transform::default()).id();
        dress(&mut world, device, center);
        (world, device)
    }

    fn label_of(world: &World, device: Entity) -> Entity {
        world
            .get::<PlusOne>(device)
            .expect("the pickup wears a marker")
            .label
    }

    #[test]
    fn a_pickup_wears_the_marker_it_gives() {
        let (world, device) = world_with_pickup();
        let label = label_of(&world, device);

        assert_eq!(
            world
                .get::<ChildOf>(label)
                .expect("a child of the pickup")
                .0,
            device,
            "the marker belongs to the pickup"
        );
        assert!(
            world
                .get::<Mesh3D>(label)
                .is_some_and(|mesh| mesh.unlit && mesh.texture.is_some()),
            "a readout, not a surface: unlit, and wearing the +1"
        );
    }

    /// The marker is kept level whatever the room is doing: the room turns, the
    /// marker never tips with it.
    #[test]
    fn the_marker_never_tips_off_the_vertical() {
        let (mut world, device) = world_with_pickup();
        let label = label_of(&world, device);
        let turn = Quat::from_rotation_y(1.1) * Quat::from_rotation_x(-0.7);

        world.resource_mut::<CubePose>().rotation = turn;
        update(&mut world);

        let local = world
            .get::<Transform>(label)
            .expect("a placed marker")
            .rotation;
        let wearing = turn * local;
        let face = wearing * Vec3::Z;
        let up = wearing * Vec3::Y;
        assert!(
            face.y.abs() < 1e-4,
            "the marker faces across the room, never up or down: {face:?}"
        );
        assert!(
            (up - Vec3::Y).length() < 1e-4,
            "and it stands upright however the room is held: {up:?}"
        );
    }

    /// ...and it turns about that vertical to face the player, so the `+1` is
    /// square on to them from wherever they are looking at the room.
    #[test]
    fn the_marker_reads_the_right_way_up_from_where_the_player_is() {
        let (mut world, device) = world_with_pickup();
        let label = label_of(&world, device);
        // The player stands to one side of the pickup, below it.
        let head = Vec3::new(2.0, 1.2, 3.0);
        world.insert_resource(Aim {
            head,
            ..Aim::default()
        });

        update(&mut world);

        // The marker is a child of the room, so the room's own turn sits on top
        // of what `update` wrote.
        let pose = *world.resource::<CubePose>();
        let wearing = pose.rotation
            * world
                .get::<Transform>(label)
                .expect("a placed marker")
                .rotation;
        let face = wearing * Vec3::Z;
        let at = pose.to_world(Vec3::ZERO);
        let to_player = head - at;
        let across = (to_player - Vec3::Y * to_player.dot(Vec3::Y)).normalize();
        assert!(
            face.dot(across) > 0.999,
            "the marker is square on to the player: face {face:?}, across {across:?}"
        );
    }

    /// A player directly above the room leaves no direction to face, and the
    /// marker still comes out upright rather than degenerate.
    #[test]
    fn a_player_overhead_still_leaves_an_upright_marker() {
        let (mut world, device) = world_with_pickup();
        let label = label_of(&world, device);
        let at = world.resource::<CubePose>().to_world(Vec3::ZERO);
        world.insert_resource(Aim {
            head: at + Vec3::Y * 2.0,
            ..Aim::default()
        });

        update(&mut world);

        let pose = *world.resource::<CubePose>();
        let wearing = pose.rotation * world.get::<Transform>(label).expect("a marker").rotation;
        assert!(
            ((wearing * Vec3::Y) - Vec3::Y).length() < 1e-4,
            "the marker stays upright"
        );
        assert!(
            (wearing * Vec3::Z).y.abs() < 1e-4,
            "and still faces across the room"
        );
    }
}
