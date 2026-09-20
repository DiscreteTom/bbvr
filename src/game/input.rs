//! Firing and restarting.

use draclyn::ecs::prelude::World;
use draclyn::{InputState, MouseButton, XrHand, XrRuntime, XrTracker};

use crate::game::components::{Aim, Game};
use crate::sim::State;

/// Whether the fire button went down this frame, on whichever platform drives.
fn fire_pressed(world: &mut World) -> bool {
    let hand = XrTracker::Hand(XrHand::Right);
    if let Some(runtime) = world.get_resource::<XrRuntime>() {
        if runtime.state.is_running() {
            return runtime.trigger_just_pressed(&hand);
        }
    }
    let Some(input) = world.get_resource::<InputState>() else {
        return false;
    };
    input.mouse_buttons.just_pressed(MouseButton::Left)
}

/// Fire the magazine.
///
/// Starting the next run belongs to the shop, which opens when a run ends —
/// with the panel up, the trigger is a click, not a shot.
pub fn update_fire(world: &mut World) {
    let auto = autoplay_enabled();
    if super::session::panels_open(world) || super::settings::is_open(world) {
        // The trigger is a click while a panel is up, not a shot.
        return;
    }
    if !auto && !fire_pressed(world) {
        return;
    }
    let (muzzle, dir, in_zone) = {
        let aim = world.resource::<Aim>();
        (aim.muzzle, aim.dir, aim.in_zone)
    };
    if world.resource::<Game>().0.state != State::Ready {
        return;
    }
    let (muzzle, dir) = if auto {
        match nearest_shot(world) {
            Some(shot) => shot,
            None => return,
        }
    } else {
        (muzzle, dir)
    };
    if in_zone && world.resource_mut::<Game>().0.fire(muzzle, dir) {
        world.resource_mut::<crate::game::components::Recoil>().0 = 1.0;
    }
}

/// `BBVR_AUTOPLAY=1` makes the game fire the moment it can, aiming at the
/// nearest piece of field.
///
/// It exists so a whole run can be played through without a headset or a
/// scripted input file — reaching the loss screen and the shop is otherwise
/// twenty minutes of clicking. It is a development switch, not a game mode.
fn autoplay_enabled() -> bool {
    *AUTOPLAY.get_or_init(|| std::env::var_os("BBVR_AUTOPLAY").is_some())
}

/// Whether the game is playing itself, for the systems that have to stay out of
/// the way of a real player.
pub fn autoplay() -> bool {
    autoplay_enabled()
}

static AUTOPLAY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Aim at the centre of the nearest occupied cell.
fn nearest_shot(world: &World) -> Option<(draclyn::Vec3, draclyn::Vec3)> {
    let muzzle = world.resource::<Aim>().muzzle;
    let game = world.resource::<Game>();
    let field = &game.0.field;
    let mut best: Option<(f32, draclyn::Vec3)> = None;
    for k in 0..crate::sim::tuning::GRID_D {
        for j in 0..crate::sim::tuning::GRID_H {
            for i in 0..crate::sim::tuning::GRID_W {
                if field.get(i, j, k).is_empty() {
                    continue;
                }
                let center = crate::sim::grid::cell_center(i, j, k);
                let delta = center - muzzle;
                if delta.z >= -0.2 {
                    continue;
                }
                let d = delta.length_squared();
                if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                    best = Some((d, center));
                }
            }
        }
        if best.is_some() {
            break;
        }
    }
    let (_, center) = best?;
    Some((muzzle, (center - muzzle).normalize()))
}

/// A new run every time, but reproducible when the caller wants it.
pub fn fresh_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED)
}
