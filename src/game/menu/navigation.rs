//! Which screen the title menu is showing and what its entries do.

use draclyn::ecs::prelude::World;

use crate::game::flow;
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::sim::GameMode;

/// The title menu opens on mode selection, then narrows to one mode's actions.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Screen {
    #[default]
    Modes,
    Mode(GameMode),
}

/// One action the menu can take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Item {
    Tutorial,
    Arcade,
    Endless,
    Gallery,
    Start,
    Continue,
    Help,
    Leaderboard,
    Settings,
    Credits,
    Back,
    Quit,
}

pub(super) fn screen(world: &World) -> Screen {
    world
        .get_resource::<super::MainMenu>()
        .map(|menu| menu.screen)
        .unwrap_or_default()
}

pub(super) fn offered(world: &World) -> Vec<Item> {
    match screen(world) {
        Screen::Modes => vec![
            Item::Tutorial,
            Item::Arcade,
            Item::Endless,
            Item::Gallery,
            Item::Help,
            Item::Settings,
            Item::Credits,
            Item::Quit,
        ],
        Screen::Mode(mode) => {
            let mut items = Vec::with_capacity(4);
            if continuable(world, mode) {
                items.push(Item::Continue);
            }
            items.push(Item::Start);
            if mode == GameMode::Arcade {
                items.push(Item::Leaderboard);
            }
            items.push(Item::Back);
            items
        }
    }
}

pub(super) fn entry_key(item: Item) -> Key {
    match item {
        Item::Tutorial => Key::Tutorial,
        Item::Arcade => Key::ArcadeMode,
        Item::Endless => Key::EndlessMode,
        Item::Gallery => Key::Gallery,
        Item::Continue => Key::Continue,
        Item::Start => Key::StartGame,
        Item::Help => Key::Help,
        Item::Leaderboard => Key::Leaderboard,
        Item::Settings => Key::Settings,
        Item::Credits => Key::Credits,
        Item::Back => Key::Back,
        Item::Quit => Key::Quit,
    }
}

fn continuable(world: &World, mode: GameMode) -> bool {
    world
        .get_resource::<Meta>()
        .is_some_and(|meta| meta.has_run(mode))
}

/// Carry out one menu entry.
pub(crate) fn select(world: &mut World, item: Item) {
    log::debug!("menu selection: {item:?}");
    match item {
        Item::Tutorial => {
            flow::start_tutorial(world);
            reset_to_modes(world);
            super::super::fade::replace(world, super::super::fade::Panel::TutorialBriefing);
        }
        Item::Arcade => set_screen(world, Screen::Mode(GameMode::Arcade)),
        Item::Endless => set_screen(world, Screen::Mode(GameMode::Endless)),
        Item::Gallery => {
            super::super::fade::replace(world, super::super::fade::Panel::Gallery);
        }
        Item::Start => {
            let mode = current_mode(world).unwrap_or_default();
            flow::start_run_in(world, mode);
            reset_to_modes(world);
            if mode == GameMode::Arcade {
                super::super::fade::replace(world, super::super::fade::Panel::ArcadeBriefing);
            } else {
                super::close(world);
            }
        }
        Item::Continue => {
            let Some(mode) = current_mode(world) else {
                return;
            };
            if flow::resume_in(world, mode) {
                reset_to_modes(world);
                super::close(world);
            }
        }
        Item::Help => {
            super::super::fade::replace(world, super::super::fade::Panel::Help);
        }
        Item::Leaderboard => {
            super::super::fade::replace(world, super::super::fade::Panel::Leaderboard);
        }
        Item::Settings => {
            super::super::fade::replace(world, super::super::fade::Panel::Settings);
        }
        Item::Credits => {
            super::super::fade::replace(world, super::super::fade::Panel::Credits);
        }
        Item::Back => set_screen(world, Screen::Modes),
        Item::Quit => {
            super::remove_item(world, Item::Quit);
            super::quit(world);
        }
    }
}

fn set_screen(world: &mut World, next: Screen) {
    if screen(world) == next {
        return;
    }
    super::super::fade::switch_menu(world, next);
}

pub(crate) fn set_screen_now(world: &mut World, next: Screen) {
    world.resource_mut::<super::MainMenu>().screen = next;
}

pub(crate) fn current_mode(world: &World) -> Option<GameMode> {
    match screen(world) {
        Screen::Modes => None,
        Screen::Mode(mode) => Some(mode),
    }
}

pub(crate) fn reset_to_modes(world: &mut World) {
    set_screen_now(world, Screen::Modes);
}
