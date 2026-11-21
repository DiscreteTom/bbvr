//! The adjustments screen: language and the levels the game plays at, operated
//! entirely by shooting one-hit-point control cubes.
//!
//! These are accessibility and comfort settings, not gameplay ones — nothing
//! here changes a rule — so they are a panel the player can open whenever they
//! like and forget about. It is opened from the main menu's *settings* entry —
//! the menu is the only way in, so closing this puts the menu back up — and the
//! choices are saved with the profile.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, I18n, I18nKey, PanelBuilder, Transform, UiNode, UiPresenter, UiText, Vec2};

use crate::game::components::PanelRoot;
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel::{self, CANVAS, METERS};
use crate::game::tuning::{UI_CONFIGURE_COLOR, UI_NEGATIVE_COLOR, UI_POSITIVE_COLOR};
use crate::sim::options::{Language, RenderScale};
use crate::sim::Options;

/// The current settings, as the view reads them.
#[derive(Resource, Clone, Copy, Default)]
pub struct Settings(pub Options);

/// Where the rows start, how far apart they are, and the column the controls sit
/// in. There are only four rows now, so they stand well apart.
const ROW_TOP: f32 = 130.0;
const ROW_STEP: f32 = 105.0;
const CONTROL_X: f32 = 560.0;
const CONTROL_WIDTH: f32 = 760.0;
/// The readout beside a level's two block controls.
const LEVEL_READOUT: Vec2 = Vec2::new(180.0, 40.0);
/// How far one hit of a level's minus or plus cube moves it: a twentieth of the
/// whole range.
const LEVEL_STEP: f32 = 0.05;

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
        // The controls step in twentieths, so keep the stored value on that
        // grid; repeated floating-point additions must not drift the save.
        let value = ((value.clamp(0.0, 1.0) * 20.0).round() / 20.0).clamp(0.0, 1.0);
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
    Choices(Key, Vec<Language>),
    /// The eye-buffer scale buttons.
    RenderScale(Key),
    /// A minus/plus pair.
    Level(Key, Level),
}

impl Row {
    /// The word at the head of the row.
    fn title(&self) -> Key {
        match self {
            Row::Choices(key, _) => *key,
            Row::RenderScale(key) => *key,
            Row::Level(key, _) => *key,
        }
    }
}

/// The panel and the controls inside it.
#[derive(Resource, Default)]
pub struct SettingsPanel {
    root: Option<Entity>,
    /// Every language cube, its label, and the language hitting it picks.
    buttons: Vec<(Entity, Entity, Language)>,
    /// Every render-scale cube, its label, and the scale hitting it picks.
    scales: Vec<(Entity, Entity, RenderScale)>,
    /// Every level's minus and plus cubes, the level they change, and the
    /// label that reads it back.
    levels: Vec<LevelControl>,
    close: Option<Entity>,
}

#[derive(Clone, Copy)]
struct LevelControl {
    minus: Entity,
    plus: Entity,
    level: Level,
    readout: Entity,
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
    let mut scales = Vec::new();
    let mut levels = Vec::new();
    let tile = super::block_ui::number_tile();
    // The rows, top to bottom. The language comes first: it is the one setting a
    // player who cannot read the rest of the panel is looking for.
    let rows = [
        Row::Choices(Key::LanguageRow, Language::ALL.to_vec()),
        Row::RenderScale(Key::RenderScaleRow),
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
                for (slot, language) in choices.iter().enumerate() {
                    let width = CONTROL_WIDTH / span;
                    let button = super::block_ui::button(
                        world,
                        root,
                        super::block_ui::local(
                            CANVAS,
                            METERS,
                            Vec2::new(
                                CONTROL_X + slot as f32 * (width + 10.0) + width * 0.5,
                                y + 24.0,
                            ),
                            0.08,
                        ),
                        &tile,
                        Key::Language(*language),
                    );
                    world
                        .entity_mut(button.label)
                        .remove::<draclyn::Translated<Key>>();
                    buttons.push((button.cube, button.label, *language));
                }
            }
            Row::RenderScale(_) => {
                let span = RenderScale::ALL.len() as f32;
                for (slot, scale) in RenderScale::ALL.iter().enumerate() {
                    let width = CONTROL_WIDTH / span;
                    let button = super::block_ui::button_with_text(
                        world,
                        root,
                        super::block_ui::local(
                            CANVAS,
                            METERS,
                            Vec2::new(
                                CONTROL_X + slot as f32 * (width + 10.0) + width * 0.5,
                                y + 24.0,
                            ),
                            0.08,
                        ),
                        &tile,
                        &format!("{}%", scale.percent()),
                        UI_CONFIGURE_COLOR,
                    );
                    scales.push((button.cube, button.label, *scale));
                }
            }
            Row::Level(_, level) => {
                let value = level.of(&settings.0);
                let minus = super::block_ui::button_with_text(
                    world,
                    root,
                    super::block_ui::local(
                        CANVAS,
                        METERS,
                        Vec2::new(CONTROL_X + 50.0, y + 24.0),
                        0.08,
                    ),
                    &tile,
                    "-",
                    UI_NEGATIVE_COLOR,
                )
                .cube;
                let plus = super::block_ui::button_with_text(
                    world,
                    root,
                    super::block_ui::local(
                        CANVAS,
                        METERS,
                        Vec2::new(CONTROL_X + 250.0, y + 24.0),
                        0.08,
                    ),
                    &tile,
                    "+",
                    UI_POSITIVE_COLOR,
                )
                .cube;
                let readout = panel::label(
                    world,
                    root,
                    &percent(value),
                    UiNode::at(Vec2::new(CONTROL_X + 430.0, y + 2.0), LEVEL_READOUT),
                    24.0,
                    Color::rgb(0.86, 0.90, 0.98),
                );
                levels.push(LevelControl {
                    minus,
                    plus,
                    level: *level,
                    readout,
                });
            }
        }
    }
    let close_button = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(800.0, 710.0), 0.08),
        &tile,
        Key::Back,
    )
    .cube;

    // The panel the menu is standing in for: one interface, one place, so
    // opening the settings does not move what the player is reading.
    panel::stand(world, root);
    super::block_ui::open(world, root);
    // The panel is written in its own scope, so the resource is let go before
    // the labels are filled in.
    {
        let mut panel = world.resource_mut::<SettingsPanel>();
        panel.root = Some(root);
        panel.buttons = buttons;
        panel.scales = scales;
        panel.levels = levels;
        panel.close = Some(close_button);
    }
    refresh(world, &settings.0);
    log::debug!("settings panel opened");
}

/// Close the panel.
pub(crate) fn close(world: &mut World) {
    let root = world.resource_mut::<SettingsPanel>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    let mut panel = world.resource_mut::<SettingsPanel>();
    panel.buttons.clear();
    panel.scales.clear();
    panel.levels.clear();
    panel.close = None;
    log::debug!("settings panel closed");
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
    let (buttons, scales, levels, close_button) = {
        let panel = world.resource::<SettingsPanel>();
        (
            panel.buttons.clone(),
            panel.scales.clone(),
            panel.levels.clone(),
            panel.close,
        )
    };
    let mut changed = false;
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == close_button {
            super::fade::return_to_menu(world);
            return;
        }
        if let Some((_, _, language)) = buttons.iter().find(|(button, _, _)| *button == pressed) {
            if apply(&mut world.resource_mut::<Settings>().0, *language) {
                changed = true;
                if let Some(mut i18n) = world.get_resource_mut::<I18n<Language>>() {
                    i18n.set_locale(*language);
                }
                log::debug!("settings: {}", describe(*language));
            }
        } else if let Some((_, _, scale)) = scales.iter().find(|(button, _, _)| *button == pressed)
        {
            if apply_scale(&mut world.resource_mut::<Settings>().0, *scale) {
                changed = true;
                apply_live_scale(world, *scale);
                log::debug!("settings: render scale -> {}%", scale.percent());
            }
        } else if let Some(control) = levels
            .iter()
            .find(|control| control.minus == pressed || control.plus == pressed)
        {
            let direction = if control.minus == pressed { -1.0 } else { 1.0 };
            let value = (control.level.of(&world.resource::<Settings>().0)
                + direction * LEVEL_STEP)
                .clamp(0.0, 1.0);
            if control
                .level
                .set(&mut world.resource_mut::<Settings>().0, value)
            {
                changed = true;
                log::debug!("settings: {} -> {}", control.level.name(), percent(value));
            }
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
/// play-space recentre moves it back (see [`super::recenter`]).
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<SettingsPanel>()
        .and_then(|panel| panel.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

/// What picking a language says when it is taken, as the line the log prints.
fn describe(language: Language) -> String {
    format!("language -> {}", language.name())
}

/// Pick a language. Returns whether it changed anything.
fn apply(options: &mut Options, language: Language) -> bool {
    let before = *options;
    options.language = language;
    *options != before
}

/// Pick an eye-buffer scale. Returns whether it changed anything.
fn apply_scale(options: &mut Options, scale: RenderScale) -> bool {
    let changed = options.render_scale != scale;
    options.render_scale = scale;
    changed
}

fn apply_live_scale(world: &mut World, scale: RenderScale) {
    let Some(mut runtime) = world.get_resource_mut::<draclyn::XrRuntime>() else {
        return;
    };
    if let Err(error) = runtime.set_render_scale_percent(scale.percent()) {
        log::warn!(
            "settings: could not apply render scale {}%: {error}",
            scale.percent()
        );
    }
}

/// A level as the panel reads it back: a percentage.
fn percent(level: f32) -> String {
    format!("{}%", (level.clamp(0.0, 1.0) * 100.0).round() as i32)
}

/// Label every control, marking the language that is in force and reading every
/// level back.
fn refresh(world: &mut World, options: &Options) {
    let speaking = i18n::language_of(world);
    let writes: Vec<(Entity, String)> = {
        let panel = world.resource::<SettingsPanel>();
        let mut writes: Vec<(Entity, String)> = panel
            .buttons
            .iter()
            .map(|(_, label, language)| {
                let key = Key::Language(*language);
                let chosen = *language == options.language;
                let spoken = key.tr(speaking);
                let text = if chosen {
                    format!("- {spoken} -")
                } else {
                    spoken.to_string()
                };
                (*label, text)
            })
            .collect();
        writes.extend(
            panel
                .levels
                .iter()
                .map(|control| (control.readout, percent(control.level.of(options)))),
        );
        writes.extend(panel.scales.iter().map(|(_, label, scale)| {
            let value = format!("{}%", scale.percent());
            let text = if options.render_scale == *scale {
                format!("- {value} -")
            } else {
                value
            };
            (*label, text)
        }));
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
