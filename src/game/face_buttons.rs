//! The four face buttons, as one control surface.
//!
//! A tap of `A`, `B`, `X` or `Y` swaps between VR and AR passthrough. Holding
//! any of them calls the volley home. A long press is consumed by the recall,
//! so releasing it does not also swap the view.
//!
//! The distinction is made here rather than in [`super::ar`] or
//! [`super::recall`] so every face button follows one definition of a tap and
//! one definition of a hold.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{XrControllerButton, XrHand, XrRuntime, XrTracker};

use super::tuning::FACE_BUTTON_HOLD_SECS;

const FACE_BUTTONS: [(XrHand, XrControllerButton); 4] = [
    (XrHand::Right, XrControllerButton::A),
    (XrHand::Right, XrControllerButton::B),
    (XrHand::Left, XrControllerButton::X),
    (XrHand::Left, XrControllerButton::Y),
];

/// What the face buttons asked for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Actions {
    /// A face button was tapped.
    pub toggle_view: bool,
    /// A face button reached the hold threshold.
    pub recall: bool,
}

/// How long each face button has been held this press.
#[derive(Clone, Copy, Debug, Default)]
struct Press {
    secs: f32,
    recalled: bool,
}

/// The state that separates a tap from a hold.
#[derive(Resource, Debug, Default)]
pub struct FaceButtons {
    presses: [Press; FACE_BUTTONS.len()],
}

impl FaceButtons {
    fn clear(&mut self) {
        self.presses = [Press::default(); FACE_BUTTONS.len()];
    }
}

/// Read this frame's face-button edges and return their actions.
///
/// A tap is recognized on release, when it is known that the press did not
/// become a hold. A hold fires at the threshold, before release, so recall does
/// not wait for the player to let go.
pub fn sample(world: &mut World, dt: f32) -> Actions {
    let Some(runtime) = world.get_resource::<XrRuntime>() else {
        reset(world);
        return Actions::default();
    };
    if !runtime.is_running() {
        reset(world);
        return Actions::default();
    }
    let Some(frame) = runtime.frame() else {
        reset(world);
        return Actions::default();
    };

    let edges: [(bool, bool, bool); FACE_BUTTONS.len()] = std::array::from_fn(|index| {
        let (hand, button) = &FACE_BUTTONS[index];
        let tracker = XrTracker::Hand(*hand);
        let current = frame
            .controller_input
            .get(&tracker)
            .is_some_and(|input| input.button(button.clone()));
        let just_pressed = runtime.just_pressed(&tracker, button.clone());
        let just_released = runtime.just_released(&tracker, button.clone());
        (current, just_pressed, just_released)
    });

    let mut actions = Actions::default();
    let dt = dt.max(0.0);
    let mut buttons = world.get_resource_or_insert_with(FaceButtons::default);
    for (index, (current, just_pressed, just_released)) in edges.into_iter().enumerate() {
        let press = &mut buttons.presses[index];

        if !current {
            if just_released && !press.recalled {
                actions.toggle_view = true;
            }
            *press = Press::default();
            continue;
        }
        if just_pressed {
            *press = Press::default();
        }
        press.secs += dt;
        if !press.recalled && press.secs >= FACE_BUTTON_HOLD_SECS {
            press.recalled = true;
            actions.recall = true;
        }
    }
    actions
}

fn reset(world: &mut World) {
    if let Some(mut buttons) = world.get_resource_mut::<FaceButtons>() {
        buttons.clear();
    }
}

#[cfg(test)]
mod tests;
