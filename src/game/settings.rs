//! The adjustments panel: the aim line, and how much light the events add.
//!
//! These are accessibility and comfort settings, not gameplay ones — nothing
//! here changes a rule — so they are a panel the player can open whenever they
//! like and forget about. It is opened with the left controller's menu button,
//! or `O` in the desktop preview, and the choices are saved with the profile.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, place_panel_in_front, ButtonBuilder, Color, InputState, KeyCode,
    LabelBuilder, PanelBuilder, TextAlign, Transform, UiEvent, UiEvents, UiNode, UiPresenter,
    UiText, Vec2, XrControllerButton, XrHand, XrRuntime, XrTracker,
};

use crate::game::meta::{flush, Meta};
use crate::game::panel::{self, CANVAS, DISTANCE, HEIGHT, METERS};
use crate::sim::options::{AimBrightness, AimLine, AimWidth, LaserSweep, RoomLight};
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
    // The clear-the-area screen comes first: there is no point tuning a game
    // that has not started.
    if world.resource::<crate::game::session::Session>().is_open() {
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
    LabelBuilder::new("SETTINGS")
        .font_size(52.0)
        .colored(Color::WHITE)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::bar(Vec2::new(CANVAS.x, 60.0), 40.0), Some(root));
    LabelBuilder::new("NOTHING HERE CHANGES THE RULES")
        .font_size(22.0)
        .colored(Color::rgb(0.55, 0.60, 0.72))
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::bar(Vec2::new(CANVAS.x, 30.0), 104.0), Some(root));

    let settings = *world.resource::<Settings>();
    let mut buttons = Vec::new();
    let mut row = 0.0f32;
    for (title, choices) in [
        (
            "AIM LINE",
            AimLine::ALL
                .iter()
                .map(|value| Choice::AimLine(*value))
                .collect::<Vec<_>>(),
        ),
        (
            "LINE WIDTH",
            AimWidth::ALL
                .iter()
                .map(|value| Choice::AimWidth(*value))
                .collect(),
        ),
        (
            "LINE BRIGHTNESS",
            AimBrightness::ALL
                .iter()
                .map(|value| Choice::AimBrightness(*value))
                .collect(),
        ),
        (
            "LASER SWEEP",
            LaserSweep::ALL
                .iter()
                .map(|value| Choice::LaserSweep(*value))
                .collect(),
        ),
        (
            "ROOM LIGHT",
            RoomLight::ALL
                .iter()
                .map(|value| Choice::RoomLight(*value))
                .collect(),
        ),
    ] {
        let y = 170.0 + row * 118.0;
        row += 1.0;
        LabelBuilder::new(title)
            .font_size(28.0)
            .colored(Color::rgb(0.86, 0.90, 0.98))
            .spawn(
                world,
                UiNode::at(Vec2::new(80.0, y), Vec2::new(430.0, 40.0)),
                Some(root),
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
    let close_button = choice_button(
        world,
        root,
        UiNode::bar(Vec2::new(520.0, 84.0), 780.0),
    );
    if let Some(mut text) = world.get_mut::<UiText>(close_button) {
        text.content = "BACK TO THE ROOM".to_string();
    }

    place_panel_in_front(world, root, DISTANCE, HEIGHT);
    let mut panel = world.resource_mut::<SettingsPanel>();
    panel.root = Some(root);
    panel.buttons = buttons;
    panel.close = Some(close_button);
    drop(panel);
    refresh(world, &settings.0);
    log::info!("settings panel opened");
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
        Choice::AimLine(value) => format!("aim line -> {}", value.label()),
        Choice::AimWidth(value) => format!("line width -> {}", value.label()),
        Choice::AimBrightness(value) => format!("line brightness -> {}", value.label()),
        Choice::LaserSweep(value) => format!("laser sweep -> {}", value.label()),
        Choice::RoomLight(value) => format!("room light -> {}", value.label()),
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
    }
    *options != before
}

/// Label every choice button, marking the one that is in force.
fn refresh(world: &mut World, options: &Options) {
    let writes: Vec<(Entity, String)> = {
        let panel = world.resource::<SettingsPanel>();
        panel
            .buttons
            .iter()
            .map(|(button, choice)| {
                let (label, chosen) = match choice {
                    Choice::AimLine(value) => (value.label(), *value == options.aim_line),
                    Choice::AimWidth(value) => (value.label(), *value == options.aim_width),
                    Choice::AimBrightness(value) => {
                        (value.label(), *value == options.aim_brightness)
                    }
                    Choice::LaserSweep(value) => (value.label(), *value == options.laser_sweep),
                    Choice::RoomLight(value) => (value.label(), *value == options.room_light),
                };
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
