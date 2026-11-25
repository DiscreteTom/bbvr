//! BBVR's XR controller action map.
//!
//! The engine publishes each physical controller input separately. The game's
//! map decides which of them mean "fire"; Steam Frame's LB/RB are bound beside
//! the same hand's LT/RT without collapsing the raw inputs.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{XrBinding, XrHand, XrInput, XrInputMap, XrRuntime};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Action {
    Fire,
}

/// The game's logical XR actions and their physical bindings.
#[derive(Resource)]
pub struct XrActions(XrInputMap<Action>);

impl Default for XrActions {
    fn default() -> Self {
        let mut map = XrInputMap::default();
        for hand in [XrHand::Left, XrHand::Right] {
            for input in [XrInput::Trigger, XrInput::Bumper] {
                map.action_add_event(Action::Fire, XrBinding::new(hand, input));
            }
        }
        Self(map)
    }
}

impl XrActions {
    pub fn fire_just_pressed(&self, runtime: &XrRuntime, hand: XrHand) -> bool {
        self.0.action_just_pressed_on(runtime, hand, &Action::Fire)
    }
}

pub fn fire_just_pressed(world: &World, hand: XrHand) -> bool {
    let Some(runtime) = world.get_resource::<XrRuntime>() else {
        return false;
    };
    world
        .get_resource::<XrActions>()
        .is_some_and(|actions| actions.fire_just_pressed(runtime, hand))
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{XrControllerButton, XrControllerInput, XrFrame, XrSessionState, XrTracker};

    fn runtime(hand: XrHand, input: XrControllerInput) -> XrRuntime {
        let mut frame = XrFrame::default();
        frame.controller_input.insert(XrTracker::Hand(hand), input);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        runtime
    }

    #[test]
    fn either_switch_on_a_hand_fires_that_hand() {
        let actions = XrActions::default();
        let mut trigger = XrControllerInput::default();
        trigger.trigger = 1.0;
        let mut bumper = XrControllerInput::default();
        bumper.buttons.insert(XrControllerButton::Bumper, true);

        for hand in [XrHand::Left, XrHand::Right] {
            assert!(actions.fire_just_pressed(&runtime(hand, trigger.clone()), hand));
            assert!(actions.fire_just_pressed(&runtime(hand, bumper.clone()), hand));
        }
    }

    #[test]
    fn a_hands_bumper_does_not_act_as_the_other_hands_trigger() {
        let actions = XrActions::default();
        let mut bumper = XrControllerInput::default();
        bumper.buttons.insert(XrControllerButton::Bumper, true);
        let runtime = runtime(XrHand::Left, bumper);

        assert!(actions.fire_just_pressed(&runtime, XrHand::Left));
        assert!(
            !actions.fire_just_pressed(&runtime, XrHand::Right),
            "the map keeps LB and RB on their own hands"
        );
    }
}
