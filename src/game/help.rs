//! The controls reference: every operation, in one place.
//!
//! A single panel and one way out. It is opened from the main menu and drawn
//! instead of it; closing it lets the menu draw itself again on the next frame
//! (see [`super::menu`]). The text lists the headset controls, so they are
//! discoverable without leaving the game.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiNode, UiPresenter, Vec2};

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
    let tile = super::block_ui::number_tile();
    let back = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(800.0, 720.0), 0.08),
        &tile,
        Key::Back,
    )
    .cube;

    // The panel the menu is standing in for: one interface, one place, so
    // opening help does not move what the player is reading.
    panel::stand(world, root);
    super::block_ui::open(world, root);
    let mut help = world.resource_mut::<Help>();
    help.root = Some(root);
    help.back = Some(back);
    log::debug!("help opened");
}

/// Close the help panel.
pub fn close(world: &mut World) {
    let root = world.resource_mut::<Help>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    world.resource_mut::<Help>().back = None;
}

/// Act on the way out.
pub fn update(world: &mut World) {
    if world.resource::<Help>().root.is_none() {
        return;
    }
    let back = world.resource::<Help>().back;
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == back {
            super::fade::return_to_menu(world);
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
