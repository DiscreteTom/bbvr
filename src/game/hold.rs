//! How the player works the room.
//!
//! The room's own place in the play space — where it sits, where it goes back
//! to when it is recentred, and how the frame wears it — is [`super::cube`].
//! This module is the other half: the things that read a hand or a stick and
//! move the room with them.
//!
//! A **squeeze** takes hold of the room and carries it rigidly, wherever the
//! hand is. The two **thumbsticks** turn the room and move it across the
//! player's view, so it can be worked without a hand on it. Both are the
//! headset's; the desktop stand-in reads the mouse and keyboard instead, because
//! a window has no hands — that half lives in [`super::cube`] with the room's
//! own pose.

use draclyn::ecs::prelude::World;
use draclyn::{
    Quat, Vec2, Vec3, XrControllerButton, XrControllerInput, XrHand, XrRuntime, XrTracker,
};

use super::components::{CubePose, Grab};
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

/// How far each hand's thumbstick is pushed: index 0 is the right hand, 1 the
/// left.
pub fn thumbsticks(world: &World) -> [Vec2; 2] {
    let Some(frame) = world
        .get_resource::<XrRuntime>()
        .and_then(|runtime| runtime.frame())
    else {
        return [Vec2::ZERO, Vec2::ZERO];
    };
    let value = |hand: XrHand| {
        frame
            .controller_input
            .get(&XrTracker::Hand(hand))
            .map(|input| input.thumbstick)
            .unwrap_or(Vec2::ZERO)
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

/// Take hold of the cube with the first hand that squeezes, carry it while that
/// hand holds on, and let go when it opens.
///
/// The hold is **remote**: the hand does not have to be on the cube. The cube
/// is drawn, not felt — a hand has nothing to land on — so asking the player to
/// touch it asks them to judge a distance they cannot sense, and a hand that is
/// nearly there looks exactly like one that is. A squeeze is the game's one
/// way to mean "take the cube", and the cube is the only thing it can mean, so
/// a squeeze takes it from wherever the hand is.
pub(crate) fn update_grab(hands: &[Option<HandPose>; 2], squeeze: &[f32; 2], pose: &mut CubePose) {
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

/// Where the player's head is looking, in the play space: the frame the right
/// stick's push is measured in. `None` while there is no tracked head to read,
/// in which case the play space's own axes stand in.
pub(crate) fn head_facing(world: &World) -> Option<Quat> {
    let frame = world.get_resource::<XrRuntime>()?.frame()?;
    frame.head_pose_valid.then_some(frame.head_pose.rotation)
}

/// Work the room with the thumbsticks: the left one turns it, the right one
/// pushes, pulls and slides it.
///
/// The sticks are a second way to work the room, beside the squeeze: a hand
/// that is already holding the room is the control while it holds, so the
/// sticks are read only while no hand has it.
///
/// The turn is about the room's own middle, so the room spins where it stands
/// rather than swinging around the player. The move is along the way the player
/// faces — the head's own level axes — so pushing forward always sends the room
/// away from them and pushing sideways always slides it across their view,
/// whichever way the room itself is turned.
pub(crate) fn update_sticks(
    sticks: &[Vec2; 2],
    facing: Option<Quat>,
    dt: f32,
    pose: &mut CubePose,
) {
    if pose.grab.is_some() || dt <= 0.0 {
        return;
    }

    // The left stick turns the room: push it the way the room's near face
    // should go. Pushing right swings that face to the player's right; pushing
    // up tips it up.
    let turn = sticks[hand_index(XrHand::Left)];
    if let Some(turn) = pushing(turn) {
        pose.rotation = Quat::from_rotation_y(turn.x * STICK_TURN_SPEED * dt)
            * Quat::from_rotation_x(-turn.y * STICK_TURN_SPEED * dt)
            * pose.rotation;
    }

    // The right stick moves the room: forward pushes it away, back pulls it
    // closer, and sideways slides it across the view.
    let push = sticks[hand_index(XrHand::Right)];
    if let Some(push) = pushing(push) {
        let head = facing.unwrap_or(Quat::IDENTITY);
        let forward = level(head * Vec3::NEG_Z);
        let right = level(head * Vec3::X);
        pose.translation += (forward * push.y + right * push.x) * STICK_MOVE_SPEED * dt;
    }
}

/// A stick's push with the dead zone taken out: `None` while it rests near the
/// middle, and the push itself — its size the speed — once it is out.
fn pushing(stick: Vec2) -> Option<Vec2> {
    (stick.length() >= STICK_DEADZONE).then_some(stick)
}

/// A direction flattened to the level: the room is pushed and pulled across the
/// floor, never up into the player's face.
fn level(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or_zero()
}

/// Put the room back in front of the player when the left controller's `Y` goes
/// down.
///
/// The headset's own "I have lost the room, put it back where I can reach it" —
/// the same thing `R` is in the desktop stand-in. The swap and the view toggle
/// each keep one of their two face buttons (`A` / `X` swaps the gun's hand, `B`
/// swaps the view), and `Y` is the one that had nothing of its own. A room a
/// hand is holding is left alone: it walks with the hand and has not gone
/// anywhere (see [`super::cube::recentre_room`]).
pub fn update_reset(world: &mut World) {
    if !reset_pressed(world) {
        return;
    }
    log::info!("the room goes back in front of the player");
    super::cube::recentre_room(world);
}

/// Whether the player asked for the room back this frame: `Y` on the left
/// controller.
fn reset_pressed(world: &World) -> bool {
    let Some(runtime) = world.get_resource::<XrRuntime>() else {
        return false;
    };
    runtime.is_running()
        && runtime.just_pressed(&XrTracker::Hand(XrHand::Left), XrControllerButton::Y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{XrControllerInput, XrFrame, XrSessionState};

    /// A frame in which `button` went down on `hand`, and nothing else.
    fn pressing(hand: XrHand, button: XrControllerButton) -> XrRuntime {
        let mut input = XrControllerInput::default();
        input.buttons.insert(button, true);
        let mut frame = XrFrame::default();
        frame.controller_input.insert(XrTracker::Hand(hand), input);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        runtime
    }

    /// A room the player has left somewhere else in the play space.
    fn room_left_behind() -> CubePose {
        CubePose {
            translation: Vec3::new(0.8, 0.6, 0.3),
            rotation: Quat::from_rotation_y(2.0),
            ..Default::default()
        }
    }

    /// The hold is remote: a squeeze takes the cube from wherever the hand is,
    /// and what it keeps is the offset the hand took it with, so the cube then
    /// follows the hand exactly. The first squeeze wins, and opening the hand
    /// puts it down.
    #[test]
    fn a_squeeze_takes_the_cube_from_wherever_the_hand_is() {
        let mut pose = CubePose::default();
        let far = HandPose {
            translation: pose.translation + Vec3::new(0.1, -0.6, -0.9),
            rotation: Quat::from_rotation_y(0.4),
        };
        let hands = [Some(far), None];

        // Nothing is squeezing: the cube is left alone.
        update_grab(&hands, &[0.0, 0.0], &mut pose);
        assert!(pose.grab.is_none(), "an open hand takes nothing");

        // A squeeze takes it, at a hand's-width distance and further.
        update_grab(&hands, &[1.0, 0.0], &mut pose);
        assert_eq!(
            pose.grab.expect("the squeeze took the cube").hand,
            XrHand::Right
        );

        // Which hand takes it does not depend on where it is: the other hand
        // takes it just the same when it is the one squeezing.
        let mut pose = CubePose::default();
        update_grab(&[None, Some(far)], &[0.0, 1.0], &mut pose);
        assert_eq!(
            pose.grab.expect("the far hand took the cube").hand,
            XrHand::Left
        );

        // Once held, the cube moves with the hand and keeps its hold.
        let held = *pose.grab.as_ref().expect("held");
        let moved = HandPose {
            translation: far.translation + Vec3::new(0.2, 0.0, 0.0),
            rotation: far.rotation * Quat::from_rotation_x(0.5),
        };
        update_grab(&[None, Some(moved)], &[0.0, 1.0], &mut pose);
        assert!(
            (pose.translation - (moved.translation + moved.rotation * held.offset_translation))
                .length()
                < 1e-4,
            "the cube follows the hand that took it"
        );

        // Opening the hand lets go, whatever the cube was doing.
        update_grab(&[None, Some(moved)], &[0.0, 0.0], &mut pose);
        assert!(pose.grab.is_none(), "the open hand let go");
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

    /// The sticks are read per hand, and the hand that is not moving rests in
    /// the middle rather than reading as a push.
    #[test]
    fn the_sticks_are_read_from_the_left_and_right_hands() {
        let left = XrControllerInput {
            thumbstick: Vec2::new(0.2, 0.3),
            ..Default::default()
        };
        let mut frame = XrFrame::default();
        frame
            .controller_input
            .insert(XrTracker::Hand(XrHand::Left), left);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        let mut world = World::new();
        world.insert_resource(runtime);

        let sticks = thumbsticks(&world);

        assert_eq!(sticks[hand_index(XrHand::Left)], Vec2::new(0.2, 0.3));
        assert_eq!(
            sticks[hand_index(XrHand::Right)],
            Vec2::ZERO,
            "a hand with no stick reading is resting"
        );
    }

    /// The left stick turns the room where it stands, pushing the room's near
    /// face the way the stick goes: right swings it right, and up tips it up.
    #[test]
    fn the_left_stick_turns_the_room_where_it_stands() {
        let still = CubePose {
            rotation: Quat::IDENTITY,
            ..Default::default()
        };

        let mut turned = still;
        update_sticks(&[Vec2::ZERO, Vec2::new(1.0, 0.0)], None, 0.1, &mut turned);
        assert_eq!(
            turned.translation, still.translation,
            "a turn spins the room where it stands, it does not move it"
        );
        let near_face = turned.rotation * Vec3::Z;
        assert!(
            near_face.x > 0.05 && near_face.z > 0.9,
            "pushing the stick right swings the near face right: {near_face:?}"
        );

        let mut tipped = still;
        update_sticks(&[Vec2::ZERO, Vec2::new(0.0, 1.0)], None, 0.1, &mut tipped);
        let near_face = tipped.rotation * Vec3::Z;
        assert!(
            near_face.y > 0.05,
            "pushing the stick up tips the room's near face up: {near_face:?}"
        );
    }

    /// The right stick moves the room along the way the player faces: forward
    /// pushes it away, sideways slides it across the view, and turning the head
    /// turns the push with it.
    #[test]
    fn the_right_stick_moves_the_room_along_the_player_s_facing() {
        let still = CubePose::default();

        let mut pushed = still;
        update_sticks(
            &[Vec2::new(0.0, 1.0), Vec2::ZERO],
            Some(Quat::IDENTITY),
            0.5,
            &mut pushed,
        );
        let away = pushed.translation - still.translation;
        assert!(
            away.z < -0.1 && away.x.abs() < 1e-5 && away.y.abs() < 1e-5,
            "pushing forward sends the room away from the player: {away:?}"
        );
        assert_eq!(
            pushed.rotation, still.rotation,
            "a move does not turn the room"
        );

        let mut slid = still;
        update_sticks(
            &[Vec2::new(1.0, 0.0), Vec2::ZERO],
            Some(Quat::IDENTITY),
            0.5,
            &mut slid,
        );
        let across = slid.translation - still.translation;
        assert!(
            across.x > 0.1 && across.z.abs() < 1e-5,
            "pushing right slides the room to the player's right: {across:?}"
        );

        let mut turned_head = still;
        update_sticks(
            &[Vec2::new(0.0, 1.0), Vec2::ZERO],
            Some(Quat::from_rotation_y(core::f32::consts::FRAC_PI_2)),
            0.5,
            &mut turned_head,
        );
        assert!(
            (turned_head.translation - still.translation).x < -0.1,
            "with the head turned a quarter turn, forward is the player's left"
        );
    }

    /// A stick resting near the middle, a frame with no time in it, and a room a
    /// hand is already holding all leave the room exactly where it was.
    #[test]
    fn the_sticks_leave_the_room_alone_when_they_have_nothing_to_say() {
        let still = CubePose::default();
        let resting = [
            Vec2::new(STICK_DEADZONE * 0.5, 0.0),
            Vec2::new(0.0, STICK_DEADZONE * 0.5),
        ];

        let mut resting_pose = still;
        update_sticks(&resting, Some(Quat::IDENTITY), 1.0, &mut resting_pose);
        assert_eq!(resting_pose.translation, still.translation);
        assert_eq!(resting_pose.rotation, still.rotation);

        let mut still_pose = still;
        update_sticks(
            &[Vec2::new(1.0, 1.0), Vec2::new(1.0, 1.0)],
            Some(Quat::IDENTITY),
            0.0,
            &mut still_pose,
        );
        assert_eq!(still_pose.translation, still.translation);
        assert_eq!(still_pose.rotation, still.rotation);

        let mut held = CubePose {
            grab: Some(Grab {
                hand: XrHand::Right,
                offset_translation: Vec3::ZERO,
                offset_rotation: Quat::IDENTITY,
            }),
            ..Default::default()
        };
        update_sticks(
            &[Vec2::new(1.0, 1.0), Vec2::new(1.0, 1.0)],
            Some(Quat::IDENTITY),
            0.5,
            &mut held,
        );
        assert_eq!(
            held.translation, still.translation,
            "a hand that is holding the room is the control"
        );
        assert_eq!(held.rotation, still.rotation);
    }

    /// The left controller's `Y` puts a room the player has lost back in front
    /// of them: the one face button that was spare once the hand swap and the
    /// view toggle each kept one of their pair.
    #[test]
    fn the_left_hand_s_y_button_puts_the_room_back_in_front() {
        let mut world = World::new();
        world.insert_resource(room_left_behind());
        world.insert_resource(pressing(XrHand::Left, XrControllerButton::Y));

        update_reset(&mut world);

        let pose = *world.resource::<CubePose>();
        assert_eq!(
            pose.translation, pose.home,
            "the room is back where it goes"
        );
        assert_eq!(pose.rotation, CubePose::default().rotation);
    }

    /// Nothing else puts the room back: a frame with no press leaves it, the
    /// right hand's `B` is still the view toggle, and a hand holding the room
    /// keeps it.
    #[test]
    fn only_the_left_hand_s_y_button_puts_the_room_back() {
        let left = room_left_behind();

        let mut idle = World::new();
        idle.insert_resource(left);
        idle.insert_resource(XrRuntime::default());
        update_reset(&mut idle);
        assert_eq!(
            idle.resource::<CubePose>().translation,
            left.translation,
            "a frame with no press is nothing to act on"
        );

        let mut other = World::new();
        other.insert_resource(left);
        other.insert_resource(pressing(XrHand::Right, XrControllerButton::B));
        update_reset(&mut other);
        assert_eq!(
            other.resource::<CubePose>().translation,
            left.translation,
            "B is the view toggle, not the room's own button"
        );

        let mut held = World::new();
        held.insert_resource(CubePose {
            grab: Some(Grab {
                hand: XrHand::Right,
                offset_translation: Vec3::ZERO,
                offset_rotation: Quat::IDENTITY,
            }),
            ..left
        });
        held.insert_resource(pressing(XrHand::Left, XrControllerButton::Y));
        update_reset(&mut held);
        assert_eq!(
            held.resource::<CubePose>().translation,
            left.translation,
            "a room in a hand has not gone anywhere"
        );
    }
}
