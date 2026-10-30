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

/// The button that swaps the views, and the hand it is on.
///
/// It is the interface's own button as well, which is what
/// [`crate::game::build_game`] tells the engine's UI pointer: aiming at a menu
/// and pressing it confirms. The same press also swaps the view, whether the
/// player is in a run or reading any screen of the interface.
pub const VIEW_HAND: XrHand = XrHand::Right;
pub const VIEW_BUTTON: XrControllerButton = XrControllerButton::A;

/// Swap the session between VR and AR passthrough when the player asks.
///
/// The choice is the runtime's environment blend mode, so it survives however
/// the player turns the cube or moves the gun: nothing in the game's own state
/// changes, and nothing is stored across a run.
///
/// `A` works on every screen: it swaps the view while a run is being played and
/// while the title, pause or summary panel is up. It also remains the panel's
/// confirm button (see [`VIEW_BUTTON`]). The desktop preview's key follows the
/// same anywhere-in-the-game rule.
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

/// Whether the player asked for the other view this frame: `A` on the right
/// controller or `P` in the desktop preview, whatever the game is doing.
///
/// The controller's button also remains the interface's, so the same press may
/// confirm the control under the ray. The keyboard is read whichever platform is
/// driving, so the desktop preview can swap the view while a headset is
/// mirroring it.
fn toggle_pressed(world: &World) -> bool {
    if let Some(runtime) = world.get_resource::<XrRuntime>() {
        if runtime.is_running() && runtime.just_pressed(&XrTracker::Hand(VIEW_HAND), VIEW_BUTTON) {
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

    use crate::game::flow;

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
        world.insert_resource(flow::Run::Playing);
        world.insert_resource(pressing(
            XrHand::Right,
            XrControllerButton::A,
            XrEnvironmentBlendMode::Opaque,
        ));
        update_mode(&mut world);
        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::AlphaBlend,
            "A turns the real room on"
        );

        // The same button turns it back off: the view toggle is `A`'s own.
        let mut world = World::new();
        world.insert_resource(flow::Run::Playing);
        world.insert_resource(pressing(
            XrHand::Right,
            XrControllerButton::A,
            XrEnvironmentBlendMode::AlphaBlend,
        ));
        update_mode(&mut world);
        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::Opaque,
            "and A turns it off again"
        );
    }

    /// The same right-hand A is the view's in every phase: neither the title nor
    /// a pause or summary panel hides it from the view toggle.
    #[test]
    fn the_face_button_swaps_the_view_on_every_screen() {
        for phase in [
            flow::Run::Title,
            flow::Run::Playing,
            flow::Run::Paused,
            flow::Run::Over,
        ] {
            let mut world = World::new();
            world.insert_resource(phase);
            world.insert_resource(pressing(
                XrHand::Right,
                XrControllerButton::A,
                XrEnvironmentBlendMode::Opaque,
            ));

            update_mode(&mut world);

            assert_eq!(
                mode_of(&world),
                XrEnvironmentBlendMode::AlphaBlend,
                "A turns the real room on at the {phase:?} screen"
            );
        }
    }

    /// The desktop preview's own key follows the same global rule.
    #[test]
    fn the_desktop_key_is_read_whatever_the_game_is_doing() {
        let mut world = World::new();
        world.insert_resource(flow::Run::Title);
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
            "P has no panel to answer to"
        );
    }

    /// The other face button is not the view's: `B` calls the volley home, and
    /// a run with no volley out is not a reason to leave the view.
    #[test]
    fn the_other_face_button_leaves_the_view_alone() {
        let mut world = World::new();
        world.insert_resource(flow::Run::Playing);
        world.insert_resource(pressing(
            XrHand::Right,
            XrControllerButton::B,
            XrEnvironmentBlendMode::Opaque,
        ));

        update_mode(&mut world);

        assert_eq!(
            mode_of(&world),
            XrEnvironmentBlendMode::Opaque,
            "B is the recall button, not the view's"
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
        world.insert_resource(flow::Run::Playing);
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
        world.insert_resource(flow::Run::Playing);
        let mut runtime = pressing(
            XrHand::Right,
            XrControllerButton::A,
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
