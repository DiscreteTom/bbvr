//! The fade between a run and the panel standing in front of it.
//!
//! Every phase of the game is two layers: the **run** — the room, its field, its
//! numbers, the gun, the balls and the readout on the player's hands — and the
//! **panel** over it, which is the pause menu, the menu at the title or the
//! summary. Which of the two is drawn is the phase's word (see [`super::flow`]),
//! and a change of phase is a fade rather than a cut (see [`FADE_SECS`]).
//!
//! | Phase | Run | Panel |
//! | --- | --- | --- |
//! | Playing | drawn | — |
//! | Paused | drawn | the pause menu, **over** the run |
//! | Title, Over | — | the menu, or the summary, in its place |
//!
//! **The pause menu stands over the run, not in place of it.** A paused run is
//! still there — the room held exactly where the pause caught it — and the
//! player deciding whether to carry on is looking at it, so it stays drawn
//! behind the panel. The title and the summary are the other case: nothing is
//! being played there, so the run steps aside rather than sitting between the
//! player and the text (see [`super::sync::step_aside`] and [`super::readout`]).
//!
//! **One of the two moves at a time, and the one going out moves first.** A
//! switch that moves both at once puts two half-drawn layers on screen in the
//! same frame — a half-transparent menu over a half-transparent room — and the
//! middle of it reads as one washed-together double instead of as one thing
//! leaving and another arriving. Where a panel does stand over the run, the run
//! holds at full and only the panel moves, which is what makes the pause menu
//! arrive without the game appearing to restart.
//!
//! **The fade is the two layers' own opacity, not a veil over them.** The
//! obvious way to cross from one screen to the next — draw a black rectangle
//! over the frame, swap behind it, take it away — is the one thing this game
//! cannot do: in passthrough AR the app draws over the player's own room, and a
//! black veil is a black veil stretched across it. A moment in which neither
//! layer is drawn is nothing at all rather than black, and in AR that is the
//! player's own room showing through.
//!
//! The two are carried by [`Modulate`]: whatever wears [`PanelRoot`] is drawn at
//! [`panel_alpha`] and the run at [`run_alpha`]. Nothing else in the game sets a
//! modulate, so a subtree whose fade is over is left exactly as the game
//! authored it.
//!
//! A change between screens of the same interface uses the panel layer's own
//! opacity in the same way. The outgoing screen fades to zero, the replacement
//! is built at zero, and the next leg brings it up. The swap happens at the seam,
//! so two interface screens are never half-drawn over each other.

use draclyn::ecs::prelude::{Entity, QueryState, Resource, With, World};
use draclyn::{despawn_recursive, Modulate};

use super::components::PanelRoot;
use super::flow;
use super::tuning::FADE_SECS;

mod screen;
pub(crate) use screen::Panel;

/// Where the fade has got to, and what it still has to take down.
#[derive(Resource, Default)]
pub struct Fade {
    /// How much of the run is drawn.
    run: f32,
    /// How much of the panel over it is drawn.
    panel: f32,
    /// Panels standing down, taken out of the world once they have faded.
    leaving: Vec<Entity>,
    /// A screen of the title interface waiting to replace the current one.
    switching: screen::Switching,
}

impl Fade {
    /// The fade a game opens on: settled where the interface already is, so
    /// opening the app does not fade its own title screen in.
    pub fn settled(world: &World) -> Self {
        let (run, panel) = targets(flow::get(world));
        Fade {
            run,
            panel,
            leaving: Vec::new(),
            switching: screen::Switching::default(),
        }
    }
}

/// Queue a replacement of one title screen by another.
///
/// Without a [`Fade`], as in a focused unit test, the replacement happens on
/// the spot. Otherwise the caller's screen remains standing until the fade
/// reaches its fully transparent seam.
pub(crate) fn replace(world: &mut World, panel: Panel) {
    let Some(mut fade) = world.get_resource_mut::<Fade>() else {
        screen::apply(world, panel);
        return;
    };
    if fade.panel <= 0.0 {
        drop(fade);
        screen::apply(world, panel);
        return;
    }
    fade.switching.begin(panel);
}

/// Return from a helper screen to the menu level that opened it.
pub(crate) fn return_to_menu(world: &mut World) {
    replace(world, Panel::Menu(None));
}

/// Switch the main cube menu to another level, such as a mode's actions.
pub(crate) fn switch_menu(world: &mut World, screen: super::menu::Screen) {
    replace(world, Panel::Menu(Some(screen)));
}

/// Whether an interface screen is currently fading out before its replacement.
pub(crate) fn switching(world: &World) -> bool {
    world
        .get_resource::<Fade>()
        .is_some_and(|fade| fade.switching.is_switching())
}

/// How much of the run is drawn: the whole of it while the run is the thing the
/// player is looking at — being played, or held under the pause menu — and
/// nothing at all while a panel has taken its place.
///
/// A world with no [`Fade`] — a test driving one screen by hand — reads as the
/// cut this replaced: a handover that happens in one frame.
pub fn run_alpha(world: &World) -> f32 {
    match world.get_resource::<Fade>() {
        Some(fade) => fade.run,
        None => targets(flow::get(world)).0,
    }
}

/// How much of the panel is drawn: nothing while the run is being played, and
/// the whole of it while a panel is up — including over a paused run.
pub fn panel_alpha(world: &World) -> f32 {
    match world.get_resource::<Fade>() {
        Some(fade) => fade.panel,
        None => targets(flow::get(world)).1,
    }
}

/// What each of the two layers is drawn at in `phase`.
fn targets(phase: flow::Run) -> (f32, f32) {
    match phase {
        // The run, with nothing over it.
        flow::Run::Playing => (1.0, 0.0),
        // The run held, with the pause menu standing in front of it rather than
        // in its place: both are drawn.
        flow::Run::Paused => (1.0, 1.0),
        // A panel is the whole interface, and the run has stepped aside.
        flow::Run::Title | flow::Run::Over => (0.0, 1.0),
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
/// fade *out of* is the panel still being there. A screen that is being replaced
/// by another goes through [`replace`] instead; it stays standing while it fades
/// to the seam, and only then is the next screen built.
pub fn dismiss(world: &mut World, root: Entity) {
    let fading = world.get_resource::<Fade>().is_some() && targets(flow::get(world)).1 <= 0.0;
    if fading {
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
    // mid-fade: the player resuming a pause that is still arriving walks the
    // panel back down from wherever it had got to.
    let (run_target, flow_panel_target) = targets(flow::get(world));
    let switching_out = world
        .get_resource::<Fade>()
        .is_some_and(|fade| fade.switching.is_leaving())
        && flow_panel_target > 0.0;
    let panel_target = if switching_out {
        0.0
    } else {
        flow_panel_target
    };
    // The run's own share is not put on here: whoever draws the run reads
    // [`run_alpha`] and applies it (see [`super::sync::step_aside`] and
    // [`super::readout`]).
    let (_, panel) = {
        let mut fade = world.resource_mut::<Fade>();
        // One layer moves at a time, and the one on its way *out* goes first:
        // two half-faded layers in one frame is the washed-together double a
        // switch must not have.
        let step = dt / FADE_SECS;
        if fade.run > run_target {
            // The run is leaving, so it goes before the panel arrives.
            fade.run = (fade.run - step).max(run_target);
        } else if fade.panel > panel_target {
            // The panel is leaving, so it goes before the run arrives.
            fade.panel = (fade.panel - step).max(panel_target);
        } else if fade.panel < panel_target {
            fade.panel = (fade.panel + step).min(panel_target);
        } else if fade.run < run_target {
            fade.run = (fade.run + step).min(run_target);
        }
        (fade.run, fade.panel)
    };
    // The panel view wears the panel's share of the frame.
    apply_panels(world, panel);
    // At the transparent seam, replace the outgoing screen. The new screen is
    // born at zero opacity; the next frame walks the same shared fade back up.
    let change = if panel <= 0.0 {
        world.resource_mut::<Fade>().switching.take_pending()
    } else {
        None
    };
    if let Some(panel) = change {
        screen::apply(world, panel);
        apply_panels(world, 0.0);
    }
    world.resource_mut::<Fade>().switching.complete(panel);
    // Panels that have finished fading out leave the world here — the panel is
    // not drawn at all from this point on, so this is the frame the switch lets
    // go of it. One caught fading the other way — the player paused again
    // mid-fade — goes at once instead: the panel is on its way back up, so the
    // one taking its place is the interface now, and the two are not seen
    // together.
    let leaving = std::mem::take(&mut world.resource_mut::<Fade>().leaving);
    for root in leaving {
        if panel_target > 0.0 || panel <= 0.0 {
            despawn_recursive(world, root);
        } else {
            world.resource_mut::<Fade>().leaving.push(root);
        }
    }
}

fn apply_panels(world: &mut World, alpha: f32) {
    let roots: Vec<Entity> = {
        let mut panels = QueryState::<Entity, With<PanelRoot>>::new(world);
        panels.iter(world).collect()
    };
    for root in roots {
        apply(world, root, alpha);
    }
}

#[cfg(test)]
mod tests;
