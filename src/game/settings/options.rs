//! The settings page's presentation and comfort controls.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Color, ProgressBarBuilder, SpriteTexture, UiNode, Vec2};

use crate::game::tuning::{UI_CONFIGURE_COLOR, UI_NEGATIVE_COLOR, UI_POSITIVE_COLOR};
use crate::game::{block_ui, i18n, panel};
#[cfg(feature = "steam-frame")]
use crate::sim::options::Foveation;
use crate::sim::options::RenderScale;
use crate::sim::Options;

use super::level::Level;
use super::{
    LevelControl, CANVAS, LEVEL_MINUS_LABEL_X, LEVEL_MINUS_X, LEVEL_PLUS_LABEL_X, LEVEL_PLUS_X,
    LEVEL_PROGRESS_HEIGHT, LEVEL_PROGRESS_WIDTH, LEVEL_PROGRESS_X, LEVEL_SIGN_SIZE, METERS,
    OPTIONS_PANEL_X, PANEL_WIDTH,
};

pub(super) struct OptionControls {
    pub(super) scales: Vec<(Entity, Entity, RenderScale)>,
    #[cfg(feature = "steam-frame")]
    pub(super) foveation: Vec<(Entity, Entity, Foveation)>,
    pub(super) levels: Vec<LevelControl>,
}

#[cfg(feature = "steam-frame")]
const FOVEATION_TITLE_TOP: f32 = 560.0;
#[cfg(feature = "steam-frame")]
const FOVEATION_CHOICE_TOP: f32 = 660.0;
#[cfg(feature = "steam-frame")]
const FOVEATION_CHOICE_STEP: f32 = 180.0;
#[cfg(feature = "steam-frame")]
const LEVEL_TOPS: [f32; 3] = [920.0, 1100.0, 1280.0];
#[cfg(not(feature = "steam-frame"))]
const LEVEL_TOPS: [f32; 3] = [560.0, 750.0, 940.0];
const RENDER_SCALE_TOP: f32 = 300.0;
const RENDER_SCALE_ROW_STEP: f32 = 180.0;

pub(super) fn spawn(
    world: &mut World,
    root: Entity,
    settings: &Options,
    tile: &SpriteTexture,
) -> OptionControls {
    section_title(world, root, i18n::Key::RenderScaleRow, 180.0);
    let scales = RenderScale::ALL
        .iter()
        .enumerate()
        .map(|(slot, scale)| {
            let column = slot % 3;
            let row = slot / 3;
            let button = block_ui::button_with_text(
                world,
                root,
                block_ui::local(
                    CANVAS,
                    METERS,
                    Vec2::new(
                        OPTIONS_PANEL_X + PANEL_WIDTH * [0.2, 0.5, 0.8][column],
                        RENDER_SCALE_TOP + row as f32 * RENDER_SCALE_ROW_STEP,
                    ),
                    0.08,
                ),
                tile,
                &format!("{}%", scale.percent()),
                UI_CONFIGURE_COLOR,
            );
            (button.cube, button.label, *scale)
        })
        .collect();

    #[cfg(feature = "steam-frame")]
    let foveation = {
        section_title(world, root, i18n::Key::FoveationRow, FOVEATION_TITLE_TOP);
        Foveation::ALL
            .iter()
            .enumerate()
            .map(|(slot, choice)| {
                let button = block_ui::button(
                    world,
                    root,
                    block_ui::local(
                        CANVAS,
                        METERS,
                        Vec2::new(
                            OPTIONS_PANEL_X + PANEL_WIDTH * [0.35, 0.65][slot % 2],
                            FOVEATION_CHOICE_TOP + (slot / 2) as f32 * FOVEATION_CHOICE_STEP,
                        ),
                        0.08,
                    ),
                    tile,
                    i18n::foveation_name(*choice),
                );
                (button.cube, button.label, *choice)
            })
            .collect()
    };

    let levels = [
        (i18n::Key::HapticsRow, Level::Haptics),
        (i18n::Key::MusicRow, Level::Music),
        (i18n::Key::EffectsRow, Level::Effects),
    ]
    .into_iter()
    .zip(LEVEL_TOPS)
    .map(|((title, level), top)| spawn_level(world, root, settings, tile, title, level, top))
    .collect();

    OptionControls {
        scales,
        #[cfg(feature = "steam-frame")]
        foveation,
        levels,
    }
}

fn section_title(world: &mut World, root: Entity, key: i18n::Key, top: f32) {
    panel::translated_label(
        world,
        root,
        key,
        UiNode::at(
            Vec2::new(OPTIONS_PANEL_X + 30.0, top),
            Vec2::new(PANEL_WIDTH - 60.0, 44.0),
        ),
        28.0,
        Color::rgb(0.86, 0.90, 0.98),
    );
}

fn spawn_level(
    world: &mut World,
    root: Entity,
    settings: &Options,
    tile: &SpriteTexture,
    title: i18n::Key,
    level: Level,
    top: f32,
) -> LevelControl {
    section_title(world, root, title, top);
    let value = level.of(settings);
    let controls_y = top + 60.0;
    let minus = block_ui::button_with_text(
        world,
        root,
        block_ui::local(CANVAS, METERS, Vec2::new(LEVEL_MINUS_X, controls_y), 0.08),
        tile,
        "",
        UI_NEGATIVE_COLOR,
    );
    let plus = block_ui::button_with_text(
        world,
        root,
        block_ui::local(CANVAS, METERS, Vec2::new(LEVEL_PLUS_X, controls_y), 0.08),
        tile,
        "",
        UI_POSITIVE_COLOR,
    );
    let minus_label = panel::label(
        world,
        root,
        "-",
        UiNode::at(
            Vec2::new(
                LEVEL_MINUS_LABEL_X - LEVEL_SIGN_SIZE.x * 0.5,
                controls_y - 20.0,
            ),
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
                Vec2::new(LEVEL_PROGRESS_X, controls_y - 14.0),
                Vec2::new(LEVEL_PROGRESS_WIDTH, LEVEL_PROGRESS_HEIGHT),
            ),
            Some(root),
        );
    let plus_label = panel::label(
        world,
        root,
        "+",
        UiNode::at(
            Vec2::new(
                LEVEL_PLUS_LABEL_X - LEVEL_SIGN_SIZE.x * 0.5,
                controls_y - 20.0,
            ),
            LEVEL_SIGN_SIZE,
        ),
        36.0,
        UI_POSITIVE_COLOR,
    );
    LevelControl {
        minus,
        plus,
        minus_label,
        plus_label,
        level,
        progress,
    }
}
