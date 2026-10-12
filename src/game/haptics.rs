//! What the player feels: the buzz of the controllers.
//!
//! The controller is the one channel that reaches the player with their eyes on
//! the cube, and it says only two things: the trigger taking, and the ball
//! landing back in the gun. Both are felt in the hand holding the gun, and only
//! there — the other hand stays still, and everything else the game does is
//! left to the sound and the light.
//!
//! The whole feature is one switch. A pulse is scaled by the player's
//! [`Haptics`](crate::sim::options::Haptics) option before it goes anywhere, so
//! *off* is a pulse of nothing rather than a second code path — and the engine
//! drops a pulse on a machine with no controllers, so the desktop preview and
//! the headset run exactly the same code.

use draclyn::ecs::prelude::World;
use draclyn::{Haptic, XrHand, XrRuntime};

use crate::game::settings::Settings;
use crate::sim::options::Haptics;
use crate::sim::Event;

/// The trigger taking: a short kick in the gun hand.
const FIRE: Haptic = Haptic::pulse(0.35, 0.06);
/// A ball landing back in the gun.
const HOME: Haptic = Haptic::pulse(0.30, 0.05);

/// The trigger taking. Called where the shot is, so the kick lands on the frame
/// the player pulled rather than on the next one.
pub fn fire(world: &mut World, hand: XrHand) {
    buzz(world, hand, FIRE);
}

/// The buzzes this frame's events call for, on the hand holding the gun.
///
/// A ball coming home is the only moment the frame's events are felt: every
/// other thing the game does, the player sees and hears.
pub fn on_events(world: &mut World, events: &[Event]) {
    if events.iter().any(|event| matches!(event, Event::Collected)) {
        buzz(world, super::aim::preferred_hand(world), HOME);
    }
}

/// Buzz one hand, if the player wants to feel it.
///
/// A pulse the player turned off never leaves here, and a world with no XR
/// runtime — the desktop preview, and every test that is not about haptics —
/// simply drops it.
pub(crate) fn buzz(world: &mut World, hand: XrHand, pulse: Haptic) {
    let scale = world
        .get_resource::<Settings>()
        .map(|settings| settings.0.haptics.scale())
        .unwrap_or_else(|| Haptics::default().scale());
    if scale <= 0.0 {
        return;
    }
    let Some(mut runtime) = world.get_resource_mut::<XrRuntime>() else {
        return;
    };
    let pulse = Haptic {
        amplitude: pulse.amplitude * scale,
        ..pulse
    };
    if let Err(err) = runtime.haptic(hand, pulse) {
        log::debug!("a haptic pulse did not land: {err}");
    }
}

#[cfg(test)]
mod tests;
