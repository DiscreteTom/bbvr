//! Which screen the title menu is showing and what its entries do.

use draclyn::ecs::prelude::World;

use crate::game::flow;
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::sim::GameMode;

/// The title menu opens on mode selection, then narrows to one mode's actions.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Screen {
    #[default]
    Modes,
    Mode(GameMode),
}

/// One action the menu can take.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Item {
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
    log::info!("menu selection: {item:?}");
    match item {
        Item::Arcade => super::set_screen(world, Screen::Mode(GameMode::Arcade)),
        Item::Endless => super::set_screen(world, Screen::Mode(GameMode::Endless)),
        Item::Gallery => {
            super::close(world);
            super::super::gallery::open(world);
        }
        Item::Start => {
            let mode = super::current_mode(world).unwrap_or_default();
            flow::start_run_in(world, mode);
            super::reset_to_modes(world);
            super::close(world);
        }
        Item::Continue => {
            let Some(mode) = super::current_mode(world) else {
                return;
            };
            if flow::resume_in(world, mode) {
                super::reset_to_modes(world);
                super::close(world);
            }
        }
        Item::Help => {
            super::close(world);
            super::super::help::open(world);
        }
        Item::Leaderboard => {
            super::close(world);
            super::super::leaderboard::open(world);
        }
        Item::Settings => {
            super::close(world);
            super::super::settings::open(world);
        }
        Item::Credits => {
            super::close(world);
            super::super::credits::open(world);
        }
        Item::Back => super::set_screen(world, Screen::Modes),
        Item::Quit => {
            super::remove_item(world, Item::Quit);
            super::quit(world);
        }
    }
}
