//! How the player works the room.
//!
//! The room's own place in the play space — where it sits, where it goes back
//! to when it is recentred, and how the frame wears it — is [`super::cube`].
//! This module is the other half: the things that read a hand or a stick and
//! move the room with them.
//!
//! A **squeeze** takes hold of the room and moves it with the hand's position,
//! while its rotation can only be changed by the **thumbsticks**. The sticks
//! turn the room where it stands, whether or not a hand is holding it. Moving
//! the room is the squeeze's job alone: it is what a hand that has it does.
//! Both are the headset's; the desktop stand-in reads the mouse and keyboard
//! instead, because a window has no hands — that half lives in
//! [`super::cube`] with the room's own pose.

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

/// Take hold of the cube with the first hand that squeezes, carry it by position
/// while that hand holds on, and let go when it opens.
///
/// The hold is **remote**: the hand does not have to be on the cube. The cube
/// is drawn, not felt — a hand has nothing to land on — so asking the player to
/// touch it asks them to judge a distance they cannot sense, and a hand that is
/// nearly there looks exactly like one that is. A squeeze is the game's one
/// way to mean "take the cube", and the cube is the only thing it can mean, so
/// a squeeze takes it from wherever the hand is. While held, the cube follows
/// the hand's translation but keeps its own rotation: turning the wrist must not
/// compete with the thumbsticks as a way to turn the room.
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
                    offset_translation: pose.translation - hand_pose.translation,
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
    pose.translation = hand.translation + grab.offset_translation;
}

/// Work the room with the thumbsticks: either one turns it, and both turn it
/// the same way.
///
/// The sticks turn the room whether or not a hand is holding it. A held room
/// can therefore be moved and turned at the same time: the squeeze supplies
/// translation, while the sticks supply rotation.
///
/// A stick pushed the way the room's near face should go turns that face that
/// way: pushing right swings it to the player's right, pushing up tips it up.
/// The turn is about the room's own middle, so the room spins where it stands
/// rather than swinging around the player.
///
/// The push is read in the **player's** own level frame — `facing`, the player's
/// yaw with any look up or down dropped — not the play space's fixed axes. The
/// two agree while the player faces the play space's forward, which is where a
/// stick turn used to be measured; turn the player or the room off that axis and
/// a play-space "up" stops being the player's up, so an up push rolls the room
/// sideways instead of tipping it. The room's near face has to go the way the
/// player pushes it however they are standing.
///
/// Nothing here moves the room. A squeeze is what carries it, so the hand that
/// has it is the only thing that translates it.
pub(crate) fn update_sticks(sticks: &[Vec2; 2], facing: Quat, dt: f32, pose: &mut CubePose) {
    if dt <= 0.0 {
        return;
    }

    if let Some(turn) = stick_turn(sticks) {
        let angle = STICK_TURN_SPEED * dt;
        // Yaw is about up, which is the world's up and the player's up alike.
        // The tip is about the player's own right: turning a "fork" out of the
        // player's frame and back — `facing * pitch * facing⁻¹` — keeps an up
        // push tipping the room the way the player sees it.
        let tip = facing * Quat::from_rotation_x(-turn.y * angle) * facing.inverse();
        pose.rotation = Quat::from_rotation_y(turn.x * angle) * tip * pose.rotation;
    }
}

/// The turn the two sticks are asking for between them, with the dead zone
/// taken out: `None` while both rest near the middle, otherwise the push
/// itself, its size the speed. Both sticks mean the same thing, so a push on
/// each adds up — and a full push on both is capped at a full push, so working
/// the sticks together is never faster than the top rate.
fn stick_turn(sticks: &[Vec2; 2]) -> Option<Vec2> {
    let mut turn = Vec2::ZERO;
    for hand in [XrHand::Left, XrHand::Right] {
        if let Some(push) = pushing(sticks[hand_index(hand)]) {
            turn += push;
        }
    }
    let turn = pushing(turn)?;
    Some(if turn.length() > 1.0 {
        turn.normalize()
    } else {
        turn
    })
}

/// A stick's push with the dead zone taken out: `None` while it rests near the
/// middle, and the push itself — its size the speed — once it is out.
fn pushing(stick: Vec2) -> Option<Vec2> {
    (stick.length() >= STICK_DEADZONE).then_some(stick)
}

/// Put the room back in front of the player when the left controller's `Y` goes
/// down.
///
/// The headset's own "I have lost the room, put it back where I can reach it" —
/// the same thing `R` is in the desktop stand-in. The two hands' face buttons
/// are all taken — the right controller's `A` swaps the view and its `B` calls
/// the volley home, and the left controller's `X` swaps the gun's hand — so the
/// room's own button is the left hand's `Y`, the one that had nothing of its
/// own. A room a hand is holding is left alone: it walks with the hand and has
/// not gone anywhere (see [`super::cube::recentre_room`]).
pub fn update_reset(world: &mut World) {
    // Putting the room back is part of playing it: while a panel is the
    // interface the room is held still, and its own button does nothing.
    if !super::flow::playing(world) {
        return;
    }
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
    /// and what it keeps is the position offset the hand took it with, so the
    /// cube then follows the hand's position. The first squeeze wins, and
    /// opening the hand puts it down.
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
            (pose.translation - (moved.translation + held.offset_translation)).length() < 1e-4,
            "the cube follows the position of the hand that took it"
        );

        // Opening the hand lets go, whatever the cube was doing.
        update_grab(&[None, Some(moved)], &[0.0, 0.0], &mut pose);
        assert!(pose.grab.is_none(), "the open hand let go");
    }

    #[test]
    fn carrying_the_cube_ignores_the_hand_s_rotation() {
        let mut pose = CubePose::default();
        let hand = HandPose {
            translation: pose.translation + Vec3::new(0.05, -0.05, 0.05),
            rotation: Quat::from_rotation_y(0.3),
        };
        pose.grab = Some(Grab {
            hand: XrHand::Right,
            offset_translation: pose.translation - hand.translation,
        });
        let before = pose;

        // Turning the wrist alone neither moves nor turns the room.
        let turned = HandPose {
            translation: hand.translation,
            rotation: hand.rotation * Quat::from_rotation_y(core::f32::consts::PI),
        };
        update_grab(&[Some(turned), None], &[1.0, 0.0], &mut pose);
        assert_eq!(
            pose.translation, before.translation,
            "turning the wrist does not move the room"
        );
        assert_eq!(
            pose.rotation, before.rotation,
            "turning the wrist does not turn the room"
        );

        // Moving the hand does carry the room, and it stays facing the same way.
        let moved = HandPose {
            translation: turned.translation + Vec3::new(0.1, 0.0, 0.0),
            rotation: turned.rotation,
        };
        update_grab(&[Some(moved), None], &[1.0, 0.0], &mut pose);
        assert!(
            (pose.translation - (before.translation + Vec3::new(0.1, 0.0, 0.0))).length() < 1e-5,
            "the cube follows the hand's position"
        );
        assert_eq!(
            pose.rotation, before.rotation,
            "and keeps its rotation while it is carried"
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

    /// A stick turns the room where it stands, pushing the room's near face the
    /// way the stick goes: right swings it right, and up tips it up.
    #[test]
    fn a_stick_turns_the_room_where_it_stands() {
        let still = CubePose {
            rotation: Quat::IDENTITY,
            ..Default::default()
        };

        let mut turned = still;
        update_sticks(
            &[Vec2::ZERO, Vec2::new(1.0, 0.0)],
            Quat::IDENTITY,
            0.1,
            &mut turned,
        );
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
        update_sticks(
            &[Vec2::ZERO, Vec2::new(0.0, 1.0)],
            Quat::IDENTITY,
            0.1,
            &mut tipped,
        );
        let near_face = tipped.rotation * Vec3::Z;
        assert!(
            near_face.y > 0.05,
            "pushing the stick up tips the room's near face up: {near_face:?}"
        );
    }

    /// Both sticks do the same thing — turn the room — and neither moves it:
    /// moving the room is the squeeze's job, not a stick's.
    #[test]
    fn either_stick_turns_the_room_and_neither_moves_it() {
        let still = CubePose::default();

        let mut left = still;
        update_sticks(
            &[Vec2::ZERO, Vec2::new(1.0, 0.0)],
            Quat::IDENTITY,
            0.1,
            &mut left,
        );
        let mut right = still;
        update_sticks(
            &[Vec2::new(1.0, 0.0), Vec2::ZERO],
            Quat::IDENTITY,
            0.1,
            &mut right,
        );

        assert!(
            left.rotation != still.rotation,
            "the left stick turns the room"
        );
        assert_eq!(
            left.rotation, right.rotation,
            "the right stick turns it exactly the same way"
        );
        assert_eq!(
            left.translation, still.translation,
            "and a turn moves the room nowhere"
        );
        assert_eq!(right.translation, still.translation);

        // Both sticks doing the same thing add up, but only up to a full push:
        // working them together is never faster than the top rate.
        let mut both = still;
        update_sticks(
            &[Vec2::new(1.0, 0.0), Vec2::new(1.0, 0.0)],
            Quat::IDENTITY,
            0.1,
            &mut both,
        );
        let mut one = still;
        update_sticks(
            &[Vec2::new(1.0, 0.0), Vec2::ZERO],
            Quat::IDENTITY,
            0.1,
            &mut one,
        );
        assert_eq!(
            both.rotation, one.rotation,
            "two full pushes are the same as one"
        );
    }

    /// A stick resting near the middle or a frame with no time in it leaves the
    /// room exactly where it was.
    #[test]
    fn the_sticks_leave_the_room_alone_when_they_have_nothing_to_say() {
        let still = CubePose::default();
        let resting = [
            Vec2::new(STICK_DEADZONE * 0.5, 0.0),
            Vec2::new(0.0, STICK_DEADZONE * 0.5),
        ];

        let mut resting_pose = still;
        update_sticks(&resting, Quat::IDENTITY, 1.0, &mut resting_pose);
        assert_eq!(resting_pose.translation, still.translation);
        assert_eq!(resting_pose.rotation, still.rotation);

        let mut still_pose = still;
        update_sticks(
            &[Vec2::new(1.0, 1.0), Vec2::new(1.0, 1.0)],
            Quat::IDENTITY,
            0.0,
            &mut still_pose,
        );
        assert_eq!(still_pose.translation, still.translation);
        assert_eq!(still_pose.rotation, still.rotation);
    }

    /// A held room can still be turned by a stick: the squeeze carries it while
    /// the stick turns it, and neither control undoes the other.
    #[test]
    fn a_stick_turns_the_room_while_a_hand_holds_it() {
        let still = CubePose {
            translation: Vec3::new(0.2, 1.1, -0.5),
            rotation: Quat::from_rotation_y(0.3),
            grab: Some(Grab {
                hand: XrHand::Right,
                offset_translation: Vec3::ZERO,
            }),
            ..Default::default()
        };
        let mut held = still;

        update_sticks(
            &[Vec2::new(1.0, 0.0), Vec2::ZERO],
            Quat::IDENTITY,
            0.5,
            &mut held,
        );

        assert_ne!(
            held.rotation, still.rotation,
            "the stick turns the room while the squeeze holds it"
        );
        assert_eq!(
            held.translation, still.translation,
            "and the stick still does not move it"
        );
    }

    /// The left controller's `Y` puts a room the player has lost back in front
    /// of them: the one face button that was spare once the hand swap and the
    /// view toggle each kept one of their pair.
    #[test]
    fn the_left_hand_s_y_button_puts_the_room_back_in_front() {
        let mut world = World::new();
        world.insert_resource(crate::game::flow::Run::Playing);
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
        idle.insert_resource(crate::game::flow::Run::Playing);
        idle.insert_resource(left);
        idle.insert_resource(XrRuntime::default());
        update_reset(&mut idle);
        assert_eq!(
            idle.resource::<CubePose>().translation,
            left.translation,
            "a frame with no press is nothing to act on"
        );

        let mut other = World::new();
        other.insert_resource(crate::game::flow::Run::Playing);
        other.insert_resource(left);
        other.insert_resource(pressing(XrHand::Right, XrControllerButton::B));
        update_reset(&mut other);
        assert_eq!(
            other.resource::<CubePose>().translation,
            left.translation,
            "B is the view toggle, not the room's own button"
        );

        let mut held = World::new();
        held.insert_resource(crate::game::flow::Run::Playing);
        held.insert_resource(CubePose {
            grab: Some(Grab {
                hand: XrHand::Right,
                offset_translation: Vec3::ZERO,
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

    /// The room's own button is part of playing the room: while a panel is the
    /// interface the room is held still, so `Y` does nothing.
    #[test]
    fn the_room_s_button_does_nothing_while_a_panel_is_the_interface() {
        for phase in [
            crate::game::flow::Run::Title,
            crate::game::flow::Run::Paused,
            crate::game::flow::Run::Over,
        ] {
            let left = room_left_behind();
            let mut world = World::new();
            world.insert_resource(phase);
            world.insert_resource(left);
            world.insert_resource(pressing(XrHand::Left, XrControllerButton::Y));

            update_reset(&mut world);

            let pose = *world.resource::<CubePose>();
            assert_eq!(
                pose.translation, left.translation,
                "{phase:?}: a room under a panel is not put back"
            );
            assert_eq!(pose.rotation, left.rotation);
        }
    }

    /// The push is read in the player's own frame, not the play space's: with
    /// the player turned a quarter turn, an up push must still tip the room the
    /// way they see it. Measured in the play space's fixed axes it tips about X,
    /// which — with the player turned or the room turned — is a sideways roll.
    #[test]
    fn a_stick_turns_the_room_in_the_player_s_own_frame() {
        let still = CubePose {
            rotation: Quat::IDENTITY,
            ..Default::default()
        };
        // The player faces the play space's +X, so their own right is +Z.
        let facing = Quat::from_rotation_y(-core::f32::consts::FRAC_PI_2);

        let mut tipped = still;
        update_sticks(&[Vec2::ZERO, Vec2::new(0.0, 1.0)], facing, 0.1, &mut tipped);
        let (axis, angle) = (tipped.rotation * still.rotation.inverse()).to_axis_angle();
        assert!(angle.abs() > 1e-3, "the up push turned the room");
        assert!(
            axis.z.abs() > 0.95 && axis.x.abs() < 0.1,
            "an up push tips about the player's right (+Z), not the play space's \
             X: {axis:?}"
        );

        // Yaw still swings the near face to the player's right: about up.
        let mut swung = still;
        update_sticks(&[Vec2::ZERO, Vec2::new(1.0, 0.0)], facing, 0.1, &mut swung);
        let (axis, _) = (swung.rotation * still.rotation.inverse()).to_axis_angle();
        assert!(
            axis.y.abs() > 0.95,
            "a right push still swings about up: {axis:?}"
        );
    }
}
