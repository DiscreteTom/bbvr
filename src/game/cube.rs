//! The cube room in the player's hands.
//!
//! The simulation never knows this module exists: it thinks in the cube's own
//! axis-aligned space. Everything here is about where that space is in the play
//! space, and how a hand takes hold of it — the "play with the cube" half of the
//! game's core loop.

use draclyn::ecs::prelude::World;
use draclyn::{
    InputState, KeyCode, MouseButton, Quat, Transform, Vec2, Vec3, XrControllerInput, XrHand,
    XrRuntime, XrTracker,
};

use crate::sim::tuning::CUBE_HALF;

use super::components::{CubePose, Grab, RigRefs};
use super::tuning::*;

/// A hand's pose in the play space.
#[derive(Clone, Copy, Debug)]
pub struct HandPose {
    pub translation: Vec3,
    pub rotation: Quat,
}

/// The grip pose of each hand: index 0 is the right hand, 1 the left.
pub fn grip_poses(world: &World) -> [Option<HandPose>; 2] {
    let Some(frame) = world
        .get_resource::<XrRuntime>()
        .and_then(|runtime| runtime.frame())
    else {
        return [None, None];
    };
    let pose = |hand: XrHand| {
        frame
            .controller_poses
            .get(&XrTracker::Hand(hand))
            .map(|pose| HandPose {
                translation: pose.translation,
                rotation: pose.rotation,
            })
    };
    [pose(XrHand::Right), pose(XrHand::Left)]
}

/// How hard each hand is squeezing: index 0 is the right hand, 1 the left.
pub fn squeezes(world: &World) -> [f32; 2] {
    let Some(frame) = world
        .get_resource::<XrRuntime>()
        .and_then(|runtime| runtime.frame())
    else {
        return [0.0, 0.0];
    };
    let value = |hand: XrHand| {
        frame
            .controller_input
            .get(&XrTracker::Hand(hand))
            .map(|input| input.squeeze)
            .unwrap_or(0.0)
    };
    [value(XrHand::Right), value(XrHand::Left)]
}

/// The index a hand's pose lives at in the arrays above.
pub fn hand_index(hand: XrHand) -> usize {
    match hand {
        XrHand::Right => 0,
        XrHand::Left => 1,
    }
}

/// Whether a hand is close enough to the cube to take hold of it.
fn reaches(hand: Vec3, pose: &CubePose) -> bool {
    pose.to_local(hand).abs().max_element() <= CUBE_HALF + GRAB_MARGIN
}

/// Take hold of the cube with the first hand that squeezes on it, carry it
/// while that hand holds on, and let go when it opens.
fn update_grab(hands: &[Option<HandPose>; 2], squeeze: &[f32; 2], pose: &mut CubePose) {
    let held = XrControllerInput::ANALOG_THRESHOLD;

    match pose.grab {
        Some(grab) => {
            let index = hand_index(grab.hand);
            if squeeze[index] < held || hands[index].is_none() {
                pose.grab = None;
            }
        }
        None => {
            for (index, hand) in [XrHand::Right, XrHand::Left].into_iter().enumerate() {
                let (Some(hand_pose), true) = (hands[index], squeeze[index] >= held) else {
                    continue;
                };
                if !reaches(hand_pose.translation, pose) {
                    continue;
                }
                pose.grab = Some(Grab {
                    hand,
                    offset_translation: hand_pose.rotation.inverse()
                        * (pose.translation - hand_pose.translation),
                    offset_rotation: hand_pose.rotation.inverse() * pose.rotation,
                });
                break;
            }
        }
    }

    let Some(grab) = pose.grab else {
        return;
    };
    let index = hand_index(grab.hand);
    let Some(hand) = hands[index] else {
        return;
    };
    pose.translation = hand.translation + hand.rotation * grab.offset_translation;
    pose.rotation = hand.rotation * grab.offset_rotation;
}

/// The desktop stand-in's own input: how far the mouse dragged with the middle
/// button down this frame, and whether the recentre key was pressed.
fn desktop_input(world: &World) -> (Vec2, bool) {
    match world.get_resource::<InputState>() {
        Some(input) => (
            if input.mouse_buttons.pressed(MouseButton::Middle) {
                input.mouse_motion.delta
            } else {
                Vec2::ZERO
            },
            input.keyboard.just_pressed(KeyCode::KeyR),
        ),
        None => (Vec2::ZERO, false),
    }
}

/// The desktop stand-in: the middle mouse button turns the cube where it
/// stands, and `R` puts it back in front of the player.
fn desktop_pose(drag: Vec2, reset: bool, pose: &mut CubePose) {
    pose.grab = None;
    if drag != Vec2::ZERO {
        // Turning in the play space's own axes, so the same drag always turns
        // the cube the same way whatever it was already doing.
        pose.rotation = Quat::from_rotation_y(-drag.x * DESKTOP_SPIN)
            * Quat::from_rotation_x(-drag.y * DESKTOP_SPIN)
            * pose.rotation;
    }
    if reset {
        recentre(pose);
    }
}

/// Put the room back in front of the player, wherever it had got to.
///
/// The desktop stand-in's `R` key lands here, and so does a headset recentre
/// (see [`super::recenter`]): both mean "I have lost the room, put it back
/// where I can reach it".
pub(crate) fn recentre(pose: &mut CubePose) {
    pose.translation = pose.home;
    pose.rotation = CubePose::default().rotation;
}

/// Put the room back in front of the player after the play space moved, unless
/// a hand is holding it: a held room walks with the hand and never moved.
pub(crate) fn recentre_room(world: &mut World) {
    let mut pose = world.resource_mut::<CubePose>();
    if pose.grab.is_some() {
        return;
    }
    recentre(&mut pose);
}

/// Place the cube for this frame, from whichever hand or input is driving it.
pub fn update(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);
    // Read every input before the cube is borrowed: what the hands are doing
    // and where the cube is are two different resources' worth of state.
    let hands = grip_poses(world);
    let squeeze = squeezes(world);
    let (drag, reset) = desktop_input(world);
    {
        let mut pose = world.resource_mut::<CubePose>();
        if tracked {
            update_grab(&hands, &squeeze, &mut pose);
        } else {
            desktop_pose(drag, reset, &mut pose);
        }
    }
    // The room stays in its own space, at the origin; what moves is the player
    // The play-space rig wears the *inverse* of where the cube is being held, so
    // the room appears in the hand while every block and every ball keeps its
    // place in the cube's own space. Moving the physical world to the cube
    // instead would make every static body's world pose stale and rewrite them
    // all every frame; this is one `Transform`.
    let pose = *world.resource::<CubePose>();
    let (translation, rotation) = pose.rig();
    if let Some(mut transform) = world.get_mut::<Transform>(refs.origin) {
        transform.translation = translation;
        transform.rotation = rotation;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cube_s_own_space_follows_it_around() {
        let pose = CubePose {
            translation: Vec3::new(0.5, 1.2, -0.9),
            rotation: Quat::from_rotation_y(1.1) * Quat::from_rotation_x(0.4),
            ..Default::default()
        };
        for local in [
            Vec3::ZERO,
            Vec3::new(CUBE_HALF, 0.0, 0.0),
            Vec3::new(-0.2, 0.1, 0.3),
        ] {
            let world = pose.to_world(local);
            assert!(
                (pose.to_local(world) - local).length() < 1e-4,
                "{local:?} did not survive the round trip"
            );
        }
    }

    #[test]
    fn a_hand_on_the_cube_can_take_hold_and_a_hand_away_cannot() {
        let pose = CubePose::default();
        assert!(reaches(pose.translation, &pose), "a hand on it reaches");
        assert!(reaches(
            pose.translation + Vec3::X * (CUBE_HALF + GRAB_MARGIN * 0.5),
            &pose
        ));
        assert!(
            !reaches(pose.translation + Vec3::X * 2.0, &pose),
            "a hand across the room does not"
        );
    }

    #[test]
    fn carrying_the_cube_keeps_the_hold_it_was_grabbed_with() {
        let mut pose = CubePose::default();
        let hand = HandPose {
            translation: pose.translation + Vec3::new(0.05, -0.05, 0.05),
            rotation: Quat::from_rotation_y(0.3),
        };
        pose.grab = Some(Grab {
            hand: XrHand::Right,
            offset_translation: hand.rotation.inverse() * (pose.translation - hand.translation),
            offset_rotation: hand.rotation.inverse() * pose.rotation,
        });
        let before = (pose.to_local(Vec3::ZERO), pose.rotation * Vec3::X);

        // The hand turns half a turn: the cube turns with it, keeping the hold.
        let moved = HandPose {
            translation: hand.translation + Vec3::new(0.1, 0.0, 0.0),
            rotation: hand.rotation * Quat::from_rotation_y(core::f32::consts::PI),
        };
        let grab = pose.grab.expect("held");
        pose.translation = moved.translation + moved.rotation * grab.offset_translation;
        pose.rotation = moved.rotation * grab.offset_rotation;

        let after_local = pose.to_local(Vec3::ZERO);
        let after_axis = pose.rotation * Vec3::X;
        assert!(
            (after_local - before.0).length() > 1e-3,
            "the cube moved with the hand"
        );
        assert!(
            (after_axis - before.1).length() > 0.5,
            "and it turned with it"
        );
    }
}
