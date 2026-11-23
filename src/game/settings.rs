//! The adjustments screen: language and the levels the game plays at, operated
//! entirely by shooting one-hit-point control cubes.
//!
//! These are accessibility and comfort settings, not gameplay ones — nothing
//! here changes a rule — so they are a panel the player can open whenever they
//! like and forget about. It is opened from the main menu's *settings* entry —
//! the menu is the only way in, so closing this puts the menu back up — and the
//! choices are saved with the profile.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    Color, I18n, I18nKey, PanelBuilder, ProgressBar, ProgressBarBuilder, Transform, UiNode, UiText,
    Vec2, Visibility,
};

use crate::game::components::PanelRoot;
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel;
use crate::game::tuning::{UI_CONFIGURE_COLOR, UI_NEGATIVE_COLOR, UI_POSITIVE_COLOR};
use crate::sim::options::{Language, RenderScale};
use crate::sim::Options;

mod actions;
mod level;

use level::{percent, Level, LEVEL_STEP};

/// The current settings, as the view reads them.
#[derive(Resource, Clone, Copy, Default)]
pub struct Settings(pub Options);

/// The settings stand farther back than the other interface screens, leaving
/// the full set of choices in one comfortable view.
const SETTINGS_DISTANCE: f32 = 1.45;
/// The settings need a taller panel than the rest of the interface so every
/// row can gain twenty centimetres of separation without crowding the actions.
const CANVAS: Vec2 = Vec2::new(1600.0, 1400.0);
const METERS: Vec2 = Vec2::new(1.6, 1.4);
/// Rows and controls use the whole panel: more vertical room between settings,
/// and evenly spread choices rather than a tight column on the left.
const TITLE_TOP: f32 = 40.0;
const TITLE_HEIGHT: f32 = 60.0;
const ROW_TOP: f32 = 160.0;
const ROW_STEP: f32 = 238.0;
const CONTROL_LEFT: f32 = 520.0;
const CONTROL_RIGHT: f32 = 1540.0;
const CHOICE_GAP: f32 = 52.0;
/// A level row: block, sign, progress bar, sign, block.
const LEVEL_MINUS_X: f32 = 560.0;
const LEVEL_MINUS_LABEL_X: f32 = 680.0;
const LEVEL_PROGRESS_X: f32 = 760.0;
const LEVEL_PROGRESS_WIDTH: f32 = 480.0;
const LEVEL_PROGRESS_HEIGHT: f32 = 28.0;
const LEVEL_PLUS_LABEL_X: f32 = 1320.0;
const LEVEL_PLUS_X: f32 = 1440.0;
const LEVEL_SIGN_SIZE: Vec2 = Vec2::new(40.0, 40.0);
fn choice_center_x(slot: usize, count: usize) -> f32 {
    let count = count.max(1) as f32;
    let width = (CONTROL_RIGHT - CONTROL_LEFT - CHOICE_GAP * (count - 1.0)) / count;
    CONTROL_LEFT + width * 0.5 + slot as f32 * (width + CHOICE_GAP)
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
    /// Every level's controls and the progress bar they change.
    levels: Vec<LevelControl>,
    close: Option<Entity>,
    actions: actions::Actions,
}

#[derive(Clone, Copy)]
struct LevelControl {
    minus: super::block_ui::Button,
    plus: super::block_ui::Button,
    minus_label: Entity,
    plus_label: Entity,
    level: Level,
    progress: Entity,
}

impl SettingsPanel {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }

    #[cfg(test)]
    pub(crate) fn root(&self) -> Option<Entity> {
        self.root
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
            panel::backdrop(CANVAS, METERS),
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
        UiNode::bar(Vec2::new(CANVAS.x, TITLE_HEIGHT), TITLE_TOP),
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
                for (slot, language) in choices.iter().enumerate() {
                    let button = super::block_ui::button(
                        world,
                        root,
                        super::block_ui::local(
                            CANVAS,
                            METERS,
                            Vec2::new(choice_center_x(slot, choices.len()), y + 24.0),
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
                for (slot, scale) in RenderScale::ALL.iter().enumerate() {
                    let button = super::block_ui::button_with_text(
                        world,
                        root,
                        super::block_ui::local(
                            CANVAS,
                            METERS,
                            Vec2::new(choice_center_x(slot, RenderScale::ALL.len()), y + 24.0),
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
                        Vec2::new(LEVEL_MINUS_X, y + 24.0),
                        0.08,
                    ),
                    &tile,
                    "",
                    UI_NEGATIVE_COLOR,
                );
                let plus = super::block_ui::button_with_text(
                    world,
                    root,
                    super::block_ui::local(CANVAS, METERS, Vec2::new(LEVEL_PLUS_X, y + 24.0), 0.08),
                    &tile,
                    "",
                    UI_POSITIVE_COLOR,
                );
                let minus_label = panel::label(
                    world,
                    root,
                    "-",
                    UiNode::at(
                        Vec2::new(LEVEL_MINUS_LABEL_X - LEVEL_SIGN_SIZE.x * 0.5, y + 4.0),
                        LEVEL_SIGN_SIZE,
                    ),
                    36.0,
                    UI_NEGATIVE_COLOR,
                );
                let progress = ProgressBarBuilder::new(value, 1.0)
                    .show_percentage()
                    .background(Color::rgba(0.10, 0.14, 0.20, 0.96))
                    .corner_radius(10.0)
                    .spawn(
                        world,
                        UiNode::at(
                            Vec2::new(LEVEL_PROGRESS_X, y + 10.0),
                            Vec2::new(LEVEL_PROGRESS_WIDTH, LEVEL_PROGRESS_HEIGHT),
                        ),
                        Some(root),
                    );
                let plus_label = panel::label(
                    world,
                    root,
                    "+",
                    UiNode::at(
                        Vec2::new(LEVEL_PLUS_LABEL_X - LEVEL_SIGN_SIZE.x * 0.5, y + 4.0),
                        LEVEL_SIGN_SIZE,
                    ),
                    36.0,
                    UI_POSITIVE_COLOR,
                );
                levels.push(LevelControl {
                    minus,
                    plus,
                    minus_label,
                    plus_label,
                    level: *level,
                    progress,
                });
            }
        }
    }
    let (action_controls, close_button) = actions::spawn(world, root, &tile);

    // Settings sit farther back than the menu that opened them. The interface's
    // remembered place stays where it was, so closing returns the menu there.
    panel::in_front_at(world, root, SETTINGS_DISTANCE);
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
        panel.actions = action_controls;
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
    panel.actions = actions::Actions::default();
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
    let (buttons, scales, levels, close_button, mut action_controls) = {
        let panel = world.resource::<SettingsPanel>();
        (
            panel.buttons.clone(),
            panel.scales.clone(),
            panel.levels.clone(),
            panel.close,
            panel.actions,
        )
    };
    let mut changed = false;
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if actions::handle(world, &mut action_controls, close_button, pressed) {
            super::fade::return_to_menu(world);
            return;
        }
        world.resource_mut::<SettingsPanel>().actions = action_controls;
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
            .find(|control| control.minus.cube == pressed || control.plus.cube == pressed)
        {
            let direction = if control.minus.cube == pressed {
                -1.0
            } else {
                1.0
            };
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
/// The settings keep their own farther distance. A recentre puts them back in
/// front of the player without pulling them in to the rest of the interface.
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<SettingsPanel>()
        .and_then(|panel| panel.root);
    if let Some(root) = root {
        panel::in_front_at(world, root, SETTINGS_DISTANCE);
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

pub(super) fn apply_live_scale(world: &mut World, scale: RenderScale) {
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

/// Label every control, marking the language that is in force and reading every
/// level back.
fn refresh(world: &mut World, options: &Options) {
    let speaking = i18n::language_of(world);
    let (writes, levels): (Vec<(Entity, String)>, Vec<LevelControl>) = {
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
        writes.extend(panel.scales.iter().map(|(_, label, scale)| {
            let value = format!("{}%", scale.percent());
            let text = if options.render_scale == *scale {
                format!("- {value} -")
            } else {
                value
            };
            (*label, text)
        }));
        (writes, panel.levels.clone())
    };
    for control in levels {
        let value = control.level.of(options);
        if let Some(mut progress) = world.get_mut::<ProgressBar>(control.progress) {
            progress.value = value;
        }
        super::block_ui::set_button_visible(world, control.minus, value > 0.0);
        super::block_ui::set_button_visible(world, control.plus, value < 1.0);
        set_label_visible(world, control.minus_label, value > 0.0);
        set_label_visible(world, control.plus_label, value < 1.0);
    }
    for (entity, content) in writes {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            if text.content != content {
                text.content = content;
            }
        }
    }
    let scales = world.resource::<SettingsPanel>().scales.clone();
    for (cube, _, scale) in scales {
        let color = if options.render_scale == scale {
            UI_POSITIVE_COLOR
        } else {
            UI_CONFIGURE_COLOR
        };
        if let Some(mut mesh) = world.get_mut::<draclyn::Mesh3D>(cube) {
            mesh.color = color;
        }
    }
    let actions = world.resource::<SettingsPanel>().actions;
    actions::refresh(world, actions);
}

fn set_label_visible(world: &mut World, entity: Entity, visible: bool) {
    let mut entity = world.entity_mut(entity);
    if visible {
        entity.remove::<Visibility>();
    } else {
        entity.insert(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests;
