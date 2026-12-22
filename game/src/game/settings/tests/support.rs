//! Shared lookup and layout helpers for settings-panel tests.

use super::*;
use draclyn::Color;

pub(super) fn button_for(app: &App, wanted: Language) -> Entity {
    app.world
        .resource::<SettingsPanel>()
        .buttons
        .iter()
        .find(|(_, _, language)| *language == wanted)
        .map(|(button, _, _)| *button)
        .expect("the panel offers this language")
}

pub(super) fn language_label(app: &App, wanted: Language) -> Entity {
    app.world
        .resource::<SettingsPanel>()
        .buttons
        .iter()
        .find(|(_, _, language)| *language == wanted)
        .map(|(_, label, _)| *label)
        .expect("the panel offers this language")
}

pub(super) fn scale_button(app: &App, wanted: RenderScale) -> (Entity, Entity) {
    app.world
        .resource::<SettingsPanel>()
        .scales
        .iter()
        .find(|(_, _, scale)| *scale == wanted)
        .map(|(button, label, _)| (*button, *label))
        .expect("the panel offers this render scale")
}

pub(super) fn scale_color(app: &App, wanted: RenderScale) -> Color {
    let (cube, _) = scale_button(app, wanted);
    app.world
        .get::<draclyn::Mesh3D>(cube)
        .expect("the render-scale cube")
        .color
}

pub(super) fn level_controls(app: &App, wanted: Level) -> LevelControl {
    app.world
        .resource::<SettingsPanel>()
        .levels
        .iter()
        .find(|control| control.level == wanted)
        .copied()
        .expect("the panel offers this level")
}

pub(super) fn label_of(world: &World, entity: Entity) -> String {
    world
        .get::<UiText>(entity)
        .expect("the control has a label")
        .content
        .clone()
}

pub(super) fn is_visible(world: &World, button: crate::game::block_ui::Button) -> bool {
    world
        .get::<crate::game::block_ui::BlockButton>(button.cube)
        .is_some()
}

pub(super) fn is_entity_visible(world: &World, entity: Entity) -> bool {
    !matches!(world.get::<Visibility>(entity), Some(Visibility::Hidden))
}

pub(super) fn clear_save_button(app: &App) -> crate::game::block_ui::Button {
    app.world
        .resource::<SettingsPanel>()
        .actions
        .clear
        .expect("the panel offers clear save")
}

pub(super) fn reset_settings_button(app: &App) -> crate::game::block_ui::Button {
    app.world
        .resource::<SettingsPanel>()
        .actions
        .reset
        .expect("the panel offers reset settings")
}

pub(super) fn pixel_x(world: &World, entity: Entity) -> f32 {
    let at = world
        .get::<Transform>(entity)
        .expect("the block is placed")
        .translation
        .x;
    (at / METERS.x + 0.5) * CANVAS.x
}

pub(super) fn pixel_y(world: &World, entity: Entity) -> f32 {
    let at = world
        .get::<Transform>(entity)
        .expect("the block is placed")
        .translation
        .y;
    (0.5 - at / METERS.y) * CANVAS.y
}

pub(super) fn node_center(node: &UiNode) -> Vec2 {
    (node.offset_min + node.offset_max) * 0.5
}
