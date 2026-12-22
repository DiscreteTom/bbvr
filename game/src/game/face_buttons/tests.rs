use super::*;
use draclyn::{XrControllerInput, XrFrame, XrSessionState};

fn button_frame(hand: XrHand, button: &XrControllerButton, held: bool) -> XrRuntime {
    let mut input = XrControllerInput::default();
    input.buttons.insert(button.clone(), held);
    let mut frame = XrFrame::default();
    frame.controller_input.insert(XrTracker::Hand(hand), input);
    let mut runtime = XrRuntime::default();
    runtime.state = XrSessionState::Focused;
    runtime.frame = Some(frame);
    runtime
}

fn set_edge(world: &mut World, hand: XrHand, button: &XrControllerButton, held: bool) {
    let previous = held;
    let mut runtime = button_frame(hand, button, held);
    runtime.prev_controller_input = button_frame(hand, button, previous)
        .frame
        .expect("the fixture has a frame")
        .controller_input;
    world.insert_resource(runtime);
}

fn press(world: &mut World, hand: XrHand, button: &XrControllerButton) {
    let mut runtime = button_frame(hand, button, true);
    runtime.prev_controller_input.clear();
    world.insert_resource(runtime);
}

fn hold(world: &mut World, hand: XrHand, button: &XrControllerButton) {
    set_edge(world, hand, button, true);
}

fn release(world: &mut World, hand: XrHand, button: &XrControllerButton) {
    let mut runtime = button_frame(hand, button, false);
    runtime.prev_controller_input = button_frame(hand, button, true)
        .frame
        .expect("the fixture has a frame")
        .controller_input;
    world.insert_resource(runtime);
}

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(FaceButtons::default());
    world
}

#[test]
fn each_face_button_toggles_the_view_on_a_tap() {
    for (hand, button) in FACE_BUTTONS {
        let mut world = world();
        press(&mut world, hand, &button);
        assert_eq!(
            sample(&mut world, 0.1),
            Actions::default(),
            "{button:?} waits to see whether it becomes a hold"
        );

        release(&mut world, hand, &button);
        assert_eq!(
            sample(&mut world, 1.0 / 60.0),
            Actions {
                toggle_view: true,
                recall: false,
            },
            "tapping {button:?} swaps the view"
        );
    }
}

#[test]
fn each_face_button_recalls_once_when_held() {
    for (hand, button) in FACE_BUTTONS {
        let mut world = world();
        press(&mut world, hand, &button);
        assert!(!sample(&mut world, 0.3).recall, "{button:?} is still a tap");

        hold(&mut world, hand, &button);
        assert_eq!(
            sample(&mut world, 0.31),
            Actions {
                toggle_view: false,
                recall: true,
            },
            "holding {button:?} reaches the recall threshold"
        );

        hold(&mut world, hand, &button);
        assert!(
            !sample(&mut world, 0.5).recall,
            "a continued hold does not recall twice"
        );

        release(&mut world, hand, &button);
        assert_eq!(
            sample(&mut world, 1.0 / 60.0),
            Actions::default(),
            "releasing after a recall does not also swap the view"
        );
    }
}

#[test]
fn a_tap_just_below_the_threshold_still_swaps_the_view() {
    let (hand, button) = (XrHand::Right, XrControllerButton::A);
    let mut world = world();
    press(&mut world, hand, &button);
    sample(&mut world, FACE_BUTTON_HOLD_SECS - 0.01);

    release(&mut world, hand, &button);

    assert!(sample(&mut world, 1.0 / 60.0).toggle_view);
}
