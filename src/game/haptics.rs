//! What the player feels: the buzz of the controllers.
//!
//! Sound and light tell the player what the cube is doing; the controller in
//! their hand says the same thing without them having to look. Every pulse here
//! is one of the moments the design already treats as feedback — the trigger
//! taking, a ball landing back in the gun, the shot chewing into the field —
//! played on the hand that is doing it.
//!
//! The whole feature is one switch. A pulse is scaled by the player's
//! [`Haptics`](crate::sim::options::Haptics) option before it goes anywhere, so
//! *off* is a pulse of nothing rather than a second code path — and the engine
//! drops a pulse on a machine with no controllers, so the desktop preview and
//! the headset run exactly the same code.
//!
//! A frame can carry a whole volley's worth of impacts, and a hand can only be
//! told one thing at a time: each hand is offered every pulse the frame
//! contains and plays the strongest one.

use draclyn::ecs::prelude::World;
use draclyn::{Haptic, Vec3, XrHand, XrRuntime};

use crate::game::components::Game;
use crate::game::settings::Settings;
use crate::sim::options::Haptics;
use crate::sim::{Event, State};

/// The trigger taking: a short kick in the gun hand.
const FIRE: Haptic = Haptic::pulse(0.35, 0.06);
/// A pull the room refused: a smaller, duller "no" in the gun hand.
const REFUSED: Haptic = Haptic::pulse(0.16, 0.05);
/// A ball landing back in the gun.
const HOME: Haptic = Haptic::pulse(0.30, 0.05);
/// A block struck. One a frame however many land, so a volley does not chatter.
const HIT: Haptic = Haptic::pulse(0.10, 0.025);
/// The hit that broke the block.
const SHATTER: Haptic = Haptic::pulse(0.22, 0.05);
/// A bounce off the room's own wall: lighter than a block.
const WALL: Haptic = Haptic::pulse(0.06, 0.02);
/// A laser firing: the loudest event in the game, and the strongest buzz.
const LASER: Haptic = Haptic::pulse(0.55, 0.14);
/// The ball pickup: a reward in both hands.
const PICKUP: Haptic = Haptic::pulse(0.45, 0.12);
/// The field growing: the run's own beat, in both hands.
const GROWTH: Haptic = Haptic::pulse(0.22, 0.10);
/// The room full and the run over: one long, low rumble in both hands.
const LOSS: Haptic = Haptic::pulse(0.60, 0.60);

/// The trigger taking. Called where the shot is, so the kick lands on the frame
/// the player pulled rather than on the next one.
pub fn fire(world: &mut World, hand: XrHand) {
    buzz(world, hand, FIRE);
}

/// The buzzes this frame's events call for, on the hands that should feel them.
///
/// `walls` is the room's own wall bounces, which have no event of their own
/// (see [`super::touches`]).
pub fn on_events(world: &mut World, events: &[Event], walls: &[Vec3]) {
    if !world
        .get_resource::<Settings>()
        .map(|settings| settings.0.haptics.on())
        .unwrap_or_else(|| Haptics::default().on())
    {
        return;
    }
    let gun = super::aim::preferred_hand(world);
    let room = super::aim::other_hand(gun);
    let lost = world
        .get_resource::<Game>()
        .is_some_and(|game| game.0.state == State::Lost);

    let mut in_gun = None;
    let mut in_room = None;
    for event in events {
        match event {
            Event::Hit { destroyed, .. } => {
                offer(&mut in_gun, if *destroyed { SHATTER } else { HIT });
            }
            Event::Laser { .. } => offer(&mut in_gun, LASER),
            Event::Collected => offer(&mut in_gun, HOME),
            Event::Refused => offer(&mut in_gun, REFUSED),
            // What the whole room did, rather than what the shot did: both
            // hands feel it.
            Event::BallPickup { .. } => {
                offer(&mut in_gun, PICKUP);
                offer(&mut in_room, PICKUP);
            }
            Event::Grown { .. } => {
                offer(&mut in_gun, GROWTH);
                offer(&mut in_room, GROWTH);
            }
            _ => {}
        }
    }
    // The run ending is its own long buzz. A round merely ending is not: that is
    // the growth's own beat, offered above.
    if lost {
        offer(&mut in_gun, LOSS);
        offer(&mut in_room, LOSS);
    }
    if !walls.is_empty() {
        offer(&mut in_gun, WALL);
    }

    for (hand, pulse) in [(gun, in_gun), (room, in_room)] {
        if let Some(pulse) = pulse {
            buzz(world, hand, pulse);
        }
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

/// Keep the strongest pulse a hand was offered this frame.
///
/// A frame can hold a whole run of impacts, a bounce and a pickup at once, and
/// a hand can only be told one thing at a time: the loudest wins, and the rest
/// are the same frame's worth of the same news.
fn offer(slot: &mut Option<Haptic>, pulse: Haptic) {
    if slot.is_none_or(|held| pulse.amplitude > held.amplitude) {
        *slot = Some(pulse);
    }
}

#[cfg(test)]
mod tests;
