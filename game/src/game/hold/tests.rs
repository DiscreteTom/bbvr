//! How the hands and sticks work the container.

use super::*;
use draclyn::{XrControllerInput, XrFrame, XrSessionState};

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

    // Turning the wrist alone neither moves nor turns the container.
    let turned = HandPose {
        translation: hand.translation,
        rotation: hand.rotation * Quat::from_rotation_y(core::f32::consts::PI),
    };
    update_grab(&[Some(turned), None], &[1.0, 0.0], &mut pose);
    assert_eq!(
        pose.translation, before.translation,
        "turning the wrist does not move the container"
    );
    assert_eq!(
        pose.rotation, before.rotation,
        "turning the wrist does not turn the container"
    );

    // Moving the hand does carry the container, and it stays facing the same way.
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

/// A stick turns the container where it stands, pushing the container's near face the
/// way the stick goes: right swings it right, and up tips it up.
#[test]
fn a_stick_turns_the_container_where_it_stands() {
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
        "a turn spins the container where it stands, it does not move it"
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
        "pushing the stick up tips the container's near face up: {near_face:?}"
    );
}

/// Both sticks do the same thing — turn the container — and neither moves it:
/// moving the container is the squeeze's job, not a stick's.
#[test]
fn either_stick_turns_the_container_and_neither_moves_it() {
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
        "the left stick turns the container"
    );
    assert_eq!(
        left.rotation, right.rotation,
        "the right stick turns it exactly the same way"
    );
    assert_eq!(
        left.translation, still.translation,
        "and a turn moves the container nowhere"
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
/// container exactly where it was.
#[test]
fn the_sticks_leave_the_container_alone_when_they_have_nothing_to_say() {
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

/// A held container can still be turned by a stick: the squeeze carries it while
/// the stick turns it, and neither control undoes the other.
#[test]
fn a_stick_turns_the_container_while_a_hand_holds_it() {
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
        "the stick turns the container while the squeeze holds it"
    );
    assert_eq!(
        held.translation, still.translation,
        "and the stick still does not move it"
    );
}

/// The push is read in the player's own frame, not the play space's: with
/// the player turned a quarter turn, an up push must still tip the container the
/// way they see it. Measured in the play space's fixed axes it tips about X,
/// which — with the player turned or the container turned — is a sideways roll.
#[test]
fn a_stick_turns_the_container_in_the_player_s_own_frame() {
    let still = CubePose {
        rotation: Quat::IDENTITY,
        ..Default::default()
    };
    // The player faces the play space's +X, so their own right is +Z.
    let facing = Quat::from_rotation_y(-core::f32::consts::FRAC_PI_2);

    let mut tipped = still;
    update_sticks(&[Vec2::ZERO, Vec2::new(0.0, 1.0)], facing, 0.1, &mut tipped);
    let (axis, angle) = (tipped.rotation * still.rotation.inverse()).to_axis_angle();
    assert!(angle.abs() > 1e-3, "the up push turned the container");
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
