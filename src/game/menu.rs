//! The main menu: what the game opens on, and what the menu button brings up.
//!
//! It is one panel standing in the world, so the headset can point at it and
//! the desktop preview's own aim ray can too. It is the same panel whether the
//! player is at the title screen — no run yet — or has paused one in flight, so
//! there is one menu to learn and one place every screen hangs off.
//!
//! Its own entries are the six a menu like this always has:
//!
//! - **start game** begins a fresh run, throwing away whatever run there was.
//! - **continue** resumes the run in progress. It is disabled until there is
//!   one: on the title screen there is nothing behind the menu to go back to.
//! - **leaderboard** opens the machine's best runs ([`super::leaderboard`]).
//! - **settings** opens the adjustments panel ([`super::settings`]).
//! - **credits** opens who made the game ([`super::credits`]).
//! - **quit** stops the app.
//!
//! The leaderboard, the settings and the credits are drawn *instead of* the menu
//! rather than beside it, and the menu reappears when they close: [`update`] puts
//! the menu back up every frame the game is at the title or paused and nothing of
//! its own has taken over.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, AppExit, Color, Disabled, InputState, KeyCode, LabelBuilder, PanelBuilder,
    TextAlign, Transform, UiEvent, UiEvents, UiNode, UiPresenter, Vec2, XrControllerButton, XrHand,
    XrRuntime, XrTracker,
};

use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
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
/// or paused, and no screen opened from the menu has taken over.
fn wanted(world: &World) -> bool {
    matches!(flow::get(world), Run::Title | Run::Paused)
        && !super::leaderboard::is_open(world)
        && !super::settings::is_open(world)
        && !super::credits::is_open(world)
}

/// Open or close the menu on the menu button.
///
/// A screen opened from the menu closes back to it first; otherwise the button
/// pauses a run, or resumes the one under the menu. At the title screen the menu
/// is already up, and while the run is over the summary owns the interface, so
/// the button does nothing in those two.
pub fn toggle(world: &mut World) {
    if !pressed(world) {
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
    refresh(world);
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
                close(world);
                flow::start_run(world);
                return;
            }
            // Nothing to resume: the title screen has no run behind it.
            Item::Continue if !flow::live(world) => {}
            Item::Continue => {
                close(world);
                flow::set(world, Run::Playing);
                log::info!("the run resumes");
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

/// Draw the menu whenever it belongs on screen, and take it down when it does
/// not: a run starting under it, or a screen of the menu's own opening over it.
fn reconcile(world: &mut World) {
    match (wanted(world), is_open(world)) {
        (true, false) => open(world),
        (false, true) => close(world),
        _ => {}
    }
}

fn open(world: &mut World) {
    let root = world
        .spawn((UiPresenter::panel(CANVAS, METERS), Transform::default()))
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
    panel::translated_label(
        world,
        root,
        Key::Tagline,
        UiNode::bar(Vec2::new(CANVAS.x, 30.0), 190.0),
        24.0,
        Color::rgb(0.55, 0.60, 0.72),
    );

    let entries = [
        (Item::Start, Key::StartGame),
        (Item::Continue, Key::Continue),
        (Item::Leaderboard, Key::Leaderboard),
        (Item::Settings, Key::Settings),
        (Item::Credits, Key::Credits),
        (Item::Quit, Key::Quit),
    ];
    let mut items = Vec::with_capacity(entries.len());
    for (slot, (item, key)) in entries.into_iter().enumerate() {
        // Six rows now, so they sit closer together than they did with five: the
        // last one still clears the bottom edge with room to spare.
        let y = 246.0 + slot as f32 * 100.0;
        let button = panel::translated_button(
            world,
            root,
            UiNode::bar(Vec2::new(520.0, 84.0), y),
            30.0,
            key,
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
    refresh(world);
    log::info!("main menu opened");
}

fn close(world: &mut World) {
    let root = world.resource_mut::<MainMenu>().root.take();
    if let Some(root) = root {
        despawn_recursive(world, root);
    }
    world.resource_mut::<MainMenu>().items.clear();
}

/// Keep the *continue* button in step with whether there is a run to resume.
///
/// A disabled button dims and stops answering, which is exactly what "there is
/// nothing to continue" should look like.
fn refresh(world: &mut World) {
    let button = world
        .resource::<MainMenu>()
        .items
        .iter()
        .find(|(_, item)| *item == Item::Continue)
        .map(|(button, _)| *button);
    let Some(button) = button else {
        return;
    };
    let dimmed = world.get::<Disabled>(button).is_some();
    if dimmed == !flow::live(world) {
        return;
    }
    if flow::live(world) {
        world.entity_mut(button).remove::<Disabled>();
    } else {
        world.entity_mut(button).insert(Disabled);
    }
}

#[cfg(test)]
mod tests;
