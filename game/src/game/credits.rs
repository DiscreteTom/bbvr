//! The credits: who made the game.
//!
//! A single panel and one way out. It is opened from the main menu and drawn
//! instead of it; closing it lets the menu draw itself again on the next frame
//! (see [`super::menu`]).

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, SpriteTexture, Transform, UiNode, Vec2};

use crate::game::components::PanelRoot;
use crate::game::digits::NumberPage;
use crate::game::i18n::Key;
use crate::game::panel::{self, CANVAS, METERS};
use crate::game::tuning::UI_CREDITS_COLOR;
use crate::sim::BallType;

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
    let root = world
        .spawn((
            panel::backdrop(CANVAS, METERS),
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
        Key::Credits,
        UiNode::bar(Vec2::new(CANVAS.x, 88.0), 90.0),
        64.0,
        Color::WHITE,
    );
    let info = panel::translated_label(
        world,
        root,
        Key::CreditsBody,
        UiNode::at(Vec2::new(80.0, 180.0), Vec2::new(680.0, 400.0)),
        30.0,
        Color::rgb(0.86, 0.90, 0.98),
    );
    PanelBuilder::new()
        .fill(Color::rgba(0.26, 0.32, 0.42, 0.75))
        .spawn(
            world,
            UiNode::at(Vec2::new(805.0, 170.0), Vec2::new(2.0, 440.0)),
            Some(root),
        );
    let engine_line = panel::translated_label(
        world,
        root,
        Key::CreditsEngineLine,
        UiNode::at(Vec2::new(850.0, 280.0), Vec2::new(500.0, 120.0)),
        30.0,
        Color::rgb(0.72, 0.92, 1.0),
    );
    let tile = super::block_ui::number_tile();
    let back = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(800.0, 790.0), 0.08),
        &tile,
        Key::Back,
    )
    .cube;
    let engine = (!world
        .resource::<super::meta::Meta>()
        .profile
        .ball_unlocked(BallType::Draclyn))
    .then(|| {
        let page = NumberPage::up_to(3);
        let tiles = [page.tile(1), page.tile(2), page.tile(3)];
        let button = super::block_ui::button_with_text(
            world,
            root,
            super::block_ui::local(CANVAS, METERS, Vec2::new(1460.0, 340.0), 0.08),
            &tiles[2],
            "",
            UI_CREDITS_COLOR,
        );
        super::block_ui::set_control_hits(world, button, 3, &tiles[2]);
        EngineBlock {
            button,
            hits: 3,
            tiles,
        }
    });

    // The panel the menu is standing in for: one interface, one place, so
    // opening the credits does not move what the player is reading.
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
