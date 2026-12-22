//! The leaderboard: the player's local best runs, plus Steam's global top ten.
//!
//! The left column is the profile's own score history, saved with the rest of
//! it and read back when the game starts. Steam builds add the right column:
//! the global `BBVR_ArcadeScore` board fetched from Steamworks. The end-of-run
//! summary separately shows the local list beside the run that just finished.

use draclyn::ecs::prelude::{Entity, Resource, World};

use crate::game::i18n::Key;
#[cfg(test)]
use crate::game::meta::Meta;
use crate::game::panel;
#[cfg(test)]
use panel::CANVAS;

/// The leaderboard panel and its way out.
#[derive(Resource, Default)]
pub struct Leaderboard {
    root: Option<Entity>,
    back: Option<Entity>,
    steam_rows: Vec<Entity>,
}

/// Whether the leaderboard is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world.resource::<Leaderboard>().root.is_some()
}

/// Open the leaderboard, in place of the menu.
pub(crate) fn open(world: &mut World) {
    if is_open(world) {
        return;
    }
    let doc = crate::assets::prefabs::panels::leaderboard::prefab();
    let Some((root, (back, steam_rows))) = panel::load(world, doc, |p| {
        p.translate("title", Key::Leaderboard)?;
        p.translate(
            "note",
            if cfg!(feature = "steam-runtime") {
                Key::LeaderboardNoteSteam
            } else {
                Key::LeaderboardNote
            },
        )?;
        let back = p.button("back", Some(Key::Back))?.cube;
        Ok((back, p.scores(Key::LeaderboardLocalHeading)?))
    }) else {
        return;
    };
    panel::stand(world, root);
    super::block_ui::open(world, root);
    let mut panel = world.resource_mut::<Leaderboard>();
    panel.root = Some(root);
    panel.back = Some(back);
    panel.steam_rows = steam_rows;
    drop(panel);
    refresh_steam_text(world);
    log::debug!("leaderboard opened");
}

/// Close the leaderboard.
pub(crate) fn close(world: &mut World) {
    let root = world.resource_mut::<Leaderboard>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    world.resource_mut::<Leaderboard>().back = None;
    world.resource_mut::<Leaderboard>().steam_rows.clear();
    log::debug!("leaderboard closed");
}

/// Act on the way out.
pub fn update(world: &mut World) {
    if world.resource::<Leaderboard>().root.is_none() {
        return;
    }
    refresh_steam_text(world);
    let back = world.resource::<Leaderboard>().back;
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == back {
            super::fade::return_to_menu(world);
        }
    }
}

/// Put the open leaderboard back in front of the player.
///
/// Like the menu it is drawn from, the panel holds the place the interface was
/// summoned to — and it stands there from then on, so the screen that replaces
/// the leaderboard stands there too. Only a play-space recentre moves it back
/// (see [`super::recenter`]).
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<Leaderboard>()
        .and_then(|panel| panel.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

/// Open the leaderboard straight away, for iterating on its layout.
pub fn debug_open(app: &mut draclyn::App) {
    open(&mut app.world);
}

#[cfg(feature = "steam-runtime")]
fn refresh_steam_text(world: &mut World) {
    let rows = world.resource::<Leaderboard>().steam_rows.clone();
    crate::game::steam_leaderboard::fill_rows(world, &rows);
}

#[cfg(not(feature = "steam-runtime"))]
fn refresh_steam_text(_world: &mut World) {}

#[cfg(test)]
mod tests;
