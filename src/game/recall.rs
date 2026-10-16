//! Calling the volley home: the button that gets a round moving again.
//!
//! A shot is meant to play itself out. A ball that has stopped reaching anything
//! is nudged by the room, and a ball trapped in the material grinds its way out
//! of it, so a round ends on its own however badly it was aimed. This is the
//! player's answer to the round that does not: `B` calls every ball still out
//! home at once — the ones in the air and the ones the magazine has not fired
//! yet, because the volley it calls home is the whole of it — and the round then
//! ends the way any round does, when the last ball is caught.
//!
//! A ball called home flies the last leg every ball flies, because it is the
//! same flight: it leaves the room still going the way it was, is bent onto the
//! run at the gun, and reaches the player's own hand however the room is being
//! worked (see [`super::rules`]). The one thing it does not do is find the
//! window on the way out, so it is a call home rather than a shot: as if the ball
//! had found its way out of the room, at the player's say-so.
//!
//! It costs the round. The field grows at the end of it like any other, so the
//! button is the way out of a round that has stopped paying, not a free one.

use draclyn::ecs::prelude::World;
use draclyn::{InputState, KeyCode, XrControllerButton, XrHand, XrRuntime, XrTracker};

use crate::game::components::Game;

/// The button that calls the volley home, and the hand it is on.
const HAND: XrHand = XrHand::Right;
const BUTTON: XrControllerButton = XrControllerButton::B;

/// Call the volley home when the player asks for it.
///
/// A run the player is not playing is not theirs to change: the pause holds the
/// volley exactly where it is, and the title and the end of a run have no volley
/// at all, so the button does nothing there. The rules are the ones that know
/// whether a volley is out, so they are the ones that answer for it.
pub fn update(world: &mut World) {
    if !super::flow::playing(world) || !recall_pressed(world) {
        return;
    }
    if world.resource_mut::<Game>().0.recall() {
        log::info!("the player called the volley home");
    }
}

/// Whether the player asked for the volley this frame: `B` on the right
/// controller, or `C` in the desktop preview.
///
/// The keyboard is read whichever platform is driving, so the desktop preview
/// can call a volley home while a headset is mirroring it.
fn recall_pressed(world: &World) -> bool {
    if let Some(runtime) = world.get_resource::<XrRuntime>() {
        if runtime.is_running() {
            return runtime.just_pressed(&XrTracker::Hand(HAND), BUTTON);
        }
    }
    world
        .get_resource::<InputState>()
        .is_some_and(|input| input.keyboard.just_pressed(KeyCode::KeyC))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::flow;
    use crate::sim::{Sim, State};
    use draclyn::ecs::prelude::World as EcsWorld;
    use draclyn::{Vec3, XrControllerInput, XrFrame, XrSessionState};

    /// A world playing a run, with a volley in it and the gun out in front of
    /// the -Z face.
    fn playing_world() -> EcsWorld {
        let mut world = EcsWorld::new();
        let mut sim = Sim::new(3);
        let muzzle = Vec3::new(0.0, 0.0, -crate::sim::tuning::CUBE_HALF - 0.4);
        assert!(sim.fire(muzzle, Vec3::Z), "the volley armed");
        // The ball the rules hand out on the frame of the shot, so there is
        // something in the air for the button to call home.
        sim.update(1.0 / 60.0, &[]);
        world.insert_resource(Game(sim));
        world.insert_resource(flow::Run::Playing);
        world
    }

    /// A running session in which `button` went down on `hand` this frame.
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

    /// The preview's own recall key, down this frame.
    fn pressing_c() -> InputState {
        let mut input = InputState::default();
        input.keyboard.press(KeyCode::KeyC);
        input
    }

    /// `B` calls the whole volley home, on the frame it is pressed: every ball
    /// is on its way to the gun before the rules are stepped again.
    #[test]
    fn the_face_button_calls_the_volley_home() {
        let mut world = playing_world();
        world.insert_resource(pressing(HAND, BUTTON));

        update(&mut world);

        let sim = &world.resource::<Game>().0;
        assert_eq!(
            sim.state,
            State::Resolving,
            "the round is still the one out"
        );
        assert_eq!(sim.pending, 0, "and the rest of the magazine is not fired");
        assert!(
            !sim.balls.is_empty(),
            "the balls that were out are still out"
        );
        assert!(
            sim.balls
                .iter()
                .all(|ball| ball.phase == crate::sim::Phase::Home),
            "and every one of them is on its way home: {:?}",
            sim.balls
        );
        assert!(
            sim.events
                .iter()
                .any(|event| matches!(event, crate::sim::Event::Recalled)),
            "the moment is reported, so the view can answer it"
        );
    }

    /// The same button in the desktop preview.
    #[test]
    fn the_desktop_key_calls_the_volley_home_the_same_way() {
        let mut world = playing_world();
        world.insert_resource(InputState::default());
        world.insert_resource(pressing_c());

        update(&mut world);

        assert_eq!(world.resource::<Game>().0.pending, 0);
    }

    /// The other buttons are not the recall: `A` swaps the view, and the rest of
    /// the frame the volley is left exactly where it was.
    #[test]
    fn the_other_buttons_leave_the_volley_alone() {
        for button in [XrControllerButton::A, XrControllerButton::X] {
            let mut world = playing_world();
            let magazine = world.resource::<Game>().0.pending;
            world.insert_resource(pressing(XrHand::Right, button.clone()));

            update(&mut world);

            assert_eq!(
                world.resource::<Game>().0.pending,
                magazine,
                "{button:?} is not the recall button"
            );
        }
        let mut world = playing_world();
        let magazine = world.resource::<Game>().0.pending;
        world.insert_resource(InputState::default());
        update(&mut world);
        assert_eq!(
            world.resource::<Game>().0.pending,
            magazine,
            "and a frame with no press does nothing"
        );
    }

    /// A run that is not being played is not the button's to change: the pause
    /// holds the volley exactly where it is, and at the title there is nothing
    /// to hold.
    #[test]
    fn a_run_that_is_not_playing_is_left_where_it_is() {
        for phase in [flow::Run::Paused, flow::Run::Title] {
            let mut world = playing_world();
            let magazine = world.resource::<Game>().0.pending;
            world.insert_resource(phase);
            world.insert_resource(pressing(HAND, BUTTON));

            update(&mut world);

            assert_eq!(
                world.resource::<Game>().0.pending,
                magazine,
                "the {phase:?} holds the run"
            );
        }
    }
}
