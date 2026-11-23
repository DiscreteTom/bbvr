//! The settings screen: one cube per choice, a minus/plus pair per level, and
//! the choices stick.

mod actions;

use super::*;
use crate::game::i18n::{self, Key};
use crate::game::meta::Meta;

use crate::sim::options::Language;
use draclyn::ecs::prelude::World;
use draclyn::{App, Camera, Fs, I18n, I18nModule, InputModule, SceneModule, UiModule, Vec3};

fn settings_app() -> App {
    let mut app = App::new_frame_loop();
    app.add_module(SceneModule);
    app.add_module(UiModule);
    app.add_module(InputModule);
    app.add_module(I18nModule::<Key, Language>::default());
    app.world.spawn((
        Camera::default_3d(),
        Transform {
            translation: Vec3::new(0.0, 1.6, 0.0),
            ..Default::default()
        },
    ));
    app.world.insert_resource(Settings::default());
    app.world.insert_resource(SettingsPanel::default());
    app.world.insert_resource(Meta::default());
    app.world
        .insert_resource(crate::game::components::Aim::default());
    app
}

fn click(world: &mut World, entity: Entity) {
    crate::game::block_ui::press_for_test(world, entity);
    update(world);
}

#[test]
fn back_starts_the_screen_fade_before_closing_the_settings() {
    let mut app = settings_app();
    open(&mut app.world);
    app.world
        .insert_resource(crate::game::fade::Fade::settled(&app.world));
    let back = app
        .world
        .resource::<SettingsPanel>()
        .close
        .expect("a way out");

    click(&mut app.world, back);

    assert!(
        is_open(&app.world),
        "the settings stay drawn while they fade"
    );
    assert!(
        crate::game::fade::switching(&app.world),
        "back queued the screen change"
    );
    let frame = 1.0 / 90.0;
    let mut frames = 0;
    while crate::game::fade::switching(&app.world) {
        crate::game::fade::update(&mut app.world, frame);
        frames += 1;
        assert!(frames < 1000, "the settings finish fading");
    }
    assert!(!is_open(&app.world), "the settings close at the seam");
    assert_eq!(
        crate::game::fade::panel_alpha(&app.world),
        1.0,
        "the shared panel layer returns to full opacity after the swap"
    );
}

fn button_for(app: &App, wanted: Language) -> Entity {
    app.world
        .resource::<SettingsPanel>()
        .buttons
        .iter()
        .find(|(_, _, language)| *language == wanted)
        .map(|(button, _, _)| *button)
        .expect("the panel offers this language")
}

/// The label on a language cube.
fn language_label(app: &App, wanted: Language) -> Entity {
    app.world
        .resource::<SettingsPanel>()
        .buttons
        .iter()
        .find(|(_, _, language)| *language == wanted)
        .map(|(_, label, _)| *label)
        .expect("the panel offers this language")
}

fn scale_button(app: &App, wanted: RenderScale) -> (Entity, Entity) {
    app.world
        .resource::<SettingsPanel>()
        .scales
        .iter()
        .find(|(_, _, scale)| *scale == wanted)
        .map(|(button, label, _)| (*button, *label))
        .expect("the panel offers this render scale")
}

fn scale_color(app: &App, wanted: RenderScale) -> Color {
    let (cube, _) = scale_button(app, wanted);
    app.world
        .get::<draclyn::Mesh3D>(cube)
        .expect("the render-scale cube")
        .color
}

/// The controls of one level row.
fn level_controls(app: &App, wanted: Level) -> LevelControl {
    app.world
        .resource::<SettingsPanel>()
        .levels
        .iter()
        .find(|control| control.level == wanted)
        .copied()
        .expect("the panel offers this level")
}

/// What a control's label reads.
fn label_of(world: &World, entity: Entity) -> String {
    world
        .get::<UiText>(entity)
        .expect("the control has a label")
        .content
        .clone()
}

fn is_visible(world: &World, button: crate::game::block_ui::Button) -> bool {
    world
        .get::<crate::game::block_ui::BlockButton>(button.cube)
        .is_some()
}

fn is_entity_visible(world: &World, entity: Entity) -> bool {
    !matches!(world.get::<Visibility>(entity), Some(Visibility::Hidden))
}

fn clear_save_button(app: &App) -> crate::game::block_ui::Button {
    app.world
        .resource::<SettingsPanel>()
        .actions
        .clear
        .expect("the panel offers clear save")
}

fn reset_settings_button(app: &App) -> crate::game::block_ui::Button {
    app.world
        .resource::<SettingsPanel>()
        .actions
        .reset
        .expect("the panel offers reset settings")
}

fn pixel_x(world: &World, entity: Entity) -> f32 {
    let at = world
        .get::<Transform>(entity)
        .expect("the block is placed")
        .translation
        .x;
    (at / METERS.x + 0.5) * CANVAS.x
}

fn pixel_y(world: &World, entity: Entity) -> f32 {
    let at = world
        .get::<Transform>(entity)
        .expect("the block is placed")
        .translation
        .y;
    (0.5 - at / METERS.y) * CANVAS.y
}

fn node_center(node: &UiNode) -> Vec2 {
    (node.offset_min + node.offset_max) * 0.5
}

#[test]
fn the_panel_offers_every_setting_the_design_lists() {
    let mut app = settings_app();
    open(&mut app.world);
    let panel = app.world.resource::<SettingsPanel>();
    assert!(panel.is_open());
    assert!(panel.close.is_some(), "and a way out of it");
    assert_eq!(
        panel.buttons.len(),
        Language::ALL.len(),
        "a button per choice"
    );
    assert_eq!(
        panel.levels.len(),
        3,
        "and a pair of blocks for each of the vibration, music and effects"
    );
    assert_eq!(
        panel.scales.len(),
        RenderScale::ALL.len(),
        "a button per render-scale tier"
    );
    assert!(panel.buttons.iter().all(|(cube, _, _)| {
        app.world
            .get::<crate::game::block_ui::BlockButton>(*cube)
            .is_some()
    }));
    assert!(panel.levels.iter().all(|control| {
        is_visible(&app.world, control.minus) && !is_visible(&app.world, control.plus)
    }));
    assert!(panel.levels.iter().all(|control| {
        app.world
            .get::<ProgressBar>(control.progress)
            .is_some_and(|progress| progress.value_fill.is_none())
            && label_of(&app.world, control.minus_label) == "-"
            && label_of(&app.world, control.plus_label) == "+"
    }));
    assert!(
        app.world
            .get::<crate::game::block_ui::BlockButton>(panel.close.expect("a way out"),)
            .is_some(),
        "back is a one-hit-point cube too"
    );
    for (name, button) in [
        (
            "clear save",
            panel.actions.clear.expect("the clear-save control"),
        ),
        (
            "reset settings",
            panel.actions.reset.expect("the reset-settings control"),
        ),
    ] {
        assert!(
            app.world
                .get::<crate::game::block_ui::BlockButton>(button.cube)
                .is_some(),
            "{name} is a shootable one-hit-point cube"
        );
        assert!(!label_of(&app.world, button.label).is_empty());
    }
}

#[test]
fn the_settings_stand_farther_back_with_wider_spacing() {
    let mut app = settings_app();
    assert_eq!(
        ROW_TOP - (TITLE_TOP + TITLE_HEIGHT),
        60.0,
        "the title keeps a 6 cm gap above the first row"
    );
    open(&mut app.world);
    let root = app.world.resource::<SettingsPanel>().root.expect("a panel");
    let at = app
        .world
        .get::<Transform>(root)
        .expect("the settings are placed")
        .translation;
    assert!(
        at.z < -panel::DISTANCE - 0.2,
        "settings sit farther back than the shared interface distance: {at:?}"
    );

    let first = level_controls(&app, Level::Haptics);
    let second = level_controls(&app, Level::Music);
    let first = app
        .world
        .get::<UiNode>(first.progress)
        .expect("the first level row");
    let second = app
        .world
        .get::<UiNode>(second.progress)
        .expect("the second level row");
    let row_gap = second.offset_min.y - first.offset_min.y;
    assert!(
        (row_gap - 238.0).abs() < 1e-5,
        "each row gained 10 cm: {row_gap}"
    );

    let control = level_controls(&app, Level::Music);
    let progress = app
        .world
        .get::<UiNode>(control.progress)
        .expect("the level progress bar");
    let progress_center = node_center(progress);
    let minus_label = app
        .world
        .get::<UiNode>(control.minus_label)
        .expect("the minus label");
    let plus_label = app
        .world
        .get::<UiNode>(control.plus_label)
        .expect("the plus label");
    let minus_x = pixel_x(&app.world, control.minus.cube);
    let plus_x = pixel_x(&app.world, control.plus.cube);
    assert!(
        minus_x < node_center(minus_label).x
            && node_center(minus_label).x < progress_center.x
            && progress_center.x < node_center(plus_label).x
            && node_center(plus_label).x < plus_x,
        "the row reads block, minus, progress, plus, block"
    );
    assert!(
        plus_x - minus_x > CANVAS.x * 0.5,
        "the level controls sit on opposite sides of the row: {minus_x} vs {plus_x}"
    );
    let block_y = pixel_y(&app.world, control.minus.cube);
    for (name, y) in [
        ("minus label", node_center(minus_label).y),
        ("progress", progress_center.y),
        ("plus label", node_center(plus_label).y),
        ("plus block", pixel_y(&app.world, control.plus.cube)),
    ] {
        assert!(
            (y - block_y).abs() < 0.01,
            "{name} shares the blocks' height: {y} vs {block_y}"
        );
    }
    assert_eq!(label_of(&app.world, control.minus.label), "");
    assert_eq!(label_of(&app.world, control.plus.label), "");
}

#[test]
fn level_controls_disappear_at_their_limit() {
    let mut app = settings_app();
    open(&mut app.world);
    let control = level_controls(&app, Level::Music);
    assert!(is_visible(&app.world, control.minus));
    assert!(is_entity_visible(&app.world, control.minus_label));
    assert!(!is_visible(&app.world, control.plus), "100% has no way up");
    assert!(!is_entity_visible(&app.world, control.plus_label));

    for _ in 0..10 {
        click(&mut app.world, control.minus.cube);
    }

    assert_eq!(app.world.resource::<Settings>().0.music, 0.0);
    assert!(!is_visible(&app.world, control.minus), "0% has no way down");
    assert!(!is_entity_visible(&app.world, control.minus_label));
    assert!(is_visible(&app.world, control.plus));
    assert!(is_entity_visible(&app.world, control.plus_label));

    click(&mut app.world, control.plus.cube);
    assert!(
        is_visible(&app.world, control.minus) && is_entity_visible(&app.world, control.minus_label),
        "leaving 0% brings minus back"
    );
}

#[test]
fn choosing_a_render_scale_saves_and_marks_it() {
    let mut app = settings_app();
    open(&mut app.world);
    assert_eq!(
        scale_color(&app, RenderScale::Pct120),
        UI_POSITIVE_COLOR,
        "the current render scale wears the active green"
    );
    assert_eq!(
        scale_color(&app, RenderScale::Pct140),
        UI_CONFIGURE_COLOR,
        "other render scales keep the normal amber"
    );
    let (button, label) = scale_button(&app, RenderScale::Pct140);

    click(&mut app.world, button);

    assert_eq!(
        app.world.resource::<Settings>().0.render_scale,
        RenderScale::Pct140
    );
    assert_eq!(
        app.world.resource::<Meta>().profile.options.render_scale,
        RenderScale::Pct140
    );
    assert_eq!(label_of(&app.world, label), "- 140% -");
    assert_eq!(scale_color(&app, RenderScale::Pct140), UI_POSITIVE_COLOR);
    assert_eq!(scale_color(&app, RenderScale::Pct120), UI_CONFIGURE_COLOR);
}

#[test]
fn choosing_a_value_changes_it_and_marks_it() {
    let mut app = settings_app();
    open(&mut app.world);
    let zh = button_for(&app, Language::Zh);

    click(&mut app.world, zh);

    assert_eq!(app.world.resource::<Settings>().0.language, Language::Zh);
    let label = label_of(&app.world, language_label(&app, Language::Zh));
    assert!(
        label.starts_with('-'),
        "the chosen value is marked in the panel: {label}"
    );
}

/// A level is changed by shooting its minus and plus cubes, and the panel reads
/// the number back beside them.
#[test]
fn level_blocks_set_the_option_and_read_it_back() {
    let mut app = settings_app();
    open(&mut app.world);
    let control = level_controls(&app, Level::Music);
    assert_eq!(
        app.world
            .get::<ProgressBar>(control.progress)
            .expect("the level progress bar")
            .value,
        1.0
    );

    for _ in 0..6 {
        click(&mut app.world, control.minus.cube);
    }

    assert_eq!(app.world.resource::<Settings>().0.music, 0.4);
    assert_eq!(
        app.world
            .get::<ProgressBar>(control.progress)
            .expect("the level progress bar")
            .value,
        0.4,
        "the progress bar reads the level back"
    );
    assert_eq!(
        app.world.resource::<Settings>().0.haptics,
        1.0,
        "and the other levels are left alone"
    );
}

/// A level is saved with the profile too, so a player only sets it once.
#[test]
fn a_level_set_by_blocks_is_saved_with_the_profile() {
    let mut app = settings_app();
    let dir = std::env::temp_dir().join("bbvr-levels-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
    });
    open(&mut app.world);
    let vibration = level_controls(&app, Level::Haptics);

    for _ in 0..5 {
        click(&mut app.world, vibration.minus.cube);
    }

    assert_eq!(app.world.resource::<Meta>().profile.options.haptics, 0.5);
    assert!(!app.world.resource::<Meta>().dirty, "and flushed to disk");
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("haptics=0.5"), "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The language is a choice like any other: it changes the interface, and it is
/// saved so the player only makes it once.
#[test]
fn choosing_a_language_switches_the_interface_and_saves_it() {
    let mut app = settings_app();
    let dir = std::env::temp_dir().join("bbvr-language-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
    });
    open(&mut app.world);
    assert_eq!(
        app.world.resource::<I18n<Language>>().locale(),
        Language::En
    );
    let zh = button_for(&app, Language::Zh);

    click(&mut app.world, zh);

    assert_eq!(
        app.world.resource::<I18n<Language>>().locale(),
        Language::Zh,
        "the panel switches the language the labels resolve against"
    );
    assert_eq!(app.world.resource::<Settings>().0.language, Language::Zh);
    assert_eq!(
        app.world.resource::<Meta>().profile.options.language,
        Language::Zh
    );
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("language=zh"), "{saved}");

    // And the button that is in force says so, in the language it just picked.
    let label = app
        .world
        .get::<UiText>(language_label(&app, Language::Zh))
        .expect("the button has a label")
        .content
        .clone();
    assert!(
        label.contains(&i18n::tr(&app.world, Key::Language(Language::Zh))),
        "the chosen language is marked in the panel: {label}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
