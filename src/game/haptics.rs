//! What the player feels when the gun is struck: the barrel's kick and the buzz
//! of the controllers, as one moment.
//!
//! The gun hand is the one channel that reaches the player with their eyes on
//! the cube, and the same moment reaches it twice: the barrel kicks back where
//! the player can see it, and the controller buzzes where they can feel it. The
//! barrel kick and the buzz are one value, defined together and applied from one
//! place, so the sight and the feel of a moment can never drift apart. Three
//! moments strike the gun hand — the trigger taking, a ball landing back in the
//! gun, and a pickup collected for the round to come — and they are felt in the
//! hand holding the gun, and only there: the other hand stays still, and
//! everything else the game does is left to the sound and the light.
//!
//! The whole feature is one switch. A pulse is scaled by the player's
//! [`Haptics`](crate::sim::options::Haptics) option before it goes anywhere, so
//! *off* is a pulse of nothing rather than a second code path — and the engine
//! drops a pulse on a machine with no controllers, so the desktop preview and
//! the headset run exactly the same code. The barrel is not a pulse: it is part
//! of how the gun looks, so it moves whether or not the player wants to feel
//! anything.

use draclyn::ecs::prelude::World;
use draclyn::{Haptic, XrHand, XrRuntime};

use crate::game::components::Recoil;
use crate::game::settings::Settings;
use crate::sim::options::Haptics;
use crate::sim::Event;

/// A moment the gun hand is struck by, as one thing: how far the barrel is
/// kicked back, and the buzz that carries the same moment to the controller.
///
/// They are one value so they cannot tell different stories: whatever moves the
/// barrel also buzzes the hand, and whatever buzzes the hand also moves the
/// barrel.
#[derive(Clone, Copy)]
struct Kick {
    /// How far the barrel is pushed back, as a fraction of its own travel.
    recoil: f32,
    /// The same moment in the controller.
    pulse: Haptic,
}

/// The trigger taking: the player's own blow, and the hardest of the three.
const FIRE: Kick = Kick {
    recoil: 1.0,
    pulse: Haptic::pulse(0.35, 0.06),
};
/// A ball landing back in the gun.
const HOME: Kick = Kick {
    recoil: 0.45,
    pulse: Haptic::pulse(0.30, 0.05),
};
/// A collected pickup — one more ball for the round to come — is the same light
/// kick as the ball coming home.
const REWARD: Kick = HOME;

/// The trigger taking. Called where the shot is, so the kick lands on the frame
/// the player pulled rather than on the next one.
pub fn fire(world: &mut World, hand: XrHand) {
    kick(world, hand, FIRE);
}

/// The kicks this frame's events call for, on the hand holding the gun.
///
/// A ball coming home and a pickup collected are the only moments the frame's
/// events strike the gun: every other thing the game does, the player sees and
/// hears.
pub fn on_events(world: &mut World, events: &[Event]) {
    for event in events {
        let moment = match event {
            Event::Collected => HOME,
            Event::BallPickup { .. } => REWARD,
            _ => continue,
        };
        let hand = super::aim::preferred_hand(world);
        kick(world, hand, moment);
    }
}

/// Strike the gun hand: push the barrel back and buzz the controller, in one
/// breath.
///
/// The buzz is the half the player can turn off, so it is dropped when vibration
/// is off or no controllers are there; the barrel's kick is part of the gun and
/// happens either way.
fn kick(world: &mut World, hand: XrHand, moment: Kick) {
    if let Some(mut recoil) = world.get_resource_mut::<Recoil>() {
        recoil.0 = recoil.0.max(moment.recoil);
    }
    buzz(world, hand, moment.pulse);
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
