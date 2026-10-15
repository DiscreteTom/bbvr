//! The adjustments panel: the language, the laser's sweep, and the levels the
//! game plays at.
//!
//! These are accessibility and comfort settings, not gameplay ones — nothing
//! here changes a rule — so they are a panel the player can open whenever they
//! like and forget about. It is opened from the main menu's *settings* entry —
//! the menu is the only way in, so closing this puts the menu back up — and the
//! choices are saved with the profile.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, Color, HSliderBuilder, I18n, I18nKey, PanelBuilder, Range, Transform,
    UiEvent, UiEvents, UiNode, UiPresenter, UiText, Vec2,
};

use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel::{self, CANVAS, METERS};
use crate::sim::options::{Language, LaserSweep};
use crate::sim::Options;

/// The current settings, as the view reads them.
#[derive(Resource, Clone, Copy, Default)]
pub struct Settings(pub Options);

/// Where the rows start, how far apart they are, and the column the controls sit
/// in. There are five rows, so they stand further apart than the seven that used
/// to fill the panel.
const ROW_TOP: f32 = 150.0;
const ROW_STEP: f32 = 120.0;
const CONTROL_X: f32 = 560.0;
const CONTROL_WIDTH: f32 = 760.0;
/// A level's track, the grabber on it, and the label beside it that reads the
/// level back as a percentage.
const LEVEL_TRACK: Vec2 = Vec2::new(560.0, 24.0);
const LEVEL_GRABBER: f32 = 24.0;
const LEVEL_READOUT: Vec2 = Vec2::new(180.0, 40.0);
/// How far one step of a level's arrow-key adjustment moves it: a twentieth of
/// the whole range.
const LEVEL_STEP: f32 = 0.05;

/// One line of the panel: what it sets, and what it can be set to.
#[derive(Clone, Copy)]
enum Choice {
    LaserSweep(LaserSweep),
    Language(Language),
}

/// One of the panel's levels, and the option it sets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Level {
    Haptics,
    Music,
    Effects,
}

impl Level {
    /// What the options are holding for this level.
    fn of(self, options: &Options) -> f32 {
        match self {
            Level::Haptics => options.haptics,
            Level::Music => options.music,
            Level::Effects => options.effects,
        }
    }

    /// Set the level. Returns whether it changed anything.
    fn set(self, options: &mut Options, value: f32) -> bool {
        let value = value.clamp(0.0, 1.0);
        let slot = match self {
            Level::Haptics => &mut options.haptics,
            Level::Music => &mut options.music,
            Level::Effects => &mut options.effects,
        };
        let changed = *slot != value;
        *slot = value;
        changed
    }

    /// The level's name in the log.
    fn name(self) -> &'static str {
        match self {
            Level::Haptics => "vibration",
            Level::Music => "music",
            Level::Effects => "effects",
        }
    }
}

/// One row of the panel: what it sets, and how it is set.
enum Row {
    /// Buttons, one per value.
    Choices(Key, Vec<Choice>),
    /// A slider.
    Level(Key, Level),
}

impl Row {
    /// The word at the head of the row.
    fn title(&self) -> Key {
        match self {
            Row::Choices(key, _) => *key,
            Row::Level(key, _) => *key,
        }
    }
}

/// The panel and the controls inside it.
#[derive(Resource, Default)]
pub struct SettingsPanel {
    root: Option<Entity>,
    /// Every choice button, with what pressing it means.
    buttons: Vec<(Entity, Choice)>,
    /// Every level slider: the slider itself, the level it sets, and the label
    /// beside it that reads the level back.
    sliders: Vec<(Entity, Level, Entity)>,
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

/// Open the panel, in place of the main menu.
pub(crate) fn open(world: &mut World) {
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
    // Every fixed word on the panel wears its translation key, so the engine
    // keeps the whole panel in the player's language — including the panel that
    // changes it, the moment the player picks the other one.
    panel::translated_label(
        world,
        root,
        Key::Settings,
        UiNode::bar(Vec2::new(CANVAS.x, 60.0), 40.0),
        52.0,
        Color::WHITE,
    );

    let settings = *world.resource::<Settings>();
    let mut buttons = Vec::new();
    let mut sliders = Vec::new();
    // The rows, top to bottom. The language comes first: it is the one setting a
    // player who cannot read the rest of the panel is looking for.
    let rows = [
        Row::Choices(
            Key::LanguageRow,
            Language::ALL
                .iter()
                .map(|value| Choice::Language(*value))
                .collect(),
        ),
        Row::Choices(
            Key::LaserSweepRow,
            LaserSweep::ALL
                .iter()
                .map(|value| Choice::LaserSweep(*value))
                .collect(),
        ),
        Row::Level(Key::HapticsRow, Level::Haptics),
        Row::Level(Key::MusicRow, Level::Music),
        Row::Level(Key::EffectsRow, Level::Effects),
    ];
    for (index, row) in rows.iter().enumerate() {
        let y = ROW_TOP + index as f32 * ROW_STEP;
        panel::translated_label(
            world,
            root,
            row.title(),
            UiNode::at(Vec2::new(80.0, y), Vec2::new(430.0, 40.0)),
            28.0,
            Color::rgb(0.86, 0.90, 0.98),
        );
        match row {
            Row::Choices(_, choices) => {
                let span = choices.len() as f32;
                for (slot, choice) in choices.iter().enumerate() {
                    let width = CONTROL_WIDTH / span;
                    let node = UiNode::at(
                        Vec2::new(CONTROL_X + slot as f32 * (width + 10.0), y - 14.0),
                        Vec2::new(width - 10.0, 68.0),
                    );
                    let button = panel::button(world, root, node, 24.0);
                    buttons.push((button, *choice));
                }
            }
            Row::Level(_, level) => {
                let value = level.of(&settings.0);
                let slider = HSliderBuilder::new(0.0, 1.0, value)
                    .step(LEVEL_STEP)
                    .grabber_size(LEVEL_GRABBER)
                    .spawn(
                        world,
                        UiNode::at(Vec2::new(CONTROL_X, y + 8.0), LEVEL_TRACK),
                        Some(root),
                    );
                let readout = panel::label(
                    world,
                    root,
                    &percent(value),
                    UiNode::at(
                        Vec2::new(CONTROL_X + LEVEL_TRACK.x + 20.0, y),
                        LEVEL_READOUT,
                    ),
                    24.0,
                    Color::rgb(0.86, 0.90, 0.98),
                );
                sliders.push((slider, *level, readout));
            }
        }
    }
    let close_button = panel::translated_button(
        world,
        root,
        UiNode::bar(Vec2::new(520.0, 84.0), 800.0),
        24.0,
        Key::Back,
    );

    // The panel the menu is standing in for: one interface, one place, so
    // opening the settings does not move what the player is reading.
    panel::stand(world, root);
    let mut panel = world.resource_mut::<SettingsPanel>();
    panel.root = Some(root);
    panel.buttons = buttons;
    panel.sliders = sliders;
    panel.close = Some(close_button);
    drop(panel);
    refresh(world, &settings.0);
    log::info!("settings panel opened");
}

/// Close the panel.
pub(crate) fn close(world: &mut World) {
    let root = world.resource_mut::<SettingsPanel>().root.take();
    if let Some(root) = root {
        despawn_recursive(world, root);
    }
    let mut panel = world.resource_mut::<SettingsPanel>();
    panel.buttons.clear();
    panel.sliders.clear();
    panel.close = None;
    log::info!("settings panel closed");
}

/// Open the panel straight away, for iterating on its layout.
pub fn debug_open(app: &mut draclyn::App) {
    open(&mut app.world);
}

/// Act on whatever the player pressed, then keep the panel's text in step.
pub fn update(world: &mut World) {
    if !is_open(world) {
        return;
    }
    panel::report_desktop_pointer(world, world.resource::<SettingsPanel>().root.unwrap());

    let events = world.resource::<UiEvents>().0.clone();
    let (buttons, sliders, close_button) = {
        let panel = world.resource::<SettingsPanel>();
        (panel.buttons.clone(), panel.sliders.clone(), panel.close)
    };
    let mut changed = false;
    for event in events {
        match event {
            UiEvent::Pressed(entity) => {
                if Some(entity) == close_button {
                    close(world);
                    return;
                }
                let Some((_, choice)) = buttons.iter().find(|(button, _)| *button == entity) else {
                    continue;
                };
                if apply(&mut world.resource_mut::<Settings>().0, choice) {
                    changed = true;
                    // The language is the one choice that changes the interface
                    // the moment it is made: the resource every label resolves
                    // against moves with it, and the panel re-writes itself in
                    // the new language.
                    if let Choice::Language(language) = choice {
                        if let Some(mut i18n) = world.get_resource_mut::<I18n<Language>>() {
                            i18n.set_locale(*language);
                        }
                    }
                    log::info!("settings: {}", describe(choice));
                }
            }
            // A level is moved by the slider itself (see the engine's sliders):
            // the panel only has to read the value off it and write it down.
            UiEvent::ValueChanged(entity) => {
                let Some((_, level, _)) = sliders.iter().find(|(slider, _, _)| *slider == entity)
                else {
                    continue;
                };
                let Some(value) = world.get::<Range>(entity).map(|range| range.value) else {
                    continue;
                };
                if level.set(&mut world.resource_mut::<Settings>().0, value) {
                    changed = true;
                    log::info!("settings: {} -> {}", level.name(), percent(value));
                }
            }
            _ => {}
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

/// Put the open panel back in front of the player.
///
/// Like the menu it is drawn from, the panel is a thing standing in the world
/// and holds the place the interface was summoned to — and it stands there from
/// then on, so the screen that replaces the settings stands there too. Only a
/// play-space recentre — or the desktop stand-in's own reset key — moves it back
/// (see [`super::recenter`]).
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<SettingsPanel>()
        .and_then(|panel| panel.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

/// What a choice says when it is taken, as the line the log prints.
fn describe(choice: &Choice) -> String {
    match choice {
        Choice::LaserSweep(value) => format!("laser sweep -> {}", value.name()),
        Choice::Language(value) => format!("language -> {}", value.name()),
    }
}

/// Apply one choice. Returns whether it changed anything.
fn apply(options: &mut Options, choice: &Choice) -> bool {
    let before = *options;
    match choice {
        Choice::LaserSweep(value) => options.laser_sweep = *value,
        Choice::Language(value) => options.language = *value,
    }
    *options != before
}

/// A level as the panel reads it back: a percentage.
fn percent(level: f32) -> String {
    format!("{}%", (level.clamp(0.0, 1.0) * 100.0).round() as i32)
}

/// Label every control, marking the choice that is in force and reading every
/// level back.
fn refresh(world: &mut World, options: &Options) {
    let language = i18n::language_of(world);
    let writes: Vec<(Entity, String)> = {
        let panel = world.resource::<SettingsPanel>();
        let mut writes: Vec<(Entity, String)> = panel
            .buttons
            .iter()
            .map(|(button, choice)| {
                let (key, chosen) = match choice {
                    Choice::LaserSweep(value) => {
                        (Key::LaserSweep(*value), *value == options.laser_sweep)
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
            .collect();
        writes.extend(
            panel
                .sliders
                .iter()
                .map(|(_, level, readout)| (*readout, percent(level.of(options)))),
        );
        writes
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
