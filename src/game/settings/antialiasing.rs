//! Translation from BBVR's saved anti-aliasing choice to Draclyn's renderer
//! request.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{
    AlphaToCoverage, AntiAliasingSettings, Mesh3D, MsaaQuality, ScreenSpaceAa, TemporalAa, UiText,
};
#[cfg(any(feature = "pico", feature = "steam-frame"))]
use draclyn::{SpriteTexture, Vec2};

#[cfg(any(feature = "pico", feature = "steam-frame"))]
use crate::game::i18n::Key;
use crate::game::tuning::{UI_CONFIGURE_COLOR, UI_POSITIVE_COLOR};
use crate::sim::options::AntiAliasingMode;
use crate::sim::Options;

/// One anti-aliasing cube and the label under it.
#[derive(Clone, Copy)]
pub(super) struct Control {
    pub(super) cube: Entity,
    pub(super) label: Entity,
    pub(super) mode: AntiAliasingMode,
}

/// The anti-aliasing row's translated heading.
#[cfg(any(feature = "pico", feature = "steam-frame"))]
pub(super) fn row() -> super::Row {
    super::Row::AntiAliasing(Key::AntiAliasingRow)
}

/// Spawn one cube per Draclyn mode on the row at `y`.
#[cfg(any(feature = "pico", feature = "steam-frame"))]
pub(super) fn spawn(world: &mut World, root: Entity, y: f32, tile: &SpriteTexture) -> Vec<Control> {
    let count = AntiAliasingMode::ALL.len();
    AntiAliasingMode::ALL
        .iter()
        .enumerate()
        .map(|(slot, mode)| {
            let button = super::super::block_ui::button_with_text(
                world,
                root,
                super::super::block_ui::local(
                    super::CANVAS,
                    super::METERS,
                    Vec2::new(super::choice_center_x(slot, count), y + 24.0),
                    0.08,
                ),
                tile,
                mode.label(),
                UI_CONFIGURE_COLOR,
            );
            Control {
                cube: button.cube,
                label: button.label,
                mode: *mode,
            }
        })
        .collect()
}

/// The mode selected by this press, if it was one of this row's cubes.
pub(super) fn pressed(controls: &[Control], pressed: Entity) -> Option<AntiAliasingMode> {
    controls
        .iter()
        .find(|control| control.cube == pressed)
        .map(|control| control.mode)
}

/// Save and apply one mode. Returns whether it changed anything.
pub(super) fn choose(world: &mut World, mode: AntiAliasingMode) -> bool {
    let changed = {
        let mut settings = world.resource_mut::<super::Settings>();
        let changed = settings.0.anti_aliasing != mode;
        settings.0.anti_aliasing = mode;
        changed
    };
    if changed {
        apply(world, mode);
    }
    changed
}

/// Mark the selected mode and write the compact labels back.
pub(super) fn refresh(world: &mut World, options: &Options) {
    let controls = world
        .resource::<super::SettingsPanel>()
        .antialiasing
        .clone();
    for control in controls {
        let content = if options.anti_aliasing == control.mode {
            format!("- {} -", control.mode.label())
        } else {
            control.mode.label().to_string()
        };
        if let Some(mut text) = world.get_mut::<UiText>(control.label) {
            if text.content != content {
                text.content = content;
            }
        }
        let color = if options.anti_aliasing == control.mode {
            UI_POSITIVE_COLOR
        } else {
            UI_CONFIGURE_COLOR
        };
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(control.cube) {
            mesh.color = color;
        }
    }
}

/// Request one engine mode and apply it to an active XR session immediately.
pub(super) fn apply(world: &mut World, mode: AntiAliasingMode) {
    let requested = settings_for(mode);
    if let Some(mut settings) = world.get_resource_mut::<AntiAliasingSettings>() {
        *settings = requested;
    }
    if let Some(mut runtime) = world.get_resource_mut::<draclyn::XrRuntime>() {
        runtime.set_anti_aliasing(requested);
    }
    log::info!("settings: anti-aliasing -> {}", mode.name());
}

fn settings_for(mode: AntiAliasingMode) -> AntiAliasingSettings {
    match mode {
        AntiAliasingMode::Off => AntiAliasingSettings::default(),
        AntiAliasingMode::Msaa2 => AntiAliasingSettings {
            msaa: MsaaQuality::Sample2,
            ..Default::default()
        },
        AntiAliasingMode::Msaa4 => AntiAliasingSettings {
            msaa: MsaaQuality::Sample4,
            ..Default::default()
        },
        AntiAliasingMode::Msaa8 => AntiAliasingSettings {
            msaa: MsaaQuality::Sample8,
            ..Default::default()
        },
        AntiAliasingMode::Fxaa => AntiAliasingSettings {
            screen_space: ScreenSpaceAa::Fxaa,
            ..Default::default()
        },
        AntiAliasingMode::Smaa => AntiAliasingSettings {
            screen_space: ScreenSpaceAa::Smaa,
            ..Default::default()
        },
        AntiAliasingMode::Taa => AntiAliasingSettings {
            msaa: MsaaQuality::Off,
            screen_space: ScreenSpaceAa::Off,
            temporal: TemporalAa {
                enabled: true,
                reset_requested: true,
            },
            alpha_to_coverage: AlphaToCoverage::Off,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_requests_its_own_draclyn_mode() {
        let modes = AntiAliasingMode::ALL.map(|mode| (mode, settings_for(mode)));

        for (mode, settings) in modes {
            match mode {
                AntiAliasingMode::Off => {
                    assert_eq!(settings, AntiAliasingSettings::default());
                }
                AntiAliasingMode::Msaa2 => {
                    assert_eq!(settings.msaa, MsaaQuality::Sample2);
                }
                AntiAliasingMode::Msaa4 => {
                    assert_eq!(settings.msaa, MsaaQuality::Sample4);
                }
                AntiAliasingMode::Msaa8 => {
                    assert_eq!(settings.msaa, MsaaQuality::Sample8);
                }
                AntiAliasingMode::Fxaa => {
                    assert_eq!(settings.screen_space, ScreenSpaceAa::Fxaa);
                }
                AntiAliasingMode::Smaa => {
                    assert_eq!(settings.screen_space, ScreenSpaceAa::Smaa);
                }
                AntiAliasingMode::Taa => {
                    assert!(settings.temporal.enabled);
                    assert!(settings.temporal.reset_requested);
                    assert_eq!(settings.msaa, MsaaQuality::Off);
                    assert_eq!(settings.screen_space, ScreenSpaceAa::Off);
                }
            }
        }
    }
}
