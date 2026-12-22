//! The adjustments screen: language and the levels the game plays at, operated
//! entirely by shooting one-hit-point control cubes.
//!
//! These are accessibility and comfort settings, not gameplay ones — nothing
//! here changes a rule — so they are a panel the player can open whenever they
//! like and forget about. It is opened from the main menu's *settings* entry —
//! the menu is the only way in, so closing this puts the menu back up — and the
//! choices are saved with the profile.

use crate::game::i18n;
use crate::game::meta::{flush, Meta};
use crate::game::panel;
use crate::game::tuning::{UI_CONFIGURE_COLOR, UI_POSITIVE_COLOR};
use crate::sim::options::{Foveation, Language, RenderScale};
use crate::sim::Options;
use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{I18n, I18nKey, ProgressBar, UiText, Visibility};
#[cfg(test)]
use draclyn::{Transform, Vec2};

mod actions;
mod language;
mod level;
mod options;

use level::{percent, Level, LEVEL_STEP};

/// The current settings, as the view reads them.
#[derive(Resource, Clone, Copy, Default)]
pub struct Settings(pub Options);

/// The settings stand farther back than the other interface screens, leaving
/// the full set of choices in one comfortable view.
pub(super) const SETTINGS_DISTANCE: f32 = 1.45;
#[cfg(test)]
const CANVAS: Vec2 = Vec2::new(
    1600.0,
    if cfg!(feature = "steam-frame") {
        1650.0
    } else {
        1400.0
    },
);
#[cfg(test)]
const METERS: Vec2 = Vec2::new(
    1.6,
    if cfg!(feature = "steam-frame") {
        1.65
    } else {
        1.4
    },
);
/// The panel and the controls inside it.
#[derive(Resource, Default)]
pub struct SettingsPanel {
    root: Option<Entity>,
    language_panel: Option<Entity>,
    options_panel: Option<Entity>,
    /// Every language cube, its label, and the language hitting it picks.
    buttons: Vec<(Entity, Entity, Language)>,
    /// Every render-scale cube, its label, and the scale hitting it picks.
    scales: Vec<(Entity, Entity, RenderScale)>,
    /// Every foveation choice's cube and label (Steam Frame only).
    #[cfg(feature = "steam-frame")]
    foveation: Vec<(Entity, Entity, Foveation)>,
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

    #[cfg(test)]
    pub(crate) fn panels(&self) -> Option<(Entity, Entity)> {
        Some((self.language_panel?, self.options_panel?))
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
    #[cfg(feature = "steam-frame")]
    let doc = crate::assets::prefabs::panels::settings_frame::prefab();
    #[cfg(not(feature = "steam-frame"))]
    let doc = crate::assets::prefabs::panels::settings::prefab();
    let Some((
        root,
        (language_panel, options_panel, buttons, controls, (action_controls, close_button)),
    )) = panel::load(world, doc, |p| {
        p.translate("title", i18n::Key::Settings)?;
        Ok((
            p.entity("languages")?,
            p.entity("options")?,
            language::bind(p)?,
            options::bind(p)?,
            actions::bind(p)?,
        ))
    })
    else {
        return;
    };
    let settings = *world.resource::<Settings>();
    panel::in_front_at(world, root, SETTINGS_DISTANCE);
    super::block_ui::open(world, root);
    {
        let mut panel = world.resource_mut::<SettingsPanel>();
        panel.root = Some(root);
        panel.language_panel = Some(language_panel);
        panel.options_panel = Some(options_panel);
        panel.buttons = buttons;
        panel.scales = controls.scales;
        #[cfg(feature = "steam-frame")]
        {
            panel.foveation = controls.foveation;
        }
        panel.levels = controls.levels;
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
    panel.language_panel = None;
    panel.options_panel = None;
    panel.buttons.clear();
    panel.scales.clear();
    #[cfg(feature = "steam-frame")]
    panel.foveation.clear();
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
    #[cfg(feature = "steam-frame")]
    let foveation = world.resource::<SettingsPanel>().foveation.clone();
    #[cfg(not(feature = "steam-frame"))]
    let foveation: Vec<(Entity, Entity, Foveation)> = Vec::new();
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
        } else if let Some((_, _, choice)) =
            foveation.iter().find(|(button, _, _)| *button == pressed)
        {
            if apply_foveation(&mut world.resource_mut::<Settings>().0, *choice) {
                changed = true;
                apply_live_foveation(world, *choice);
                log::debug!("settings: foveation -> {}", choice.name());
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
    let changed = options.xr_render_scale != scale;
    options.xr_render_scale = scale;
    changed
}

/// Pick whether the Steam Frame runtime uses foveated rendering.
fn apply_foveation(options: &mut Options, choice: Foveation) -> bool {
    let changed = options.foveation != choice;
    options.foveation = choice;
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

/// Apply the saved or newly chosen foveation setting to the active XR backend.
///
/// Before a session exists this becomes its initial profile; during play the
/// runtime switches the profile without recreating the session.
pub(crate) fn apply_live_foveation(world: &mut World, choice: Foveation) {
    let Some(mut runtime) = world.get_resource_mut::<draclyn::XrRuntime>() else {
        return;
    };
    let level = match choice {
        Foveation::Disabled => None,
        Foveation::Low => Some(draclyn::XrFoveationLevel::Low),
        Foveation::Medium => Some(draclyn::XrFoveationLevel::Medium),
        Foveation::High => Some(draclyn::XrFoveationLevel::High),
    };
    let config = level.map(|level| draclyn::XrFoveationConfig {
        level,
        tracking: draclyn::XrFoveationTracking::EyeTracked,
        dynamic: false,
    });
    if let Err(error) = runtime.set_foveation(config) {
        log::warn!(
            "settings: could not apply foveation {}: {error}",
            choice.name()
        );
    }
}

/// Label every control, marking the language that is in force and reading every
/// level back.
fn refresh(world: &mut World, options: &Options) {
    let speaking = i18n::language_of(world);
    let (mut writes, levels): (Vec<(Entity, String)>, Vec<LevelControl>) = {
        let panel = world.resource::<SettingsPanel>();
        let mut writes: Vec<(Entity, String)> = panel
            .buttons
            .iter()
            .map(|(_, label, language)| {
                let key = i18n::language_name(*language);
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
            let text = if options.xr_render_scale == *scale {
                format!("- {value} -")
            } else {
                value
            };
            (*label, text)
        }));
        (writes, panel.levels.clone())
    };
    #[cfg(feature = "steam-frame")]
    let foveation = world.resource::<SettingsPanel>().foveation.clone();
    #[cfg(not(feature = "steam-frame"))]
    let foveation: Vec<(Entity, Entity, Foveation)> = Vec::new();
    writes.extend(foveation.iter().map(|(_, label, choice)| {
        let text = i18n::foveation_name(*choice).tr(speaking).into_owned();
        let text = if options.foveation == *choice {
            format!("- {text} -")
        } else {
            text
        };
        (*label, text)
    }));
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
    let languages = world.resource::<SettingsPanel>().buttons.clone();
    for (cube, _, language) in languages {
        style_choice(world, cube, options.language == language);
    }
    for (cube, _, scale) in scales {
        style_choice(world, cube, options.xr_render_scale == scale);
    }
    for (cube, _, choice) in foveation {
        style_choice(world, cube, options.foveation == choice);
    }
    let actions = world.resource::<SettingsPanel>().actions;
    actions::refresh(world, actions);
}

/// The selected choice is green. Deselecting restores its authored colour.
fn style_choice(world: &mut World, cube: Entity, selected: bool) {
    let color = if selected {
        UI_POSITIVE_COLOR
    } else if let Some(button) = world.get::<project_components::panels::PanelButton>(cube) {
        let [r, g, b] = button.style.color;
        draclyn::Color::rgb(r, g, b)
    } else {
        UI_CONFIGURE_COLOR
    };
    if let Some(mut mesh) = world.get_mut::<draclyn::Mesh3D>(cube) {
        mesh.color = color;
    }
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
