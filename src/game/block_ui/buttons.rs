//! Building, colouring, showing and hiding the shootable block controls.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Color, I18nKey, SpriteTexture, Translated, Vec2, Vec3, Visibility};

use super::BlockButton;
use crate::game::i18n::Key;
use crate::game::menu_cube::{self, CubeVisual, LabelStyle};
use crate::game::tuning::{
    block_size, UI_ARCADE_COLOR, UI_CONFIGURE_COLOR, UI_CREDITS_COLOR, UI_DESTRUCTIVE_COLOR,
    UI_ENDLESS_COLOR, UI_FEATURE_COLOR, UI_INFO_COLOR, UI_LANGUAGE_EN_COLOR, UI_LANGUAGE_ZH_COLOR,
    UI_NAVIGATION_COLOR, UI_NEGATIVE_COLOR, UI_POSITIVE_COLOR, UI_PRIMARY_COLOR, UI_REWARD_COLOR,
};

const LABEL_CANVAS: Vec2 = Vec2::new(640.0, 112.0);
const LABEL_METERS: Vec2 = Vec2::new(0.42, 0.0735);
const LABEL_FONT: f32 = 46.0;
const SMALL_LABEL_CANVAS: Vec2 = Vec2::new(192.0, 112.0);
const SMALL_LABEL_METERS: Vec2 = Vec2::new(0.126, 0.0735);
const PAIRED_LABEL_CANVAS: Vec2 = Vec2::new(320.0, 112.0);
const PAIRED_LABEL_METERS: Vec2 = Vec2::new(0.21, 0.0735);
const LABEL_DROP: f32 = 0.075;
const BUTTON_DEPTH: f32 = 0.07;

/// The parts of a spawned control a screen may need to keep.
#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub cube: Entity,
    /// The engine text entity.
    pub label: Entity,
    /// The world presenter that carries the text.
    pub presenter: Entity,
    pub hp: [Entity; 3],
}

/// Spawn a one-hit-point cube and a translated text label.
pub fn button(
    world: &mut World,
    root: Entity,
    at: Vec3,
    tile: &SpriteTexture,
    label: Key,
) -> Button {
    let text = label.tr(crate::game::i18n::language_of(world));
    let color = action_color(label);
    let cube = spawn_control(world, root, at, &text, label_style(true, color), tile);
    world.entity_mut(cube.label_text).insert(Translated(label));
    button_from(cube)
}

/// Spawn a translated one-hit-point cube with a label sized for a short word.
///
/// This is for controls near a panel edge, where the wide label used by a
/// full action name would run beyond the backdrop.
pub fn compact_button(
    world: &mut World,
    root: Entity,
    at: Vec3,
    tile: &SpriteTexture,
    label: Key,
) -> Button {
    let text = label.tr(crate::game::i18n::language_of(world));
    let cube = spawn_control(
        world,
        root,
        at,
        &text,
        label_style(false, action_color(label)),
        tile,
    );
    world.entity_mut(cube.label_text).insert(Translated(label));
    button_from(cube)
}

/// Spawn a translated action cube with a medium label for a side-by-side pair.
pub fn paired_button(
    world: &mut World,
    root: Entity,
    at: Vec3,
    tile: &SpriteTexture,
    label: Key,
) -> Button {
    let text = label.tr(crate::game::i18n::language_of(world));
    let cube = spawn_control(
        world,
        root,
        at,
        &text,
        LabelStyle {
            color: action_color(label),
            canvas: PAIRED_LABEL_CANVAS,
            meters: PAIRED_LABEL_METERS,
            font_size: 40.0,
            drop: LABEL_DROP,
            depth: BUTTON_DEPTH,
        },
        tile,
    );
    world.entity_mut(cube.label_text).insert(Translated(label));
    button_from(cube)
}

/// Spawn a control whose text is written by its screen and refreshed in place.
pub fn button_with_text(
    world: &mut World,
    root: Entity,
    at: Vec3,
    tile: &SpriteTexture,
    text: &str,
    color: Color,
) -> Button {
    button_from(spawn_control(
        world,
        root,
        at,
        text,
        label_style(false, color),
        tile,
    ))
}

/// The colour a command wears on every shootable screen.
///
/// This is semantic rather than decorative: green continues, blue starts,
/// gold rewards, slate navigates and red leaves or destroys.
pub fn action_color(key: Key) -> Color {
    match key {
        Key::Tutorial => UI_POSITIVE_COLOR,
        Key::ArcadeMode => UI_ARCADE_COLOR,
        Key::EndlessMode => UI_ENDLESS_COLOR,
        Key::Gallery => UI_FEATURE_COLOR,
        Key::Continue | Key::PlayAgain => UI_POSITIVE_COLOR,
        Key::StartGame => UI_PRIMARY_COLOR,
        Key::Help => UI_INFO_COLOR,
        Key::Leaderboard => UI_REWARD_COLOR,
        Key::Settings => UI_CONFIGURE_COLOR,
        Key::Credits => UI_CREDITS_COLOR,
        Key::Back | Key::BackToMenu => UI_NAVIGATION_COLOR,
        Key::Quit | Key::ClearSave | Key::ConfirmClearSave => UI_DESTRUCTIVE_COLOR,
        Key::ResetSettings | Key::ConfirmResetSettings => UI_NEGATIVE_COLOR,
        Key::LanguageEnglish => UI_LANGUAGE_EN_COLOR,
        Key::LanguageChinese => UI_LANGUAGE_ZH_COLOR,
        Key::LanguageRussian
        | Key::LanguageSpanish
        | Key::LanguagePortuguese
        | Key::LanguageJapanese
        | Key::LanguageKorean
        | Key::LanguageGerman
        | Key::LanguageItalian => UI_CONFIGURE_COLOR,
        _ => UI_INFO_COLOR,
    }
}

/// Take a menu control, its word, and its three hit-point readouts away.
pub fn remove_button(world: &mut World, button: Button) {
    menu_cube::remove(world, button.cube, button.presenter, button.hp);
}

/// Show or hide every part of a control, and take a hidden control out of the
/// interface's aim and shot queries.
pub fn set_button_visible(world: &mut World, button: Button, visible: bool) {
    let visual = world.get::<CubeVisual>(button.cube).copied();
    let cube = &mut world.entity_mut(button.cube);
    if visible {
        cube.remove::<Visibility>();
        if let Some(visual) = visual {
            cube.insert(BlockButton(visual));
        }
    } else {
        cube.remove::<BlockButton>();
        cube.insert(Visibility::Hidden);
    }
    for entity in std::iter::once(button.presenter).chain(button.hp) {
        let mut entity = world.entity_mut(entity);
        if visible {
            entity.remove::<Visibility>();
        } else {
            entity.insert(Visibility::Hidden);
        }
    }
}

fn spawn_control(
    world: &mut World,
    root: Entity,
    at: Vec3,
    text: &str,
    style: LabelStyle,
    tile: &SpriteTexture,
) -> CubeVisual {
    let visual = menu_cube::spawn(world, root, at, text, block_size(), style, tile.clone());
    world.entity_mut(visual.entity).insert(BlockButton(visual));
    visual
}

fn label_style(wide: bool, color: Color) -> LabelStyle {
    if wide {
        LabelStyle {
            color,
            canvas: LABEL_CANVAS,
            meters: LABEL_METERS,
            font_size: LABEL_FONT,
            drop: LABEL_DROP,
            depth: BUTTON_DEPTH,
        }
    } else {
        LabelStyle {
            color,
            canvas: SMALL_LABEL_CANVAS,
            meters: SMALL_LABEL_METERS,
            font_size: LABEL_FONT,
            drop: LABEL_DROP,
            depth: BUTTON_DEPTH,
        }
    }
}

fn button_from(cube: CubeVisual) -> Button {
    Button {
        cube: cube.entity,
        label: cube.label_text,
        presenter: cube.label,
        hp: cube.hp,
    }
}
