//! The adjustments panel: the aim line, and how much light the events add.
//!
//! These are accessibility and comfort settings, not gameplay ones — nothing
//! here changes a rule — so they are a panel the player can open whenever they
//! like and forget about. It is opened with the left controller's menu button,
//! or `O` in the desktop preview, and the choices are saved with the profile.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, place_panel_in_front, ButtonBuilder, Color, I18n, I18nKey, InputState,
    KeyCode, LabelBuilder, PanelBuilder, TextAlign, Transform, Translated, UiEvent, UiEvents,
    UiNode, UiPresenter, UiText, Vec2, XrControllerButton, XrHand, XrRuntime, XrTracker,
};

use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel::{self, CANVAS, DISTANCE, HEIGHT, METERS};
use crate::sim::options::{AimBrightness, AimLine, AimWidth, Language, LaserSweep, RoomLight};
use crate::sim::Options;

/// The current settings, as the view reads them.
#[derive(Resource, Clone, Copy, Default)]
pub struct Settings(pub Options);

/// One line of the panel: what it sets, and what it can be set to.
#[derive(Clone, Copy)]
enum Choice {
    AimLine(AimLine),
    AimWidth(AimWidth),
    AimBrightness(AimBrightness),
    LaserSweep(LaserSweep),
    RoomLight(RoomLight),
    Language(Language),
}

/// The panel and the controls inside it.
#[derive(Resource, Default)]
pub struct SettingsPanel {
    root: Option<Entity>,
    /// Every choice button, with what pressing it means.
    buttons: Vec<(Entity, Choice)>,
    close: Option<Entity>,
}

impl SettingsPanel {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }
}

/// Whether the settings panel is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world.resource::<SettingsPanel>().is_open()
}

/// Open or close the panel when the menu button goes down.
pub fn toggle(world: &mut World) {
    if !requested(world) {
        return;
    }
    if is_open(world) {
        close(world);
    } else {
        world_open(world);
    }
}

/// The left controller's menu button, or `O` in the desktop preview.
fn requested(world: &World) -> bool {
    let headset = world.get_resource::<XrRuntime>().is_some_and(|runtime| {
        runtime.just_pressed(&XrTracker::Hand(XrHand::Left), XrControllerButton::Menu)
    });
    let keyboard = world
        .get_resource::<InputState>()
        .is_some_and(|input| input.keyboard.just_pressed(KeyCode::KeyO));
    headset || keyboard
}

fn open(world: &mut World) {
    let root = world
        .spawn((UiPresenter::panel(CANVAS, METERS), Transform::default()))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.05, 0.06, 0.09, 0.97))
        .corner_radius(24.0)
        .border(Color::rgba(0.26, 0.32, 0.42, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    // Every fixed word on the panel wears its translation key, so the engine
    // keeps the whole panel in the player's language — including the panel that
    // changes it, the moment the player picks the other one.
    translated_label(
        world,
        root,
        Key::Settings,
        UiNode::bar(Vec2::new(CANVAS.x, 60.0), 40.0),
        52.0,
        Color::WHITE,
    );
    translated_label(
        world,
        root,
        Key::SettingsNote,
        UiNode::bar(Vec2::new(CANVAS.x, 30.0), 104.0),
        22.0,
        Color::rgb(0.55, 0.60, 0.72),
    );

    let settings = *world.resource::<Settings>();
    let mut buttons = Vec::new();
    let mut row = 0.0f32;
    for (title, choices) in [
        (
            Key::AimLineRow,
            AimLine::ALL
                .iter()
                .map(|value| Choice::AimLine(*value))
                .collect::<Vec<_>>(),
        ),
        (
            Key::LineWidthRow,
            AimWidth::ALL
                .iter()
                .map(|value| Choice::AimWidth(*value))
                .collect(),
        ),
        (
            Key::LineBrightnessRow,
            AimBrightness::ALL
                .iter()
                .map(|value| Choice::AimBrightness(*value))
                .collect(),
        ),
        (
            Key::LaserSweepRow,
            LaserSweep::ALL
                .iter()
                .map(|value| Choice::LaserSweep(*value))
                .collect(),
        ),
        (
            Key::RoomLightRow,
            RoomLight::ALL
                .iter()
                .map(|value| Choice::RoomLight(*value))
                .collect(),
        ),
        (
            Key::LanguageRow,
            Language::ALL
                .iter()
                .map(|value| Choice::Language(*value))
                .collect(),
        ),
    ] {
        // Six rows now, so they sit a little closer together than they used to:
        // the last one still clears the way out of the panel.
        let y = 170.0 + row * 108.0;
        row += 1.0;
        translated_label(
            world,
            root,
            title,
            UiNode::at(Vec2::new(80.0, y), Vec2::new(430.0, 40.0)),
            28.0,
            Color::rgb(0.86, 0.90, 0.98),
        );
        let span = choices.len() as f32;
        for (slot, choice) in choices.into_iter().enumerate() {
            let width = 760.0 / span;
            let node = UiNode::at(
                Vec2::new(560.0 + slot as f32 * (width + 10.0), y - 14.0),
                Vec2::new(width - 10.0, 68.0),
            );
            let button = choice_button(world, root, node);
            buttons.push((button, choice));
        }
    }
    let close_button = choice_button(world, root, UiNode::bar(Vec2::new(520.0, 84.0), 800.0));
    world
        .entity_mut(close_button)
        .insert(Translated(Key::BackToRoom));

    place_panel_in_front(world, root, DISTANCE, HEIGHT);
    let mut panel = world.resource_mut::<SettingsPanel>();
    panel.root = Some(root);
    panel.buttons = buttons;
    panel.close = Some(close_button);
    drop(panel);
    refresh(world, &settings.0);
    log::info!("settings panel opened");
}

/// A label the engine keeps in the player's language, wherever the node puts it.
fn translated_label(
    world: &mut World,
    root: Entity,
    key: Key,
    node: UiNode,
    font_size: f32,
    color: Color,
) -> Entity {
    let text = i18n::tr(world, key);
    let entity = LabelBuilder::new(text)
        .font_size(font_size)
        .colored(color)
        .aligned(TextAlign::Center)
        .spawn(world, node, Some(root));
    world.entity_mut(entity).insert(Translated(key));
    entity
}

fn choice_button(world: &mut World, root: Entity, node: UiNode) -> Entity {
    ButtonBuilder::new("")
        .font_size(24.0)
        .colored(Color::rgb(0.94, 0.96, 1.0))
        .corner_radius(12.0)
        .fill_normal(Color::rgba(0.17, 0.20, 0.28, 1.0))
        .fill_hover(Color::rgba(0.25, 0.30, 0.40, 1.0))
        .fill_pressed(Color::rgba(0.12, 0.15, 0.22, 1.0))
        .border(Color::rgba(0.36, 0.42, 0.54, 1.0))
        .border_width(2.0)
        .spawn(world, node, Some(root))
}

fn close(world: &mut World) {
    let root = world.resource_mut::<SettingsPanel>().root.take();
    if let Some(root) = root {
        despawn_recursive(world, root);
    }
    let mut panel = world.resource_mut::<SettingsPanel>();
    panel.buttons.clear();
    panel.close = None;
    log::info!("settings panel closed");
}

/// Open the panel straight away, for iterating on its layout.
pub fn debug_open(app: &mut draclyn::App) {
    world_open(&mut app.world);
}

/// The same open the menu button calls, without the button.
fn world_open(world: &mut World) {
    if !is_open(world) {
        open(world);
    }
}

/// Act on whatever the player pressed, then keep the panel's text in step.
pub fn update(world: &mut World) {
    if !is_open(world) {
        return;
    }
    // The room moves the player around it now, so a panel left where it was put
    // would slide away: keep it in front of the player's eyes.
    if let Some(root) = world.resource::<SettingsPanel>().root {
        place_panel_in_front(world, root, DISTANCE, HEIGHT);
    }
    panel::report_desktop_pointer(world, world.resource::<SettingsPanel>().root.unwrap());

    let events = world.resource::<UiEvents>().0.clone();
    let (buttons, close_button) = {
        let panel = world.resource::<SettingsPanel>();
        (panel.buttons.clone(), panel.close)
    };
    let mut changed = false;
    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        if Some(entity) == close_button {
            close(world);
            return;
        }
        let Some((_, choice)) = buttons.iter().find(|(button, _)| *button == entity) else {
            continue;
        };
        if apply(&mut world.resource_mut::<Settings>().0, choice) {
            changed = true;
            // The language is the one choice that changes the interface the
            // moment it is made: the resource every label resolves against moves
            // with it, and the panel re-writes itself in the new language.
            if let Choice::Language(language) = choice {
                if let Some(mut i18n) = world.get_resource_mut::<I18n<Language>>() {
                    i18n.set_locale(*language);
                }
            }
            log::info!("settings: {}", describe(choice));
        }
    }

    let options = world.resource::<Settings>().0;
    if changed {
        world.resource_mut::<Meta>().profile.options = options;
        world.resource_mut::<Meta>().dirty = true;
        flush(world);
    }
    refresh(world, &options);
}

/// What a choice says when it is taken, as the line the log prints.
fn describe(choice: &Choice) -> String {
    match choice {
        Choice::AimLine(value) => format!("aim line -> {}", value.name()),
        Choice::AimWidth(value) => format!("line width -> {}", value.name()),
        Choice::AimBrightness(value) => format!("line brightness -> {}", value.name()),
        Choice::LaserSweep(value) => format!("laser sweep -> {}", value.name()),
        Choice::RoomLight(value) => format!("room light -> {}", value.name()),
        Choice::Language(value) => format!("language -> {}", value.name()),
    }
}

/// Apply one choice. Returns whether it changed anything.
fn apply(options: &mut Options, choice: &Choice) -> bool {
    let before = *options;
    match choice {
        Choice::AimLine(value) => options.aim_line = *value,
        Choice::AimWidth(value) => options.aim_width = *value,
        Choice::AimBrightness(value) => options.aim_brightness = *value,
        Choice::LaserSweep(value) => options.laser_sweep = *value,
        Choice::RoomLight(value) => options.room_light = *value,
        Choice::Language(value) => options.language = *value,
    }
    *options != before
}

/// Label every choice button, marking the one that is in force.
fn refresh(world: &mut World, options: &Options) {
    let language = i18n::language_of(world);
    let writes: Vec<(Entity, String)> = {
        let panel = world.resource::<SettingsPanel>();
        panel
            .buttons
            .iter()
            .map(|(button, choice)| {
                let (key, chosen) = match choice {
                    Choice::AimLine(value) => (Key::AimLine(*value), *value == options.aim_line),
                    Choice::AimWidth(value) => (Key::AimWidth(*value), *value == options.aim_width),
                    Choice::AimBrightness(value) => {
                        (Key::AimBrightness(*value), *value == options.aim_brightness)
                    }
                    Choice::LaserSweep(value) => {
                        (Key::LaserSweep(*value), *value == options.laser_sweep)
                    }
                    Choice::RoomLight(value) => {
                        (Key::RoomLight(*value), *value == options.room_light)
                    }
                    Choice::Language(value) => (Key::Language(*value), *value == options.language),
                };
                let label = key.tr(language);
                let text = if chosen {
                    format!("- {label} -")
                } else {
                    label.to_string()
                };
                (*button, text)
            })
            .collect()
    };
    for (entity, content) in writes {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            if text.content != content {
                text.content = content;
            }
        }
    }
}

#[cfg(test)]
mod tests;
