//! The `+1` a ball pickup wears.
//!
//! A block wears its hit points on its own faces; a pickup wears the one thing
//! it does, on the one thing the player is looking for. The marker is painted by
//! the same hand as the numbers — see [`super::digits`].
//!
//! The marker stands on the near side of the pickup, square on to the line of
//! sight: a plane through the middle of the ball would be eaten by the ball's
//! own front, and reading half a `+1` on a sphere is worse than reading none.
//! Standing on the surface, the ball is behind it from every angle, and the
//! marker is still the room's own geometry — a child of the pickup, drawn where
//! the room is — so a block between the player and the pickup hides it exactly
//! as it hides the ball.
//!
//! Like the hit-point numbers, the quad is a child of the thing it belongs to,
//! so it moves with the room and goes when the pickup is collected; only its
//! step out of the ball and its turn to the eye have to be written, because the
//! room is free to turn and the marker is not.

use draclyn::ecs::prelude::{Component, Entity, QueryState, Resource, World};
use draclyn::{ChildOf, Mesh3D, Transform, Vec2, Vec3};

use crate::game::components::{Aim, CubePose};
use crate::game::digits::NumberPage;
use crate::game::hp_text::face_rotation;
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
/// says which side of it the marker has to stand on to be read from where the
/// player is.
pub fn dress(world: &mut World, device: Entity, center: Vec3) {
    let (size, tile) = {
        let text = world.resource::<PickupText>();
        (number_size(&text.page), text.page.plus_one())
    };
    let mut mesh = Mesh3D::quad(size, PICKUP_NUMBER_COLOR)
        .textured(tile)
        .blended()
        // The back of the marker faces into the pickup, and a mirrored marker
        // seen through the ball would be worse than none.
        .single_sided();
    // A marker is a readout rather than a surface: how the room's one light
    // falls on it never changes what it says.
    mesh.unlit = true;
    let label = world
        .spawn((
            mesh,
            Transform {
                // Before the first frame says where the player is, the marker
                // stands on the pickup's own top, off its surface.
                translation: Vec3::Y * (pickup_radius() + PICKUP_NUMBER_LIFT),
                ..Default::default()
            },
            ChildOf(device),
        ))
        .id();
    world.entity_mut(device).insert(PlusOne { label, center });
}

/// Stand every `+1` on the side of its pickup the player is looking from.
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
    // taken back out of both the step onto the ball and the turn to the eye.
    let room = pose.rotation.inverse();
    let reach = pickup_radius() + PICKUP_NUMBER_LIFT;
    for plus in pluses {
        let at = pose.to_world(plus.center);
        // The way from the pickup to the player, in the play space the eye is
        // read in. It is the marker's own normal: square on to the line of
        // sight, and the side of the ball the player can see.
        let out = (head - at).normalize_or(Vec3::NEG_Z);
        if let Some(mut transform) = world.get_mut::<Transform>(plus.label) {
            transform.translation = room * out * reach;
            // Upright for the player who is reading it, with the same fallback
            // the hit-point numbers use when they look along the marker.
            transform.rotation = room * face_rotation(Vec3::Y, out);
        }
    }
}

/// Every pickup wearing a marker.
fn collect(world: &mut World) -> Vec<PlusOne> {
    let mut query = QueryState::<&PlusOne>::new(world);
    query.iter(world).copied().collect()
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
    use draclyn::Quat;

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

    /// The pickup's own middle, in the play space the eye is read in. Every
    /// pickup these tests make stands on the room's origin.
    fn ball_at(world: &World) -> Vec3 {
        world.resource::<CubePose>().to_world(Vec3::ZERO)
    }

    /// Where the marker ends up in the play space, read back off the room's own
    /// pose: the step out of the ball is written in the room's frame, so the
    /// room's turn sits on top of it.
    fn marker_at(world: &World, label: Entity) -> Vec3 {
        let pose = *world.resource::<CubePose>();
        let local = world.get::<Transform>(label).expect("a placed marker");
        ball_at(world) + pose.rotation * local.translation
    }

    /// The way the marker's face is turned, in the play space.
    fn marker_facing(world: &World, label: Entity) -> Quat {
        let pose = *world.resource::<CubePose>();
        let local = world.get::<Transform>(label).expect("a placed marker");
        pose.rotation * local.rotation
    }

    /// The marker stands on the ball, on the player's own side of it: the plane
    /// the text is on touches the pickup's surface rather than passing through
    /// its middle, so the ball is never in front of the text.
    #[test]
    fn the_marker_stands_on_the_side_of_the_ball_the_player_is_on() {
        let (mut world, device) = world_with_pickup();
        let label = label_of(&world, device);
        // The room is turned, so a step written in the wrong space would show.
        world.resource_mut::<CubePose>().rotation =
            Quat::from_rotation_y(1.1) * Quat::from_rotation_x(-0.7);
        let head = Vec3::new(2.0, 1.2, 3.0);
        world.insert_resource(Aim {
            head,
            ..Aim::default()
        });

        update(&mut world);

        let at = ball_at(&world);
        let marker = marker_at(&world, label);
        let to_eye = (head - at).normalize();

        let out = marker - at;
        assert!(
            (out.length() - (pickup_radius() + PICKUP_NUMBER_LIFT)).abs() < 1e-5,
            "the marker stands off the ball's surface, not in the middle of it: {}",
            out.length()
        );
        assert!(
            out.normalize().dot(to_eye) > 0.999,
            "and on the side the player is on: {out:?} against {to_eye:?}"
        );
        assert!(
            marker.distance(head) < at.distance(head),
            "so the marker is nearer the eye than the ball's own middle"
        );
    }

    /// The text is square on to the line of sight: the plane's normal is the
    /// way to the eye, so the player reads it head on from anywhere rather than
    /// at a glancing angle.
    #[test]
    fn the_marker_is_square_on_to_the_line_of_sight() {
        let (mut world, device) = world_with_pickup();
        let label = label_of(&world, device);

        for head in [
            Vec3::new(2.0, 1.2, 3.0),
            Vec3::new(-1.5, 2.4, 0.6),
            Vec3::new(0.0, 0.2, -2.2),
            Vec3::new(3.0, 3.5, -3.0),
        ] {
            world.insert_resource(Aim {
                head,
                ..Aim::default()
            });
            update(&mut world);

            let at = world.resource::<CubePose>().to_world(Vec3::ZERO);
            let to_eye = (head - at).normalize();
            let facing = marker_facing(&world, label);
            assert!(
                (facing * Vec3::Z).dot(to_eye) > 0.9995,
                "the marker faces the eye: face {:?}, to eye {to_eye:?}",
                facing * Vec3::Z
            );
            // The text is upright for the player reading it: its up is the
            // player's own up laid into the plane it is drawn on.
            let up = facing * Vec3::Y;
            let expected = (Vec3::Y - to_eye * Vec3::Y.dot(to_eye)).normalize();
            assert!(
                (up - expected).length() < 1e-4,
                "and it stands up the way the player does: {up:?}"
            );
        }
    }

    /// A player standing directly over the pickup leaves no up to read the
    /// marker by, and it still comes out level rather than degenerate.
    #[test]
    fn a_player_overhead_still_leaves_a_readable_marker() {
        let (mut world, device) = world_with_pickup();
        let label = label_of(&world, device);
        let at = world.resource::<CubePose>().to_world(Vec3::ZERO);
        world.insert_resource(Aim {
            head: at + Vec3::Y * 2.0,
            ..Aim::default()
        });

        update(&mut world);

        let head = world.resource::<Aim>().head;
        let out = (head - at).normalize();
        let marker = marker_at(&world, label);
        assert!(
            (marker - at).normalize().dot(out) > 0.999,
            "the marker stands between the ball and the eye overhead"
        );
        let facing = marker_facing(&world, label);
        assert!(
            (facing * Vec3::Z).dot(out) > 0.999,
            "the marker still faces the eye overhead: {:?}",
            facing * Vec3::Z
        );
        assert!(
            (facing * Vec3::Y).y.abs() < 1e-4,
            "and lies level rather than tipping into nothing"
        );
    }
}
