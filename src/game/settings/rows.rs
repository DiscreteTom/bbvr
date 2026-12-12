//! The settings panel's rows and the shootable cubes that operate them.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Color, PanelBuilder, ProgressBarBuilder, SpriteTexture, UiNode};

use crate::game::block_ui;
use crate::game::i18n::{self, Key};
use crate::game::tuning::{UI_CONFIGURE_COLOR, UI_NEGATIVE_COLOR, UI_POSITIVE_COLOR};
#[cfg(feature = "steam-frame")]
use crate::sim::options::Foveation;
use crate::sim::options::{Language, RenderScale};
use crate::sim::Options;

use super::level::Level;
use super::{
    LevelControl, CANVAS, CHOICE_GAP, CONTROL_LEFT, CONTROL_RIGHT, LEVEL_MINUS_LABEL_X,
    LEVEL_MINUS_X, LEVEL_PLUS_LABEL_X, LEVEL_PLUS_X, LEVEL_PROGRESS_HEIGHT, LEVEL_PROGRESS_WIDTH,
    LEVEL_PROGRESS_X, LEVEL_SIGN_SIZE, METERS, ROW_STEP, ROW_TOP, TITLE_HEIGHT, TITLE_TOP,
};

pub(super) struct RowControls {
    pub(super) buttons: Vec<(Entity, Entity, Language)>,
    pub(super) scales: Vec<(Entity, Entity, RenderScale)>,
    #[cfg(feature = "steam-frame")]
    pub(super) foveation: Vec<(Entity, Entity, Foveation)>,
    pub(super) levels: Vec<LevelControl>,
}

enum Row {
    Choices(Key, Vec<Language>),
    RenderScale(Key),
    #[cfg(feature = "steam-frame")]
    Foveation(Key),
    Level(Key, Level),
}

impl Row {
    fn title(&self) -> Key {
        match self {
            Row::Choices(key, _) | Row::RenderScale(key) => *key,
            #[cfg(feature = "steam-frame")]
            Row::Foveation(key) => *key,
            Row::Level(key, _) => *key,
        }
    }
}

fn choice_center_x(slot: usize, count: usize) -> f32 {
    let count = count.max(1) as f32;
    let width = (CONTROL_RIGHT - CONTROL_LEFT - CHOICE_GAP * (count - 1.0)) / count;
    CONTROL_LEFT + width * 0.5 + slot as f32 * (width + CHOICE_GAP)
}

fn choice_center(slot: usize, count: usize, y: f32) -> draclyn::Vec2 {
    const PER_ROW: usize = 4;
    if count <= PER_ROW {
        return draclyn::Vec2::new(choice_center_x(slot, count), y + 24.0);
    }
    let row = slot / PER_ROW;
    let first = row * PER_ROW;
    let in_row = (count - first).min(PER_ROW);
    draclyn::Vec2::new(
        choice_center_x(slot - first, in_row),
        y + 22.0 + row as f32 * 92.0,
    )
}

pub(super) fn spawn(
    world: &mut World,
    root: Entity,
    settings: &Options,
    tile: &SpriteTexture,
) -> RowControls {
    PanelBuilder::new()
        .fill(Color::rgba(0.05, 0.06, 0.09, 0.97))
        .corner_radius(24.0)
        .border(Color::rgba(0.26, 0.32, 0.42, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    crate::game::panel::translated_label(
        world,
        root,
        Key::Settings,
        UiNode::bar(draclyn::Vec2::new(CANVAS.x, TITLE_HEIGHT), TITLE_TOP),
        52.0,
        Color::WHITE,
    );

    let mut rows = vec![
        Row::Choices(Key::LanguageRow, Language::ALL.to_vec()),
        Row::RenderScale(Key::RenderScaleRow),
    ];
    #[cfg(feature = "steam-frame")]
    rows.push(Row::Foveation(Key::FoveationRow));
    rows.extend([
        Row::Level(Key::HapticsRow, Level::Haptics),
        Row::Level(Key::MusicRow, Level::Music),
        Row::Level(Key::EffectsRow, Level::Effects),
    ]);

    let mut buttons = Vec::new();
    let mut scales = Vec::new();
    #[cfg(feature = "steam-frame")]
    let mut foveation = Vec::new();
    let mut levels = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let y = ROW_TOP + index as f32 * ROW_STEP;
        crate::game::panel::translated_label(
            world,
            root,
            row.title(),
            UiNode::at(draclyn::Vec2::new(80.0, y), draclyn::Vec2::new(430.0, 40.0)),
            28.0,
            Color::rgb(0.86, 0.90, 0.98),
        );
        match row {
            Row::Choices(_, choices) => {
                for (slot, language) in choices.iter().enumerate() {
                    let button = block_ui::button(
                        world,
                        root,
                        block_ui::local(
                            CANVAS,
                            METERS,
                            choice_center(slot, choices.len(), y),
                            0.08,
                        ),
                        tile,
                        i18n::language_name(*language),
                    );
                    world
                        .entity_mut(button.label)
                        .remove::<draclyn::Translated<Key>>();
                    buttons.push((button.cube, button.label, *language));
                }
            }
            Row::RenderScale(_) => {
                for (slot, scale) in RenderScale::ALL.iter().enumerate() {
                    let button = block_ui::button_with_text(
                        world,
                        root,
                        block_ui::local(
                            CANVAS,
                            METERS,
                            draclyn::Vec2::new(
                                choice_center_x(slot, RenderScale::ALL.len()),
                                y + 24.0,
                            ),
                            0.08,
                        ),
                        tile,
                        &format!("{}%", scale.percent()),
                        UI_CONFIGURE_COLOR,
                    );
                    scales.push((button.cube, button.label, *scale));
                }
            }
            #[cfg(feature = "steam-frame")]
            Row::Foveation(_) => {
                for (slot, choice) in Foveation::ALL.iter().enumerate() {
                    let button = block_ui::button(
                        world,
                        root,
                        block_ui::local(
                            CANVAS,
                            METERS,
                            draclyn::Vec2::new(
                                choice_center_x(slot, Foveation::ALL.len()),
                                y + 24.0,
                            ),
                            0.08,
                        ),
                        tile,
                        i18n::foveation_name(*choice),
                    );
                    foveation.push((button.cube, button.label, *choice));
                }
            }
            Row::Level(_, level) => {
                let value = level.of(settings);
                let minus = block_ui::button_with_text(
                    world,
                    root,
                    block_ui::local(
                        CANVAS,
                        METERS,
                        draclyn::Vec2::new(LEVEL_MINUS_X, y + 24.0),
                        0.08,
                    ),
                    tile,
                    "",
                    UI_NEGATIVE_COLOR,
                );
                let plus = block_ui::button_with_text(
                    world,
                    root,
                    block_ui::local(
                        CANVAS,
                        METERS,
                        draclyn::Vec2::new(LEVEL_PLUS_X, y + 24.0),
                        0.08,
                    ),
                    tile,
                    "",
                    UI_POSITIVE_COLOR,
                );
                let minus_label = crate::game::panel::label(
                    world,
                    root,
                    "-",
                    UiNode::at(
                        draclyn::Vec2::new(LEVEL_MINUS_LABEL_X - LEVEL_SIGN_SIZE.x * 0.5, y + 4.0),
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
                            draclyn::Vec2::new(LEVEL_PROGRESS_X, y + 10.0),
                            draclyn::Vec2::new(LEVEL_PROGRESS_WIDTH, LEVEL_PROGRESS_HEIGHT),
                        ),
                        Some(root),
                    );
                let plus_label = crate::game::panel::label(
                    world,
                    root,
                    "+",
                    UiNode::at(
                        draclyn::Vec2::new(LEVEL_PLUS_LABEL_X - LEVEL_SIGN_SIZE.x * 0.5, y + 4.0),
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
    RowControls {
        buttons,
        scales,
        #[cfg(feature = "steam-frame")]
        foveation,
        levels,
    }
}
