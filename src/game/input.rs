//! Firing.
//!
//! A run fires one ball per round, and the player always has another one: the
//! only question a round asks is which face of the cube to shoot into, and when.
//!
//! The trigger is the gun hand's own, and it is the whole of firing: a round
//! starts there and nowhere else. The other hand's trigger takes the gun instead
//! of firing; the pull that takes it does not shoot. The face buttons are the
//! game's other verbs — `A` swaps the view and `B` calls the volley home — so
//! the one thing the trigger shares with them is the thing the trigger already
//! is: the engine's own click on a menu (see [`crate::game::build_game`]),
//! which every hand's ray answers.

use draclyn::ecs::prelude::World;
use draclyn::{InputState, MouseButton, XrHand, XrRuntime};

use crate::game::components::{Aim, Game};
use crate::sim::grid::cell_center;
use crate::sim::tuning::{CUBE_SIDE, GRID_N};
use crate::sim::{trace, Face, State};

/// Whether the gun went off this frame: the trigger of the hand holding it, on
/// whichever platform drives.
///
/// The trigger is read on the gun's own hand and nowhere else: the gun is in one
/// hand, and the shot comes from the hand that holds it, so the other hand's
/// trigger is not a second gun.
pub(crate) fn fire_pressed(world: &World, hand: XrHand) -> bool {
    if let Some(runtime) = world.get_resource::<XrRuntime>() {
        if runtime.is_running() {
            return super::aim::hand_trigger_just_pressed(world, hand);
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
/// run ends — with a panel up, the trigger is a click, not a shot.
///
/// `took_gun` is the frame's handover from [`super::aim::take_gun`]. The pull
/// that takes the gun is spent on taking it, so it must not also fire in the
/// same frame.
pub fn update_fire(world: &mut World, took_gun: bool) {
    if took_gun {
        return;
    }
    // A run the player is not playing does not fire: in a menu the trigger is
    // the click, and the title screen and the pause are both menus over it.
    if !super::flow::playing(world) {
        return;
    }
    {
        let game = world.resource::<Game>();
        if game.0.state != State::Ready {
            return;
        }
    }
    if !super::growth::ready(world) {
        return;
    }
    if autoplay_enabled() {
        let shot = bot_shot(world);
        if let Some((muzzle, dir)) = shot {
            if world.resource_mut::<Game>().0.fire(muzzle, dir) {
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
        super::ghost::mark(world);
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
    use crate::game::components::PreferredHand;
    use crate::game::flow::Run;
    use crate::sim::Sim;
    use draclyn::{XrControllerButton, XrControllerInput, XrFrame, XrSessionState, XrTracker};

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

    /// The face buttons are the game's other verbs, not the trigger's double:
    /// `A` swaps the view and `B` calls the volley home, so neither of them
    /// fires, on either hand.
    #[test]
    fn the_face_buttons_do_not_fire_the_gun() {
        let mut world = World::new();
        world.insert_resource(button_down(XrHand::Right, XrControllerButton::A));
        assert!(!fire_pressed(&mut world, XrHand::Right), "A swaps the view");
        assert!(!fire_pressed(&mut world, XrHand::Left), "on either hand");

        let mut world = World::new();
        world.insert_resource(button_down(XrHand::Right, XrControllerButton::B));
        assert!(
            !fire_pressed(&mut world, XrHand::Right),
            "B calls the volley home"
        );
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

    /// The first pull from the empty hand takes the gun and spends itself doing
    /// so. The next pull from that hand is the shot.
    #[test]
    fn taking_the_gun_does_not_fire_and_the_next_pull_does() {
        let mut world = World::new();
        world.insert_resource(Run::Playing);
        world.insert_resource(PreferredHand::default());
        world.insert_resource(Game(Sim::new(1)));
        world.insert_resource(Aim::default());
        world.insert_resource(trigger_down(XrHand::Left));

        let took_gun = crate::game::aim::take_gun(&mut world);
        assert!(took_gun);
        update_fire(&mut world, took_gun);
        assert_eq!(
            world.resource::<Game>().0.state,
            State::Ready,
            "the handover pull is not also a shot"
        );

        let took_gun = crate::game::aim::take_gun(&mut world);
        assert!(!took_gun, "the gun is already in that hand");
        update_fire(&mut world, took_gun);
        assert_eq!(
            world.resource::<Game>().0.state,
            State::Resolving,
            "the next pull from the holding hand fires"
        );
    }

    #[test]
    fn a_trigger_during_round_growth_is_ignored() {
        let mut world = World::new();
        world.insert_resource(Run::Playing);
        world.insert_resource(Game(Sim::new(1)));
        world.insert_resource(Aim::default());
        crate::game::growth::begin(&mut world, vec![(4, 4, 4)]);
        let mut input = InputState::default();
        input.mouse_buttons.press(MouseButton::Left);
        world.insert_resource(input);

        update_fire(&mut world, false);
        assert_eq!(
            world.resource::<Game>().0.state,
            State::Ready,
            "the trigger waits for the blocks to finish growing"
        );

        crate::game::growth::update(&mut world, crate::game::tuning::ROUND_GROWTH_SECS);
        let mut input = InputState::default();
        input.mouse_buttons.press(MouseButton::Left);
        world.insert_resource(input);
        update_fire(&mut world, false);
        assert_eq!(
            world.resource::<Game>().0.state,
            State::Resolving,
            "a fresh pull fires once growth is done"
        );
    }
}
