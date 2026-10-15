//! The fade between the run and the panel standing in for it.
//!
//! The title, the pause menu and the summary are panels standing in front of
//! the room, and the room — its field, its numbers, the gun and every ball the
//! player has out, and the readout on their hands — steps aside while one of
//! them is up (see [`super::sync::step_aside`] and [`super::readout`]). That
//! step used to be a cut: the run blinked out and the panel blinked in. It is
//! two fades now — the view going out going all the way to nothing over the
//! first half of [`FADE_SECS`], and the one coming in coming up over the second
//! half — so **the run and the panel are never drawn in the same frame**.
//!
//! They are deliberately not crossed. Fading the two against each other at once
//! puts both of them on screen through the whole switch, and the middle of it
//! reads as one washed-together double: a half-transparent menu panel sitting
//! over a half-transparent room. What the player wants to see is the thing they
//! are leaving going away, and then the thing they are going to arriving.
//!
//! **The fade is the two views' own opacity, not a veil over them.** The
//! obvious way to cross from one screen to the next — draw a black rectangle
//! over the frame, swap behind it, take it away — is the one thing this game
//! cannot do: in passthrough AR the app draws over the player's own room, and a
//! black veil is a black veil stretched across it. Fading the run and the panel
//! against each other shows the room behind the app through the seam, which is
//! what AR is for — and the moment the frame holds nothing at all, between the
//! two legs, is the real room as well.
//!
//! The fade is one number carried by [`Modulate`]: the panel's share of the
//! switch, read two ways to get the two views' own. Whatever wears [`PanelRoot`]
//! is drawn at [`panel_alpha`], and the run at [`play_alpha`]. Nothing else in
//! the game sets a modulate, so a subtree whose fade is over is left exactly as
//! the game authored it.
//!
//! Which way the fade runs is the flow's word (see [`super::flow`]): a run being
//! played is the interface, and every other phase is a panel's.

use draclyn::ecs::prelude::{Entity, QueryState, Resource, With, World};
use draclyn::{despawn_recursive, Modulate};

use super::components::PanelRoot;
use super::flow;
use super::tuning::FADE_SECS;

/// Where the fade has got to, and what it still has to take down.
#[derive(Resource, Default)]
pub struct Fade {
    /// How far the switch has come: `0` is the run with the panel still to
    /// come, `1` is the panel with the run already gone, and the halfway point
    /// is the seam between the two legs, with nothing of either drawn.
    weight: f32,
    /// Panels standing down, taken out of the world once they have faded.
    leaving: Vec<Entity>,
}

impl Fade {
    /// The fade a game opens on: settled where the interface already is, so
    /// opening the app does not fade its own title screen in.
    pub fn settled(world: &World) -> Self {
        Fade {
            weight: share(flow::playing(world)),
            leaving: Vec::new(),
        }
    }
}

/// The panel's share of the frame.
///
/// A world with no [`Fade`] — a test driving one screen by hand — reads as the
/// cut this replaced: the panel is the interface exactly when the run is not
/// being played, and the handover is instant.
pub fn weight(world: &World) -> f32 {
    match world.get_resource::<Fade>() {
        Some(fade) => fade.weight,
        None => share(flow::playing(world)),
    }
}

/// How much of the run is drawn: the whole frame while it is the interface, on
/// its way to nothing over the first leg of a fade, and nothing at all from the
/// halfway point on.
pub fn play_alpha(world: &World) -> f32 {
    run_share(weight(world))
}

/// How much of the panel is drawn: nothing until the run has gone, then up to
/// the whole frame over the second leg of the fade.
pub fn panel_alpha(world: &World) -> f32 {
    panel_share(weight(world))
}

/// The run's share of a switch the fade has carried `weight` of the way.
fn run_share(weight: f32) -> f32 {
    (1.0 - 2.0 * weight).max(0.0)
}

/// The panel's share of it, which leaves nothing until the run has gone.
fn panel_share(weight: f32) -> f32 {
    (2.0 * weight - 1.0).max(0.0)
}

/// The panel's share of a frame in which the run is, or is not, being played.
fn share(playing: bool) -> f32 {
    if playing {
        0.0
    } else {
        1.0
    }
}

/// Put `alpha` on `entity` and everything drawn under it, as one subtree.
///
/// Nothing is written when the node already wears the value: a `Modulate`
/// written every frame would re-resolve the whole subtree every frame, and this
/// is called for the room, the gun and every ball the player has out.
pub fn apply(world: &mut World, entity: Entity, alpha: f32) {
    let wanted = (alpha < 1.0).then(|| Modulate::alpha(alpha.max(0.0)));
    if world.get::<Modulate>(entity).copied() == wanted {
        return;
    }
    match wanted {
        Some(mode) => {
            world.entity_mut(entity).insert(mode);
        }
        None => {
            world.entity_mut(entity).remove::<Modulate>();
        }
    };
}

/// Stand a panel down: it is out of the interface, and the run is what is coming
/// back under it.
///
/// The panel is kept standing until the fade has carried it out — the thing to
/// fade *out of* is the panel still being there. A panel that is being
/// *replaced* instead — the menu by the leaderboard, one screen of the interface
/// by the next — is taken down on the spot: those two do not cross, because the
/// interface never has two panels standing at once.
pub fn dismiss(world: &mut World, root: Entity) {
    let crossing = world.get_resource::<Fade>().is_some() && flow::playing(world);
    if crossing {
        world.resource_mut::<Fade>().leaving.push(root);
    } else {
        despawn_recursive(world, root);
    }
}

/// Walk the fade on one frame, and drive both views to where it is.
pub fn update(world: &mut World, dt: f32) {
    if world.get_resource::<Fade>().is_none() {
        return;
    }
    // Where the fade is heading is the flow's word, and it can turn round
    // mid-fade: a pause under a menu that is still on its way out walks the
    // weight back up from wherever it had got to.
    let target = share(flow::playing(world));
    let weight = {
        let mut fade = world.resource_mut::<Fade>();
        // One crossing is two legs: the view going out's and the one coming
        // in's.
        let step = dt / FADE_SECS;
        fade.weight = if fade.weight < target {
            (fade.weight + step).min(target)
        } else {
            (fade.weight - step).max(target)
        };
        fade.weight
    };
    // The panel view wears the panel's share of the frame.
    let roots: Vec<Entity> = {
        let mut panels = QueryState::<Entity, With<PanelRoot>>::new(world);
        panels.iter(world).collect()
    };
    for root in roots {
        apply(world, root, panel_share(weight));
    }
    // Panels that have finished fading out leave the world here — the panel's
    // share is nothing from the seam on, so this is the frame the switch lets go
    // of it. One caught fading the other way — the player paused again mid-fade
    // — goes at once instead: the weight is on its way back up, so the panel
    // taking its place is the interface now, and the two are not seen together.
    let leaving = std::mem::take(&mut world.resource_mut::<Fade>().leaving);
    for root in leaving {
        if target > 0.0 || panel_share(weight) <= 0.0 {
            despawn_recursive(world, root);
        } else {
            world.resource_mut::<Fade>().leaving.push(root);
        }
    }
}

#[cfg(test)]
mod tests;
