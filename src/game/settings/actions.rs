//! The settings screen's destructive actions.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{I18nKey, SpriteTexture, UiText};

use crate::game::i18n::{self, Key};
use crate::game::meta::{self, flush, Meta};
use crate::sim::{BallType, EnabledDevices, GunType};

/// A destructive action waiting for its second press.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Confirmation {
    ClearSave,
    ResetSettings,
}

/// The two action controls and the one awaiting confirmation.
#[derive(Clone, Copy, Default)]
pub(super) struct Actions {
    pub clear: Option<super::super::block_ui::Button>,
    pub reset: Option<super::super::block_ui::Button>,
    pub confirmation: Option<Confirmation>,
}

/// Spawn clear-save, reset-settings and back in one row at the panel's foot.
pub(super) fn spawn(world: &mut World, root: Entity, tile: &SpriteTexture) -> (Actions, Entity) {
    let at = |x| {
        super::super::block_ui::local(
            super::CANVAS,
            super::METERS,
            draclyn::Vec2::new(x, super::ACTIONS_Y),
            0.08,
        )
    };
    let clear = super::super::block_ui::paired_button(world, root, at(430.0), tile, Key::ClearSave);
    let reset =
        super::super::block_ui::paired_button(world, root, at(800.0), tile, Key::ResetSettings);
    let back = super::super::block_ui::paired_button(world, root, at(1170.0), tile, Key::Back);
    // These labels change into their confirmation wording, so they are written
    // by `refresh`, not by the engine's automatic key application.
    world
        .entity_mut(clear.label)
        .remove::<draclyn::Translated<Key>>();
    world
        .entity_mut(reset.label)
        .remove::<draclyn::Translated<Key>>();
    (
        Actions {
            clear: Some(clear),
            reset: Some(reset),
            confirmation: None,
        },
        back.cube,
    )
}

/// Handle one pressed control. Returns whether it was the way out.
pub(super) fn handle(
    world: &mut World,
    actions: &mut Actions,
    back: Option<Entity>,
    pressed: Entity,
) -> bool {
    if Some(pressed) == back {
        actions.confirmation = None;
        return true;
    }
    if actions.clear.is_some_and(|button| button.cube == pressed) {
        confirm_or_run(world, actions, Confirmation::ClearSave);
    } else if actions.reset.is_some_and(|button| button.cube == pressed) {
        confirm_or_run(world, actions, Confirmation::ResetSettings);
    } else if actions.confirmation.take().is_some() {
        refresh(world, *actions);
    }
    false
}

fn confirm_or_run(world: &mut World, actions: &mut Actions, action: Confirmation) {
    if actions.confirmation == Some(action) {
        actions.confirmation = None;
        match action {
            Confirmation::ClearSave => clear_save(world),
            Confirmation::ResetSettings => reset_settings(world),
        }
    } else {
        actions.confirmation = Some(action);
    }
    refresh(world, *actions);
}

fn clear_save(world: &mut World) {
    meta::clear_progress(world);
    if let Some(mut game) = world.get_resource_mut::<crate::game::components::Game>() {
        game.0.select_ball(BallType::Standard);
        game.0.devices = EnabledDevices::ALL;
    }
    super::super::balls::equip_live(world, BallType::Standard);
    super::super::spawn::apply_gun_type(world, GunType::Standard);
    super::super::notice::announce_save_cleared(world);
    log::info!("settings: save progress cleared");
}

fn reset_settings(world: &mut World) {
    let options = world.resource::<super::Settings>().0.reset_presentation();
    world.resource_mut::<super::Settings>().0 = options;
    {
        let mut meta = world.resource_mut::<Meta>();
        meta.profile.options = options;
        meta.dirty = true;
    }
    flush(world);
    super::apply_live_scale(world, options.render_scale);
    #[cfg(feature = "steam-frame")]
    super::apply_live_foveation(world, options.foveation);
    super::super::notice::announce_settings_reset(world);
    log::info!("settings: presentation settings reset; language kept");
}

/// Write the normal or confirmation words under both action cubes.
pub(super) fn refresh(world: &mut World, actions: Actions) {
    let language = i18n::language_of(world);
    let (Some(clear), Some(reset)) = (actions.clear, actions.reset) else {
        return;
    };
    let clear_key = if actions.confirmation == Some(Confirmation::ClearSave) {
        Key::ConfirmClearSave
    } else {
        Key::ClearSave
    };
    let reset_key = if actions.confirmation == Some(Confirmation::ResetSettings) {
        Key::ConfirmResetSettings
    } else {
        Key::ResetSettings
    };
    for (button, key) in [(clear, clear_key), (reset, reset_key)] {
        if let Some(mut text) = world.get_mut::<UiText>(button.label) {
            let wanted = key.tr(language);
            if text.content != wanted {
                text.content = wanted.into_owned();
            }
        }
    }
}
