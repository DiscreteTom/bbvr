//! Where a device's readout stands: the one piece of geometry every marker on
//! a device shares.
//!
//! A block wears its numbers on its own faces, rolled for the player. A device
//! is a sphere with no face to wear anything on, so what it has to say — a
//! pickup's `+1`, a scrambler's arrows — is written on a flat marker that
//! floats just off the surface. The two devices differ only in the ink; the
//! place the ink goes is the same problem, and it lives here.
//!
//! The marker stands on the near side of the sphere, square on to the line of
//! sight: a plane through the middle of the ball would be eaten by the ball's
//! own front, and reading half a mark on a sphere is worse than reading none.
//! Standing on the surface, the ball is behind it from every angle, and the
//! marker is still the container's own geometry — a child of the device, drawn where
//! the container is — so a block between the player and the device hides it exactly
//! as it hides the sphere.

use draclyn::ecs::prelude::World;
use draclyn::{Quat, Vec3};

use crate::game::components::{Aim, CubePose};
use crate::game::hp_text::face_rotation;

/// The container's idea of where the player is this frame, so every marker on a
/// device can be placed without reading the resources once apiece.
pub struct Facing {
    /// The container's own turn, taken back out of the marker's step and rotation.
    container: Quat,
    /// Where the player's head is, in the play space the eye is read in.
    head: Vec3,
    pose: CubePose,
}

/// Where the player is looking from, or `None` before the container exists.
pub fn facing(world: &World) -> Option<Facing> {
    let pose = world.get_resource::<CubePose>().copied()?;
    // Before the first frame says where the player is, the marker stands on the
    // device's own top.
    let head = world
        .get_resource::<Aim>()
        .map(|aim| aim.head)
        .unwrap_or(Vec3::Y);
    Some(Facing {
        container: pose.rotation.inverse(),
        head,
        pose,
    })
}

impl Facing {
    /// The local transform — translation and rotation in the container's own frame —
    /// that stands a marker `reach` meters off the middle of a device at
    /// `center`, on the side the player is on, square on to the line of sight.
    pub fn place(&self, center: Vec3, reach: f32) -> (Vec3, Quat) {
        let at = self.pose.to_world(center);
        // The way from the device to the player: the marker's own normal,
        // square on to the line of sight and the side of the ball the player
        // can see.
        let out = (self.head - at).normalize_or(Vec3::NEG_Z);
        (
            self.container * out * reach,
            // Upright for the player who is reading it, with the same fallback
            // the hit-point numbers use when they look along the marker.
            self.container * face_rotation(Vec3::Y, out),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::World;

    fn facing_for(rotation: Quat, head: Vec3) -> Facing {
        let mut world = World::new();
        world.insert_resource(CubePose {
            rotation,
            ..CubePose::default()
        });
        world.insert_resource(Aim {
            head,
            ..Aim::default()
        });
        facing(&world).expect("the container is up")
    }

    /// The marker stands on the sphere's surface, on the player's own side of
    /// it: the plane it is on touches the surface rather than passing through
    /// the middle, and the ball is never in front of it.
    #[test]
    fn a_marker_stands_between_the_device_and_the_eye() {
        let rotation = Quat::from_rotation_y(1.1) * Quat::from_rotation_x(-0.7);
        let head = Vec3::new(2.0, 1.2, 3.0);
        let facing = facing_for(rotation, head);
        let reach = 0.021;

        let (translation, _) = facing.place(Vec3::ZERO, reach);
        // Read the placed marker back out of the container's own frame, the way the
        // view will read it.
        let pose = CubePose {
            rotation,
            ..CubePose::default()
        };
        let at = pose.to_world(Vec3::ZERO);
        let placed = at + pose.rotation * translation;
        let out = (head - at).normalize();

        assert!(
            ((placed - at).length() - reach).abs() < 1e-5,
            "the marker stands off the surface, not in the middle of the ball"
        );
        assert!(
            (placed - at).normalize().dot(out) > 0.999,
            "and on the side the player is on"
        );
        assert!(
            placed.distance(head) < at.distance(head),
            "so it is nearer the eye than the device's own middle"
        );
    }

    /// The marker is square on to the line of sight, so it is read head on from
    /// anywhere rather than at a glancing angle.
    #[test]
    fn a_marker_faces_the_eye_from_anywhere() {
        let rotation = Quat::from_rotation_y(0.8) * Quat::from_rotation_z(0.4);
        let pose = CubePose {
            rotation,
            ..CubePose::default()
        };
        let at = pose.to_world(Vec3::ZERO);
        for head in [
            Vec3::new(2.0, 1.2, 3.0),
            Vec3::new(-1.5, 2.4, 0.6),
            Vec3::new(0.0, 0.2, -2.2),
        ] {
            let facing = facing_for(rotation, head);
            let (_, local) = facing.place(Vec3::ZERO, 0.02);
            let out = (head - at).normalize();
            let face = pose.rotation * local * Vec3::Z;
            assert!(
                face.dot(out) > 0.9995,
                "the marker faces the eye: {face:?} against {out:?}"
            );
            let up = pose.rotation * local * Vec3::Y;
            let expected = (Vec3::Y - out * Vec3::Y.dot(out)).normalize();
            assert!(
                (up - expected).length() < 1e-4,
                "and it stands up the way the player does"
            );
        }
    }
}
