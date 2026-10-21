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
use draclyn::{Quat, Vec2, Vec3, XrControllerInput, XrHand, XrRuntime, XrTracker};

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

#[cfg(test)]
mod tests;
