//! The credits: who made the game.
//!
//! A single panel and one way out. It is opened from the main menu and drawn
//! instead of it; closing it lets the menu draw itself again on the next frame
//! (see [`super::menu`]).

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, GameConfig, PanelBuilder, Transform, UiNode, UiPresenter, Vec2};

use crate::game::components::PanelRoot;
use crate::game::i18n::Key;
use crate::game::panel::{self, CANVAS, METERS};

/// The credits panel and its way out.
#[derive(Resource, Default)]
pub struct Credits {
    root: Option<Entity>,
    back: Option<Entity>,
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

    panel::translated_label(
        world,
        root,
        Key::Credits,
        UiNode::bar(Vec2::new(CANVAS.x, 88.0), 90.0),
        64.0,
        Color::WHITE,
    );
    panel::translated_label(
        world,
        root,
        Key::CreditsBody,
        // A tall block between the title and the way out: the body is the
        // author, the background music's own credit, and the engine. It sits
        // above the middle of that space, so the heading it no longer has does
        // not leave a hole under the title.
        UiNode::bar(Vec2::new(CANVAS.x, 460.0), 168.0),
        30.0,
        Color::rgb(0.86, 0.90, 0.98),
    );
    let tile = super::block_ui::number_tile();
    let back = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(800.0, 700.0), 0.08),
        &tile,
        Key::Back,
    )
    .cube;

    // The version tag rides at the foot of the panel. It is a number rather than
    // a word, so it reads the same in every language, and it is taken from the
    // app's own config so the panel names the build that is really running.
    let version = version_tag(world);
    panel::label(
        world,
        root,
        &version,
        UiNode::bar(Vec2::new(CANVAS.x, 26.0), 842.0),
        22.0,
        Color::rgb(0.45, 0.50, 0.62),
    );

    // The panel the menu is standing in for: one interface, one place, so
    // opening the credits does not move what the player is reading.
    panel::stand(world, root);
    super::block_ui::open(world, root);
    let mut credits = world.resource_mut::<Credits>();
    credits.root = Some(root);
    credits.back = Some(back);
    log::debug!("credits opened");
}

/// The version tag the panel wears: `v` and the version of the running build.
///
/// It prefers the app's own [`GameConfig`] — the version a build is stamped with
/// — and falls back to the crate's own version, so the panel is right even in a
/// world that never set one (a test, or a bare app).
fn version_tag(world: &World) -> String {
    let configured = world
        .get_resource::<GameConfig>()
        .map(|config| config.version.trim().to_string())
        .filter(|version| !version.is_empty());
    let version = configured.unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
    format!("v{version}")
}

/// Close the credits.
pub fn close(world: &mut World) {
    let root = world.resource_mut::<Credits>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    world.resource_mut::<Credits>().back = None;
}

/// Put the panel back in front of the player, and act on the way out.
pub fn update(world: &mut World) {
    if world.resource::<Credits>().root.is_none() {
        return;
    }
    let back = world.resource::<Credits>().back;
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == back {
            super::fade::return_to_menu(world);
        }
    }
}

/// Put the open credits back in front of the player.
///
/// Like the menu it is drawn from, the panel holds the place the interface was
/// summoned to — and it stands there from then on, so the screen that replaces
/// the credits stands there too. Only a play-space recentre — or the desktop
/// stand-in's own reset key — moves it back (see [`super::recenter`]).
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
