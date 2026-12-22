//! The credits: who made the game.
//!
//! A single panel and one way out. It is opened from the main menu and drawn
//! instead of it; closing it lets the menu draw itself again on the next frame
//! (see [`super::menu`]).

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::SpriteTexture;
#[cfg(test)]
use draclyn::{Transform, UiNode, Vec2};

use crate::game::digits::NumberPage;
use crate::game::i18n::Key;
use crate::game::panel;
use crate::sim::BallType;
#[cfg(test)]
use panel::{CANVAS, METERS};

/// The credits panel and its way out.
#[derive(Resource, Default)]
pub struct Credits {
    root: Option<Entity>,
    back: Option<Entity>,
    info: Option<Entity>,
    engine_line: Option<Entity>,
    engine: Option<EngineBlock>,
}

struct EngineBlock {
    button: super::block_ui::Button,
    hits: u8,
    tiles: [SpriteTexture; 3],
}

/// Whether the credits are standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world.resource::<Credits>().root.is_some()
}

/// Open the credits, in place of the menu.
pub fn open(world: &mut World) {
    if is_open(world) {
        return;
    }
    let unlocked = world
        .resource::<super::meta::Meta>()
        .profile
        .ball_unlocked(BallType::Draclyn);
    let doc = crate::assets::prefabs::panels::credits::prefab();
    let Some((root, (info, engine_line, back, engine))) = panel::load(world, doc, |p| {
        p.translate("title", Key::Credits)?;
        let info = p.translate("info", Key::CreditsBody)?;
        let engine_line = p.translate("engine_line", Key::CreditsEngineLine)?;
        let back = p.button("back", Some(Key::Back))?.cube;
        let engine = if unlocked {
            p.discard("engine")?;
            None
        } else {
            Some(p.button("engine", None)?)
        };
        Ok((info, engine_line, back, engine))
    }) else {
        return;
    };
    let engine = engine.map(|button| {
        let page = NumberPage::up_to(3);
        let tiles = [page.tile(1), page.tile(2), page.tile(3)];
        super::block_ui::set_control_hits(world, button, 3, &tiles[2]);
        EngineBlock {
            button,
            hits: 3,
            tiles,
        }
    });
    panel::stand(world, root);
    super::block_ui::open(world, root);
    let mut credits = world.resource_mut::<Credits>();
    credits.root = Some(root);
    credits.back = Some(back);
    credits.info = Some(info);
    credits.engine_line = Some(engine_line);
    credits.engine = engine;
    log::debug!("credits opened");
}

/// Close the credits.
pub fn close(world: &mut World) {
    let root = world.resource_mut::<Credits>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    let mut credits = world.resource_mut::<Credits>();
    credits.back = None;
    credits.info = None;
    credits.engine_line = None;
    credits.engine = None;
}

/// Put the panel back in front of the player, and act on the way out.
pub fn update(world: &mut World) {
    if world.resource::<Credits>().root.is_none() {
        return;
    }
    let (back, engine) = {
        let credits = world.resource::<Credits>();
        (
            credits.back,
            credits
                .engine
                .as_ref()
                .map(|engine| (engine.button, engine.hits, engine.tiles.clone())),
        )
    };
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == back {
            super::fade::return_to_menu(world);
            return;
        }
        if let Some((button, hits, tiles)) = engine {
            if pressed == button.cube {
                strike_engine(world, button, hits, tiles);
            }
        }
    }
}

fn strike_engine(
    world: &mut World,
    button: super::block_ui::Button,
    hits: u8,
    tiles: [SpriteTexture; 3],
) {
    let remaining = hits.saturating_sub(1);
    if remaining > 0 {
        super::block_ui::set_control_hits(world, button, remaining, &tiles[remaining as usize - 1]);
        if let Some(engine) = world.resource_mut::<Credits>().engine.as_mut() {
            engine.hits = remaining;
        }
        return;
    }

    super::block_ui::remove_button(world, button);
    world.resource_mut::<Credits>().engine = None;
    let newly = {
        let mut meta = world.resource_mut::<super::meta::Meta>();
        let newly = meta.profile.unlock_draclyn_credits();
        if !newly.is_empty() {
            meta.dirty = true;
        }
        newly
    };
    if !newly.is_empty() {
        super::meta::flush(world);
        super::notice::announce_unlocks(world, &newly);
    }
    #[cfg(feature = "steam-runtime")]
    super::steam_achievements::unlock(world, super::steam_achievements::Achievement::Draclyn);
}

/// Put the open credits back in front of the player.
///
/// Like the menu it is drawn from, the panel holds the place the interface was
/// summoned to — and it stands there from then on, so the screen that replaces
/// the credits stands there too. Only a play-space recentre moves it back (see
/// [`super::recenter`]).
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<Credits>()
        .and_then(|credits| credits.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

#[cfg(test)]
mod tests;
