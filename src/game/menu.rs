//! The main menu: what the game opens on, and where a run is left from.
//!
//! It is one panel standing in the world, so the headset can point at it and
//! the desktop preview's own aim ray can too. It is the title screen's own
//! panel: the menu button no longer brings it up over a running game — a pause
//! puts the run's own small pause menu up instead, over the run rather than in
//! place of it (see [`super::pause`]) — so a run reaches the menu by being left
//! from there.
//!
//! Its own entries are the seven a menu like this always has:
//!
//! - **continue** picks a run back up, and is the first thing the menu says. It
//!   is only there when there is one to pick up: the run saved at the end of its
//!   last round, which is what lets a run outlive the session that played it, and
//!   what a player who left a run from the pause menu comes back to.
//! - **start new game** begins a fresh run, throwing away whatever run there
//!   was.
//! - **help** opens the controls reference ([`super::help`]).
//! - **leaderboard** opens the machine's best runs ([`super::leaderboard`]).
//! - **settings** opens the adjustments panel ([`super::settings`]).
//! - **credits** opens who made the game ([`super::credits`]).
//! - **quit** stops the app.
//!
//! The help, leaderboard, settings and credits are drawn *instead of* the menu
//! rather than beside it, and the menu reappears when they close: [`update`] puts
//! the menu back up every frame the game is at the title and nothing of its own
//! has taken over.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    AppExit, Color, InputState, KeyCode, LabelBuilder, PanelBuilder, TextAlign, Transform, UiEvent,
    UiEvents, UiNode, UiPresenter, Vec2, XrControllerButton, XrHand, XrRuntime, XrTracker,
};

use crate::game::components::PanelRoot;
use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::game::panel::{self, CANVAS, METERS};

/// The main menu panel and the buttons in it.
#[derive(Resource, Default)]
pub struct MainMenu {
    root: Option<Entity>,
    /// Every button, with what pressing it means.
    items: Vec<(Entity, Item)>,
}

/// One thing the menu can do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Item {
    Start,
    Continue,
    Help,
    Leaderboard,
    Settings,
    Credits,
    Quit,
}

impl MainMenu {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }
}

/// Whether the main menu is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world.resource::<MainMenu>().is_open()
}

/// Whether the main menu belongs on screen this frame: the game is at the title
/// and no screen opened from the menu has taken over.
///
/// A paused run is not the menu's business any more: the pause menu stands over
/// the run instead (see [`super::pause`]), and the menu is what the player gets
/// back to by leaving that run.
fn wanted(world: &World) -> bool {
    matches!(flow::get(world), Run::Title)
        && !super::help::is_open(world)
        && !super::leaderboard::is_open(world)
        && !super::settings::is_open(world)
        && !super::credits::is_open(world)
}

/// Open or close the menu on the menu button.
///
/// A screen opened from the menu closes back to it first; otherwise the button
/// stops a run under the pause menu ([`super::pause`]), or puts that run back. At
/// the title screen the menu is already up, and while the run is over the summary
/// owns the interface, so the button does nothing in those two.
pub fn toggle(world: &mut World) {
    if !pressed(world) {
        return;
    }
    if super::help::is_open(world) {
        super::help::close(world);
        return;
    }
    if super::leaderboard::is_open(world) {
        super::leaderboard::close(world);
        return;
    }
    if super::credits::is_open(world) {
        super::credits::close(world);
        return;
    }
    if super::settings::is_open(world) {
        super::settings::close(world);
        return;
    }
    match flow::get(world) {
        Run::Playing => {
            flow::set(world, Run::Paused);
            log::info!("the run is paused");
        }
        Run::Paused => {
            flow::set(world, Run::Playing);
            log::info!("the run resumes");
        }
        Run::Title | Run::Over => {}
    }
}

/// Whether the player asked for the menu this frame: the left controller's menu
/// button, or `O` / `Esc` in the desktop preview.
fn pressed(world: &World) -> bool {
    let headset = world.get_resource::<XrRuntime>().is_some_and(|runtime| {
        runtime.is_running()
            && runtime.just_pressed(&XrTracker::Hand(XrHand::Left), XrControllerButton::Menu)
    });
    let keyboard = world.get_resource::<InputState>().is_some_and(|input| {
        input.keyboard.just_pressed(KeyCode::KeyO) || input.keyboard.just_pressed(KeyCode::Escape)
    });
    headset || keyboard
}

/// Keep the menu in step with the flow, and act on whatever was pressed.
pub fn update(world: &mut World) {
    reconcile(world);
    let Some(root) = world.resource::<MainMenu>().root else {
        return;
    };
    panel::report_desktop_pointer(world, root);

    let events = world.resource::<UiEvents>().0.clone();
    let items = world.resource::<MainMenu>().items.clone();
    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        let Some((_, item)) = items.iter().find(|(button, _)| *button == entity) else {
            continue;
        };
        match item {
            Item::Start => {
                // The run starts first, so the menu is standing down *into* one:
                // that is what tells the fade to carry it out rather than take
                // it down on the spot (see [`super::fade::dismiss`]).
                flow::start_run(world);
                close(world);
                return;
            }
            Item::Continue => {
                // Nothing to continue — a save that has gone since the button
                // was put up — leaves the player at the menu, which is where
                // they were.
                flow::resume(world);
                close(world);
                return;
            }
            Item::Help => {
                close(world);
                super::help::open(world);
                return;
            }
            Item::Leaderboard => {
                close(world);
                super::leaderboard::open(world);
                return;
            }
            Item::Settings => {
                close(world);
                super::settings::open(world);
                return;
            }
            Item::Credits => {
                close(world);
                super::credits::open(world);
                return;
            }
            Item::Quit => {
                quit(world);
                return;
            }
        }
    }
}

/// Put the open menu back in front of the player.
///
/// The menu is a thing standing in the world, not a label on the player's face:
/// it is summoned in front of them and then holds that place, so looking around
/// never carries it along. Only something that moves the *player* out from under
/// it needs this — a recentred play space, or the desktop stand-in's own reset
/// key — see [`super::recenter`]. It is the interface's own place that moves
/// with it, so the screens opened from the menu stand where the menu now does.
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world.get_resource::<MainMenu>().and_then(|menu| menu.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

/// Ask the app to stop.
fn quit(world: &mut World) {
    log::info!("the player quits");
    if let Some(mut exit) = world.get_resource_mut::<AppExit>() {
        exit.mark_exit();
    }
}

/// Draw the menu whenever it belongs on screen, take it down when it does not —
/// a run starting under it, or a screen of the menu's own opening over it — and
/// put it up again when the run behind it changes what it offers: *continue*
/// arriving with a save, or going when there is nothing left to continue.
fn reconcile(world: &mut World) {
    match (wanted(world), is_open(world)) {
        (true, false) => open(world),
        (false, true) => close(world),
        // A menu standing with the wrong rows is put up again where it stands:
        // its place is the interface's own, so rebuilding it does not move it.
        (true, true) if standing(world) != offered(world) => {
            close(world);
            open(world);
        }
        _ => {}
    }
}

/// The entries the menu offers, in the order they stand.
///
/// *Continue* is the first thing the menu says and the only entry that comes
/// and goes: a run that can be picked back up puts it there, and a game with
/// nothing to continue opens on *start new game* instead.
fn offered(world: &World) -> Vec<Item> {
    let mut entries = Vec::with_capacity(7);
    if continuable(world) {
        entries.push(Item::Continue);
    }
    entries.extend([
        Item::Start,
        Item::Help,
        Item::Leaderboard,
        Item::Settings,
        Item::Credits,
        Item::Quit,
    ]);
    entries
}

/// The word an entry wears: every entry says one fixed thing, so the menu's
/// list of what pressing a button does is a list of the keys it wears.
fn entry_key(item: Item) -> Key {
    match item {
        Item::Continue => Key::Continue,
        Item::Start => Key::StartGame,
        Item::Help => Key::Help,
        Item::Leaderboard => Key::Leaderboard,
        Item::Settings => Key::Settings,
        Item::Credits => Key::Credits,
        Item::Quit => Key::Quit,
    }
}

/// The entries the menu is standing with, which is what a rebuilt one has to
/// match.
fn standing(world: &World) -> Vec<Item> {
    world
        .resource::<MainMenu>()
        .items
        .iter()
        .map(|(_, item)| *item)
        .collect()
}

/// Whether *continue* has anything to offer: a run saved at the end of its last
/// round.
///
/// The menu is only ever the title screen's now — a paused run has the pause
/// menu over it instead (see [`super::pause`]) — so the run to pick back up is
/// always the one written down: at the end of the last round of the last run
/// played here, or the moment the run in flight started, which is what lets a
/// run outlive the session that played it.
fn continuable(world: &World) -> bool {
    world
        .get_resource::<Meta>()
        .is_some_and(|meta| meta.run.is_some())
}

fn open(world: &mut World) {
    let root = world
        .spawn((
            UiPresenter::panel(CANVAS, METERS),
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

    // The game's name is its own word in every language, so it is a plain label
    // rather than one of the translated keys.
    LabelBuilder::new("BBVR")
        .font_size(80.0)
        .colored(Color::rgb(0.62, 0.86, 1.0))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(Vec2::new(CANVAS.x, 96.0), 84.0),
            Some(root),
        );

    // One column of buttons under the title. Its rows are centred on the middle
    // of the space below the title, so the seven-row menu — the tallest a menu
    // with *continue* in it ever is — and the six-row one without it both
    // stand straight rather than one of them hugging the top.
    const ROW_GAP: f32 = 88.0;
    const COLUMN_MIDDLE: f32 = 510.0;
    let entries = offered(world);
    let rows = entries.len() as f32;
    let mut items = Vec::with_capacity(entries.len());
    for (slot, item) in entries.into_iter().enumerate() {
        let y = COLUMN_MIDDLE + (slot as f32 - (rows - 1.0) * 0.5) * ROW_GAP;
        let button = panel::translated_button(
            world,
            root,
            UiNode::bar(Vec2::new(520.0, 84.0), y),
            30.0,
            entry_key(item),
        );
        items.push((button, item));
    }

    // Wherever the interface is: the pause puts it in front of the player, and
    // coming back from a screen of its own leaves it exactly where it was.
    panel::stand(world, root);
    let mut menu = world.resource_mut::<MainMenu>();
    menu.root = Some(root);
    menu.items = items;
    drop(menu);
    log::info!("main menu opened");
}

fn close(world: &mut World) {
    let root = world.resource_mut::<MainMenu>().root.take();
    if let Some(root) = root {
        super::fade::dismiss(world, root);
    }
    world.resource_mut::<MainMenu>().items.clear();
}

#[cfg(test)]
mod tests;
