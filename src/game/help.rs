//! The controls reference: every operation, in one place.
//!
//! A single panel and one way out. It is opened from the main menu and drawn
//! instead of it; closing it lets the menu draw itself again on the next frame
//! (see [`super::menu`]). The text lists the headset controls, so they are
//! discoverable without leaving the game.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiEvent, UiEvents, UiNode, UiPresenter, Vec2};

use crate::game::components::PanelRoot;
use crate::game::i18n::Key;
use crate::game::panel::{self, CANVAS, METERS};

/// The help panel and its way out.
#[derive(Resource, Default)]
pub struct Help {
    root: Option<Entity>,
    back: Option<Entity>,
}

/// Whether the help panel is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world
        .get_resource::<Help>()
        .is_some_and(|help| help.root.is_some())
}

/// Open the help panel, in place of the menu.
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
        Key::Help,
        UiNode::bar(Vec2::new(CANVAS.x, 80.0), 56.0),
        64.0,
        Color::WHITE,
    );
    panel::translated_label(
        world,
        root,
        Key::HelpBody,
        UiNode::bar(Vec2::new(CANVAS.x, 640.0), 150.0),
        24.0,
        Color::rgb(0.86, 0.90, 0.98),
    );
    let back = panel::translated_button(
        world,
        root,
        UiNode::bar(Vec2::new(400.0, 84.0), 800.0),
        30.0,
        Key::Back,
    );

    // The panel the menu is standing in for: one interface, one place, so
    // opening help does not move what the player is reading.
    panel::stand(world, root);
    let mut help = world.resource_mut::<Help>();
    help.root = Some(root);
    help.back = Some(back);
    log::info!("help opened");
}

/// Close the help panel.
pub fn close(world: &mut World) {
    let root = world.resource_mut::<Help>().root.take();
    if let Some(root) = root {
        super::fade::dismiss(world, root);
    }
    world.resource_mut::<Help>().back = None;
}

/// Act on the way out.
pub fn update(world: &mut World) {
    let Some(root) = world.resource::<Help>().root else {
        return;
    };
    panel::report_desktop_pointer(world, root);

    let events = world.resource::<UiEvents>().0.clone();
    let back = world.resource::<Help>().back;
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

/// Put the open help panel back in front of the player.
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world.get_resource::<Help>().and_then(|help| help.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

#[cfg(test)]
mod tests;
