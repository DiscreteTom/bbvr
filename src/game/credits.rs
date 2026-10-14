//! The credits: who made the game.
//!
//! A single panel and one way out. It is opened from the main menu and drawn
//! instead of it; closing it lets the menu draw itself again on the next frame
//! (see [`super::menu`]).

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, place_panel_in_front, Color, PanelBuilder, Transform, UiEvent, UiEvents,
    UiNode, UiPresenter, Vec2,
};

use crate::game::i18n::Key;
use crate::game::panel::{self, CANVAS, DISTANCE, HEIGHT, METERS};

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
        .spawn((UiPresenter::panel(CANVAS, METERS), Transform::default()))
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
        // A tall block, centred between the title and the way out: the body is
        // the author, the background music's own credit, and the engine.
        UiNode::bar(Vec2::new(CANVAS.x, 460.0), 216.0),
        30.0,
        Color::rgb(0.86, 0.90, 0.98),
    );
    let back = panel::translated_button(
        world,
        root,
        UiNode::bar(Vec2::new(400.0, 84.0), 706.0),
        30.0,
        Key::Back,
    );

    place_panel_in_front(world, root, DISTANCE, HEIGHT);
    let mut credits = world.resource_mut::<Credits>();
    credits.root = Some(root);
    credits.back = Some(back);
    log::info!("credits opened");
}

/// Close the credits.
pub fn close(world: &mut World) {
    let root = world.resource_mut::<Credits>().root.take();
    if let Some(root) = root {
        despawn_recursive(world, root);
    }
    world.resource_mut::<Credits>().back = None;
}

/// Put the panel back in front of the player, and act on the way out.
pub fn update(world: &mut World) {
    let Some(root) = world.resource::<Credits>().root else {
        return;
    };
    panel::report_desktop_pointer(world, root);

    let events = world.resource::<UiEvents>().0.clone();
    let back = world.resource::<Credits>().back;
    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        if Some(entity) == back {
            close(world);
            return;
        }
    }
}

/// Put the open credits back in front of the player.
///
/// Like the menu it is drawn from, the panel holds the place it was summoned to;
/// only a play-space recentre — or the desktop stand-in's own reset key — moves
/// it back (see [`super::recenter`]).
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<Credits>()
        .and_then(|credits| credits.root);
    if let Some(root) = root {
        place_panel_in_front(world, root, DISTANCE, HEIGHT);
    }
}

#[cfg(test)]
mod tests;
