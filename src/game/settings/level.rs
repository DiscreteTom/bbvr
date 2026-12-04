//! The ten-percent value grid used by the settings levels.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Color, ProgressBar, ProgressBarBuilder, SpriteTexture, UiNode, Vec2, Visibility};

use crate::game::panel;
use crate::game::tuning::{UI_NEGATIVE_COLOR, UI_POSITIVE_COLOR};
use crate::sim::Options;

/// How far one hit of a level's minus or plus cube moves it.
pub(super) const LEVEL_STEP: f32 = 0.10;
const MINUS_X: f32 = 560.0;
const MINUS_LABEL_X: f32 = 680.0;
const PROGRESS_X: f32 = 760.0;
const PROGRESS_WIDTH: f32 = 480.0;
const PROGRESS_HEIGHT: f32 = 28.0;
const PLUS_LABEL_X: f32 = 1320.0;
const PLUS_X: f32 = 1440.0;
const SIGN_SIZE: Vec2 = Vec2::new(40.0, 40.0);

/// One minus/plus pair and the bar it changes.
#[derive(Clone, Copy)]
pub(super) struct Control {
    pub(super) minus: super::super::block_ui::Button,
    pub(super) plus: super::super::block_ui::Button,
    pub(super) minus_label: Entity,
    pub(super) plus_label: Entity,
    pub(super) level: Level,
    pub(super) progress: Entity,
}

/// Spawn a level row at `y`.
pub(super) fn spawn(
    world: &mut World,
    root: Entity,
    y: f32,
    tile: &SpriteTexture,
    options: &Options,
    level: Level,
) -> Control {
    let value = level.of(options);
    let minus = super::super::block_ui::button_with_text(
        world,
        root,
        super::super::block_ui::local(
            super::CANVAS,
            super::METERS,
            Vec2::new(MINUS_X, y + 24.0),
            0.08,
        ),
        tile,
        "",
        UI_NEGATIVE_COLOR,
    );
    let plus = super::super::block_ui::button_with_text(
        world,
        root,
        super::super::block_ui::local(
            super::CANVAS,
            super::METERS,
            Vec2::new(PLUS_X, y + 24.0),
            0.08,
        ),
        tile,
        "",
        UI_POSITIVE_COLOR,
    );
    let minus_label = panel::label(
        world,
        root,
        "-",
        UiNode::at(
            Vec2::new(MINUS_LABEL_X - SIGN_SIZE.x * 0.5, y + 4.0),
            SIGN_SIZE,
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
                Vec2::new(PROGRESS_X, y + 10.0),
                Vec2::new(PROGRESS_WIDTH, PROGRESS_HEIGHT),
            ),
            Some(root),
        );
    let plus_label = panel::label(
        world,
        root,
        "+",
        UiNode::at(
            Vec2::new(PLUS_LABEL_X - SIGN_SIZE.x * 0.5, y + 4.0),
            SIGN_SIZE,
        ),
        36.0,
        UI_POSITIVE_COLOR,
    );
    Control {
        minus,
        plus,
        minus_label,
        plus_label,
        level,
        progress,
    }
}

/// Read the options back into every bar, sign and end-stop.
pub(super) fn refresh(world: &mut World, controls: &[Control], options: &Options) {
    for control in controls {
        let value = control.level.of(options);
        if let Some(mut progress) = world.get_mut::<ProgressBar>(control.progress) {
            progress.value = value;
        }
        super::super::block_ui::set_button_visible(world, control.minus, value > 0.0);
        super::super::block_ui::set_button_visible(world, control.plus, value < 1.0);
        set_label_visible(world, control.minus_label, value > 0.0);
        set_label_visible(world, control.plus_label, value < 1.0);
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

/// One of the panel's levels, and the option it sets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Level {
    Haptics,
    Music,
    Effects,
}

impl Level {
    /// What the options are holding for this level.
    pub(super) fn of(self, options: &Options) -> f32 {
        match self {
            Level::Haptics => options.haptics,
            Level::Music => options.music,
            Level::Effects => options.effects,
        }
    }

    /// Set the level. Returns whether it changed anything.
    pub(super) fn set(self, options: &mut Options, value: f32) -> bool {
        // The controls step in tenths, so keep the stored value on that grid;
        // repeated floating-point additions must not drift the save.
        let value = ((value.clamp(0.0, 1.0) * 10.0).round() / 10.0).clamp(0.0, 1.0);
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
    pub(super) fn name(self) -> &'static str {
        match self {
            Level::Haptics => "vibration",
            Level::Music => "music",
            Level::Effects => "effects",
        }
    }
}

/// A level as the panel reads it back: a percentage.
pub(super) fn percent(level: f32) -> String {
    format!("{}%", (level.clamp(0.0, 1.0) * 100.0).round() as i32)
}
