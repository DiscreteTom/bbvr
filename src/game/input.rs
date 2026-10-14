//! Firing.
//!
//! A run fires one ball per round, and the player always has another one: the
//! only question a round asks is which face of the cube to shoot into, and when.

use draclyn::ecs::prelude::World;
use draclyn::{InputState, MouseButton, XrControllerButton, XrHand, XrRuntime, XrTracker};

use crate::game::components::{Aim, Game, Recoil};
use crate::sim::grid::cell_center;
use crate::sim::tuning::{CUBE_SIDE, GRID_N};
use crate::sim::{trace, Face, State};

/// The face button that does the trigger's whole job, and the hand it is on.
///
/// The trigger is the gun hand's trigger; this is the right controller's `A`,
/// which fires a shot and — because the engine's UI pointer is told to answer to
/// it too (see [`crate::game::build_game`]) — confirms a menu, exactly as the
/// trigger does. Some players find a trigger a long reach, and every headset
/// with a gamepad-style face button has one here.
pub const FIRE_HAND: XrHand = XrHand::Right;
pub const FIRE_BUTTON: XrControllerButton = XrControllerButton::A;

/// Whether the fire button went down this frame, on whichever platform drives.
fn fire_pressed(world: &mut World, hand: XrHand) -> bool {
    if let Some(runtime) = world.get_resource::<XrRuntime>() {
        if runtime.is_running() {
            return runtime.trigger_just_pressed(&XrTracker::Hand(hand))
                || runtime.just_pressed(&XrTracker::Hand(FIRE_HAND), FIRE_BUTTON);
        }
    }
    world
        .get_resource::<InputState>()
        .map(|input| input.mouse_buttons.just_pressed(MouseButton::Left))
        .unwrap_or(false)
}

/// Fire the round's ball, if the player asked for one and the gun is in hand.
///
/// Starting the next run belongs to the end-of-run panel, which opens when a
/// run ends — with a panel up, the trigger (and [`FIRE_BUTTON`]) is a click, not
/// a shot.
pub fn update_fire(world: &mut World) {
    // A run the player is not playing does not fire: the trigger is a click in a
    // menu, and so is `A`; the title screen and the pause are both menus over it.
    if !super::flow::playing(world) {
        return;
    }
    {
        let game = world.resource::<Game>();
        if game.0.state != State::Ready {
            return;
        }
    }
    if autoplay_enabled() {
        let shot = bot_shot(world);
        if let Some((muzzle, dir)) = shot {
            if world.resource_mut::<Game>().0.fire(muzzle, dir) {
                world.resource_mut::<Recoil>().0 = 1.0;
                super::ghost::mark(world);
            }
        }
        return;
    }

    let (local_muzzle, local_dir, armed) = {
        let aim = world.resource::<Aim>();
        (aim.local_muzzle, aim.local_dir, aim.armed)
    };
    if !armed {
        return;
    }
    let hand = super::aim::preferred_hand(world);
    if !fire_pressed(world, hand) {
        return;
    }
    if world.resource_mut::<Game>().0.fire(local_muzzle, local_dir) {
        world.resource_mut::<Recoil>().0 = 1.0;
        super::ghost::mark(world);
        // The trigger taking is felt on the frame it was pulled, in the hand
        // that pulled it.
        super::haptics::fire(world, hand);
    }
}

/// `BBVR_AUTOPLAY=1` makes the game fire the moment it can, at whatever the
/// shot would reach first.
///
/// It exists so a whole run can be played through without a headset — reaching
/// the loss screen is otherwise a long session of aiming by hand.
/// It is a development switch, not a game mode.
fn autoplay_enabled() -> bool {
    *AUTOPLAY.get_or_init(|| std::env::var_os("BBVR_AUTOPLAY").is_some())
}

/// Whether the game is playing itself, for the systems that have to stay out of
/// the way of a real player.
pub fn autoplay() -> bool {
    autoplay_enabled()
}

static AUTOPLAY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// With no player to aim, shoot at the material: enter through one face at an
/// angle and cross as much of the field on the way as possible.
fn bot_shot(world: &World) -> Option<(draclyn::Vec3, draclyn::Vec3)> {
    let game = world.resource::<Game>();
    let sim = &game.0;
    let start = sim.round as usize;

    // The occupied cell nearest the middle of the cube: what a player trying to
    // hit something would aim at.
    let mut target = draclyn::Vec3::ZERO;
    let mut best: Option<f32> = None;
    for i in 0..GRID_N {
        for j in 0..GRID_N {
            for k in 0..GRID_N {
                if sim.field.get(i, j, k).is_empty() {
                    continue;
                }
                let at = cell_center(i, j, k);
                let d = at.length_squared();
                if best.map(|known| d < known).unwrap_or(true) {
                    best = Some(d);
                    target = at;
                }
            }
        }
    }
    if best.is_none() {
        return None;
    }

    for step in 0..Face::ALL.len() {
        let face = Face::ALL[(start + step) % Face::ALL.len()];
        // Aim across the cube rather than straight down the barrel of the face:
        // a perpendicular shot bounces straight back out again.
        let lateral = match face.axis() {
            0 => draclyn::Vec3::Y,
            1 => draclyn::Vec3::Z,
            _ => draclyn::Vec3::X,
        } * crate::sim::tuning::CUBE_HALF
            * 0.5;
        let muzzle = face.normal() * (crate::sim::tuning::CUBE_HALF + 0.35) + lateral;
        let dir = (target - muzzle).normalize();
        if trace::raycast(&sim.field, face, muzzle, dir, CUBE_SIDE * 4.0).is_some() {
            return Some((muzzle, dir));
        }
    }
    None
}

/// A new run every time, but reproducible when the caller wants it.
pub fn fresh_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{XrControllerInput, XrFrame, XrSessionState};

    /// A running session whose `hand` is holding the trigger down.
    fn trigger_down(hand: XrHand) -> XrRuntime {
        let mut input = XrControllerInput::default();
        input.trigger = 1.0;
        let mut frame = XrFrame::default();
        frame.controller_input.insert(XrTracker::Hand(hand), input);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        runtime
    }

    /// A running session with `button` held down on `hand`.
    fn button_down(hand: XrHand, button: XrControllerButton) -> XrRuntime {
        let mut input = XrControllerInput::default();
        input.buttons.insert(button, true);
        let mut frame = XrFrame::default();
        frame.controller_input.insert(XrTracker::Hand(hand), input);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        runtime
    }

    /// The trigger fires the gun in the hand that holds it, and only that one.
    #[test]
    fn the_gun_hands_trigger_fires() {
        let mut world = World::new();
        world.insert_resource(trigger_down(XrHand::Left));
        assert!(
            fire_pressed(&mut world, XrHand::Left),
            "the gun hand's pull"
        );
        assert!(
            !fire_pressed(&mut world, XrHand::Right),
            "the other hand's trigger is not the gun's"
        );
    }

    /// `A` fires too, and does it whichever hand the gun is in: it is the
    /// player's face button, not the gun's own control. Aiming at a menu with it
    /// confirms because the engine's UI pointer is told to answer to it (see
    /// [`crate::game::build_game`]).
    #[test]
    fn the_face_button_fires_the_gun_wherever_it_is_held() {
        let mut world = World::new();
        world.insert_resource(button_down(FIRE_HAND, FIRE_BUTTON));
        assert!(fire_pressed(&mut world, XrHand::Right));
        assert!(fire_pressed(&mut world, XrHand::Left));
    }

    /// With no session the desktop preview drives, and its trigger is the left
    /// mouse button: a controller button means nothing there.
    #[test]
    fn a_desktop_frame_fires_on_the_mouse_alone() {
        let mut world = World::new();
        world.insert_resource(XrRuntime::default());
        world.insert_resource(InputState::default());
        assert!(!fire_pressed(&mut world, XrHand::Right));
    }
}
