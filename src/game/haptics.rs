//! What the player feels when the gun is struck: the barrel's kick and the buzz
//! of the controllers, as one moment.
//!
//! The gun hand is the one channel that reaches the player with their eyes on
//! the cube, and the same moment reaches it twice: the barrel kicks back where
//! the player can see it, and the controller buzzes where they can feel it. The
//! barrel kick and the buzz are one value, defined together and applied from one
//! place, so the sight and the feel of a moment can never drift apart. Three
//! moments strike the gun hand — each ball leaving the muzzle, a ball landing
//! back in the gun, and a pickup collected for the round to come — and they are
//! felt in the hand holding the gun, and only there: the other hand stays still,
//! and everything else the game does is left to the sound and the light.
//!
//! A pulse first takes the equipped ball's weight, then the player's vibration
//! level, so *nothing* is a pulse of zero rather than a second code path — and
//! the engine drops a pulse on a machine with no controllers. The barrel is not
//! a pulse: it is part of how the gun looks, so it moves by the same authored
//! amount whether or not the player wants to feel anything.

use draclyn::ecs::prelude::World;
use draclyn::{Haptic, XrHand, XrRuntime};

use crate::game::components::{Game, Recoil};
use crate::game::settings::Settings;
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

/// A ball landing back in the gun.
const HOME: Kick = Kick {
    recoil: 0.45,
    pulse: Haptic::pulse(0.30, 0.05),
};
/// Every ball leaving the muzzle gets the same short tick as a ball coming
/// home, so the two ends of a ball's journey feel like one mechanic.
const SHOT: Kick = Kick {
    recoil: 0.45,
    ..HOME
};
/// A collected pickup — one more ball for the round to come — is the same light
/// kick as the ball coming home.
const REWARD: Kick = HOME;

/// One ball leaving the muzzle.
///
/// The run calls this from its `BallFired` events; the title calls it where its
/// own menu ball is spawned. Both therefore use the same pulse in the same hand.
pub(crate) fn shot(world: &mut World) {
    let hand = super::aim::preferred_hand(world);
    kick(world, hand, weighted(world, SHOT));
}

/// One ball landing back in the gun.
///
/// The run calls this from its `Collected` events; the title calls it when its
/// own ball reaches the muzzle. Both use the same pulse in the same hand.
pub(crate) fn home(world: &mut World) {
    let hand = super::aim::preferred_hand(world);
    kick(world, hand, weighted(world, HOME));
}

/// The kicks this frame's events call for, on the hand holding the gun.
///
/// Every fired ball, a ball coming home and a pickup collected are the only
/// moments the frame's events strike the gun: every other thing the game does,
/// the player sees and hears.
pub fn on_events(world: &mut World, events: &[Event]) {
    for event in events {
        let moment = match event {
            Event::BallFired { .. } => {
                // A volley emits one event per ball, so a stream buzzes once
                // for each ball rather than once for the trigger pull.
                shot(world);
                continue;
            }
            Event::Collected { .. } => {
                home(world);
                continue;
            }
            Event::BallPickup { .. } => REWARD,
            _ => continue,
        };
        let hand = super::aim::preferred_hand(world);
        kick(world, hand, weighted(world, moment));
    }
}

/// The catalogue's weight is the controller pulse's scale. The gun's recoil is
/// the same sight for every ball; only the felt strength changes.
fn weighted(world: &World, moment: Kick) -> Kick {
    let weight = world
        .get_resource::<Game>()
        .map(|game| game.0.ball_type.weight())
        .unwrap_or(1.0);
    Kick {
        recoil: moment.recoil,
        pulse: Haptic {
            amplitude: (moment.pulse.amplitude * weight).clamp(0.0, 1.0),
            ..moment.pulse
        },
    }
}

#[cfg(test)]
pub(super) fn shot_pulse() -> Haptic {
    SHOT.pulse
}

#[cfg(test)]
pub(super) fn home_pulse() -> Haptic {
    HOME.pulse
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
/// runtime simply drops it.
pub(crate) fn buzz(world: &mut World, hand: XrHand, pulse: Haptic) {
    let scale = world
        .get_resource::<Settings>()
        .map(|settings| settings.0.haptics)
        .unwrap_or(1.0)
        .clamp(0.0, 1.0);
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
