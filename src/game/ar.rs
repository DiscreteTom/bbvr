//! AR / VR: the button that swaps the headset between an opaque view and
//! passthrough.
//!
//! VR is the app owning the whole view. AR passthrough blends the app with the
//! real room, which shows through wherever the scene drew nothing — the cube
//! floats in the player's own space instead of a void. The runtime owns the
//! headset's camera feed, so the whole switch is one request to the compositor
//! for a different environment blend mode; the engine then clears the eye pass
//! transparent so the real world is what the app is drawn over.
//!
//! A device that cannot composite the session with the real world (a plain PC VR
//! runtime) refuses the request, and the mode stays put rather than half
//! applying: the player is told, and the view does not change.

use draclyn::ecs::prelude::World;
use draclyn::{InputState, KeyCode, XrControllerButton, XrHand, XrRuntime, XrTracker};

/// Swap the session between VR and AR passthrough when the player asks.
///
/// The choice is the runtime's environment blend mode, so it survives however
/// the player turns the cube or moves the gun: nothing in the game's own state
/// changes, and nothing is stored across a run.
pub fn update_mode(world: &mut World) {
    if !toggle_pressed(world) {
        return;
    }
    let Some(mut runtime) = world.get_resource_mut::<XrRuntime>() else {
        return;
    };
    if !runtime.is_running() {
        // No session to blend with: there is no view to swap.
        return;
    }
    let to_ar = !runtime.is_passthrough_enabled();
    let outcome = if to_ar {
        runtime.start_passthrough()
    } else {
        runtime.stop_passthrough()
    };
    match outcome {
        Ok(()) => log::info!(
            "the view is {} now",
            if to_ar {
                "passthrough (AR)"
            } else {
                "opaque (VR)"
            }
        ),
        Err(err) => log::warn!("the view could not change: {err}"),
    }
}

/// Whether the player asked for the other view this frame: `Y` on the left
/// controller, `B` on the right, or `P` in the desktop preview.
///
/// The keyboard is read whichever platform is driving, so the desktop preview
/// can swap the view while a headset is mirroring it.
fn toggle_pressed(world: &World) -> bool {
    if let Some(runtime) = world.get_resource::<XrRuntime>() {
        if runtime.is_running()
            && [
                (XrHand::Left, XrControllerButton::Y),
                (XrHand::Right, XrControllerButton::B),
            ]
            .into_iter()
            .any(|(hand, button)| runtime.just_pressed(&XrTracker::Hand(hand), button))
        {
            return true;
        }
    }
    world
        .get_resource::<InputState>()
        .is_some_and(|input| input.keyboard.just_pressed(KeyCode::KeyP))
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{
        XrControllerInput, XrEnvironmentBlendMode, XrError, XrFrame, XrInterface, XrSessionState,
    };

    /// A headset that composites in the modes it was given, so the toggle has
    /// something to switch between — and refuses the rest, the way a runtime
    /// without passthrough does.
    struct FakeHeadset {
        supported: Vec<XrEnvironmentBlendMode>,
        mode: XrEnvironmentBlendMode,
    }

    impl XrInterface for FakeHeadset {
        fn view_count(&self) -> u32 {
            2
        }
        fn render_target_size(&self) -> (u32, u32) {
            (1, 1)
        }
        fn is_running(&self) -> bool {
            true
        }
        fn process(&mut self) -> Result<(XrSessionState, Option<XrFrame>), XrError> {
            Ok((XrSessionState::Focused, None))
        }
        fn shutdown(&mut self) -> Result<(), XrError> {
            Ok(())
        }
        fn supported_environment_blend_modes(&self) -> Vec<XrEnvironmentBlendMode> {
            self.supported.clone()
        }
        fn environment_blend_mode(&self) -> XrEnvironmentBlendMode {
            self.mode
        }
        fn set_environment_blend_mode(
            &mut self,
            mode: XrEnvironmentBlendMode,
        ) -> Result<(), XrError> {
            if !self.supported.contains(&mode) {
                return Err(XrError(format!("unsupported {mode}")));
            }
            self.mode = mode;
            Ok(())
        }
    }

    /// A running session, compositing in `mode`, that supports `supported`.
    fn headset(supported: Vec<XrEnvironmentBlendMode>, mode: XrEnvironmentBlendMode) -> XrRuntime {
        let mut runtime = XrRuntime::new(Box::new(FakeHeadset { supported, mode }));
        runtime.state = XrSessionState::Focused;
        runtime
    }

    /// A session in which `button` went down on `hand` this frame.
    fn pressing(
        hand: XrHand,
        button: XrControllerButton,
        mode: XrEnvironmentBlendMode,
    ) -> XrRuntime {
        let mut input = XrControllerInput::default();
        input.buttons.insert(button, true);
        let mut frame = XrFrame::default();
        frame.controller_input.insert(XrTracker::Hand(hand), input);
        let mut runtime = headset(
            vec![
                XrEnvironmentBlendMode::Opaque,
                XrEnvironmentBlendMode::AlphaBlend,
            ],
            mode,
        );
        runtime.frame = Some(frame);
        runtime
    }

    fn mode_of(world: &World) -> XrEnvironmentBlendMode {
        world.resource::<XrRuntime>().environment_blend_mode()
    }

    #[test]
    fn the_face_button_swaps_between_vr_and_passthrough() {
        let mut world = World::new();
        world.insert_resource(pressing(
            XrHand::Right,
            XrControllerButton::B,
            XrEnvironmentBlendMode::Opaque,
        ));
        update_mode(&mut world);
        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::AlphaBlend,
            "B turns the real room on"
        );

        let mut world = World::new();
        world.insert_resource(pressing(
            XrHand::Left,
            XrControllerButton::Y,
            XrEnvironmentBlendMode::AlphaBlend,
        ));
        update_mode(&mut world);
        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::Opaque,
            "and Y turns it off again"
        );
    }

    #[test]
    fn the_desktop_key_swaps_the_same_way() {
        let mut world = World::new();
        world.insert_resource(headset(
            vec![
                XrEnvironmentBlendMode::Opaque,
                XrEnvironmentBlendMode::AlphaBlend,
            ],
            XrEnvironmentBlendMode::Opaque,
        ));
        let mut input = InputState::default();
        input.keyboard.press(KeyCode::KeyP);
        world.insert_resource(input);

        update_mode(&mut world);

        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::AlphaBlend,
            "P swaps the view from the keyboard"
        );
    }

    #[test]
    fn a_frame_with_no_press_leaves_the_view_where_it_is() {
        let mut world = World::new();
        world.insert_resource(headset(
            vec![
                XrEnvironmentBlendMode::Opaque,
                XrEnvironmentBlendMode::AlphaBlend,
            ],
            XrEnvironmentBlendMode::AlphaBlend,
        ));
        world.insert_resource(InputState::default());

        update_mode(&mut world);

        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::AlphaBlend,
            "nothing was pressed"
        );
    }

    #[test]
    fn a_headset_without_passthrough_keeps_its_vr_view() {
        let mut world = World::new();
        let mut runtime = pressing(
            XrHand::Right,
            XrControllerButton::B,
            XrEnvironmentBlendMode::Opaque,
        );
        // The device only ever offered an opaque view.
        runtime.interface = Some(Box::new(FakeHeadset {
            supported: vec![XrEnvironmentBlendMode::Opaque],
            mode: XrEnvironmentBlendMode::Opaque,
        }));
        world.insert_resource(runtime);

        update_mode(&mut world);

        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::Opaque,
            "a refused request leaves the mode alone"
        );
    }
}
