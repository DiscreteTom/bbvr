//! The settings page's dedicated language panel.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Color, SpriteTexture, UiNode, Vec2};

use crate::game::{block_ui, i18n, panel};
use crate::sim::options::Language;

use super::{CANVAS, LANGUAGE_PANEL_X, METERS, PANEL_TOP, PANEL_WIDTH};

pub(super) fn spawn(
    world: &mut World,
    root: Entity,
    tile: &SpriteTexture,
) -> Vec<(Entity, Entity, Language)> {
    panel::translated_label(
        world,
        root,
        i18n::Key::LanguageRow,
        UiNode::at(
            Vec2::new(LANGUAGE_PANEL_X + 30.0, PANEL_TOP + 30.0),
            Vec2::new(PANEL_WIDTH - 60.0, 52.0),
        ),
        40.0,
        Color::WHITE,
    );

    Language::ALL
        .iter()
        .enumerate()
        .map(|(slot, language)| {
            let column = slot % 3;
            let row = slot / 3;
            let x = LANGUAGE_PANEL_X + PANEL_WIDTH * [0.2, 0.5, 0.8][column];
            let button = block_ui::button(
                world,
                root,
                block_ui::local(
                    CANVAS,
                    METERS,
                    Vec2::new(x, 340.0 + row as f32 * 210.0),
                    0.08,
                ),
                tile,
                i18n::language_name(*language),
            );
            world
                .entity_mut(button.label)
                .remove::<draclyn::Translated<i18n::Key>>();
            (button.cube, button.label, *language)
        })
        .collect()
}
