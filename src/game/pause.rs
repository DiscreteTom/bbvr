//! The pause menu: a small panel shown in place of a run the player has stopped.
//!
//! The menu button stops the run where it is (see [`super::flow`]), and this is
//! what is shown while it is stopped. It is deliberately **not** the main menu:
//! continue returns to the exact held state, including balls stopped in flight.
//! The container, its field, the balls, and the information and control panels
//! above and below it step aside, leaving the pause menu as the interface (see
//! [`super::fade`]).
//!
//! That is also why the panel is a small one. The main menu, the settings, the
//! credits, the leaderboard and the summary are read *instead of* the game and
//! are sized to be read; this one has two words in it and only two cube buttons.
//!
//! Its two entries are the whole of the decision: *continue* puts the run back
//! in the player's hands where it stopped, and *main menu* leaves it and goes
//! back to the title.
//!
//! What a panel over the game must not do is let the game be worked under it,
//! and it is not: the container holds still, the container's own reset and the trigger are
//! not read, and the run's clock does not tick while it is paused (see
//! [`super::cube`], [`super::hold`], [`super::input`] and [`super::rules`]).

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiNode, UiPresenter, Vec2};

use crate::game::components::PanelRoot;
use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
use crate::game::panel;

/// The pause menu's own canvas and the size it is drawn at.
///
/// A panel of the game's full size — 1600 × 900 over 1.6 × 0.9 m — is more than
/// this two-choice menu needs. This one is a little under half of that in each
/// direction and still gives 0.9 mm of panel per canvas pixel: a 30 px word is
/// 27 mm of panel, which is arm's-length reading rather than a label on a wall.
pub const CANVAS: Vec2 = Vec2::new(800.0, 340.0);
pub const PAUSE_METERS: Vec2 = Vec2::new(0.72, 0.306);

/// The pause menu and its two ways out.
#[derive(Resource, Default)]
pub struct Pause {
    root: Option<Entity>,
    /// Put the run back in the player's hands.
    resume: Option<Entity>,
    /// Leave it and go back to the title.
    menu: Option<Entity>,
}

impl Pause {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }

    #[cfg(test)]
    pub(crate) fn root(&self) -> Option<Entity> {
        self.root
    }
}

/// Whether the pause menu is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world.resource::<Pause>().is_open()
}

/// Whether the pause menu belongs on screen this frame: the run is held.
///
/// The phase is the whole of it. A run is paused exactly when the pause menu is
/// what stands in its place — the menu button is the only way in and the only way out
/// — so there is nothing else to ask, and nothing that can leave the panel
/// hanging over a run that is being played.
fn wanted(world: &World) -> bool {
    flow::get(world) == Run::Paused
}

/// Keep the panel in step with the flow, and act on whatever was pressed.
pub fn update(world: &mut World) {
    reconcile(world);
    if world.resource::<Pause>().root.is_none() {
        return;
    }
    let (resume, menu) = {
        let pause = world.resource::<Pause>();
        (pause.resume, pause.menu)
    };
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == resume {
            continue_run(world);
            return;
        }
        if Some(pressed) == menu {
            back_to_menu(world);
            return;
        }
    }
}

/// Put the run back in the player's hands, exactly where it stopped.
fn continue_run(world: &mut World) {
    // The run is played again *before* the panel is stood down, so the panel is
    // fading into a run — which is what tells the fade to carry it out rather
    // than drop it (see [`super::fade::dismiss`]).
    flow::resume(world);
    close(world);
}

/// Leave the run and go back to the title.
///
/// What the player leaves is a stopped run, and nothing of it is thrown away:
/// the run was written down at the end of its last round, so the title's
/// *continue* still has the run the player was in — as the last round left it,
/// which is what a save is (see [`super::flow`]).
fn back_to_menu(world: &mut World) {
    // Keep the gameplay pose until the pause menu has completely faded. The
    // fade then resets the container and lets the title menu be built in the
    // resulting play-space frame.
    flow::begin_return_to_title(world);
    close(world);
    log::debug!("back to the main menu from a pause");
}

/// Put the panel up when the run is held, and take it down when it is not.
fn reconcile(world: &mut World) {
    match (wanted(world), is_open(world)) {
        (true, false) => open(world),
        (false, true) => close(world),
        _ => {}
    }
}

/// Put the open panel back in front of the player.
///
/// The panel is a thing standing in the world, so nothing moves it while the
/// player looks around — but a recentred play space (see [`super::recenter`])
/// moves the player out from under it.
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world.get_resource::<Pause>().and_then(|pause| pause.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

fn open(world: &mut World) {
    let root = world
        .spawn((
            UiPresenter::panel(CANVAS, PAUSE_METERS),
            Transform::default(),
            PanelRoot,
        ))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.05, 0.06, 0.09, 0.97))
        .corner_radius(24.0)
        .border(Color::rgba(0.26, 0.32, 0.42, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));

    panel::translated_label(
        world,
        root,
        Key::Paused,
        UiNode::bar(Vec2::new(CANVAS.x, 56.0), 44.0),
        34.0,
        Color::rgb(0.62, 0.86, 1.0),
    );

    // Two shootable one-hit-point cubes, side by side: carrying on on the left,
    // then the way out on the right.
    let tile = super::block_ui::number_tile();
    let resume = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, PAUSE_METERS, Vec2::new(280.0, 205.0), 0.08),
        &tile,
        Key::Continue,
    )
    .cube;
    let menu = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, PAUSE_METERS, Vec2::new(520.0, 205.0), 0.08),
        &tile,
        Key::BackToMenu,
    )
    .cube;

    panel::stand(world, root);
    super::block_ui::open(world, root);
    {
        let mut pause = world.resource_mut::<Pause>();
        pause.root = Some(root);
        pause.resume = Some(resume);
        pause.menu = Some(menu);
    }
    log::debug!("the pause menu is up");
}

fn close(world: &mut World) {
    let root = world.resource_mut::<Pause>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    let mut pause = world.resource_mut::<Pause>();
    pause.resume = None;
    pause.menu = None;
}

#[cfg(test)]
mod tests;
