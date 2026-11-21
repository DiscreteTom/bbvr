//! The settings screen: one cube per choice, a minus/plus pair per level, and
//! the choices stick.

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

/// The minus, plus and readout of one level row.
fn level_controls(app: &App, wanted: Level) -> (Entity, Entity, Entity) {
    app.world
        .resource::<SettingsPanel>()
        .levels
        .iter()
        .find(|control| control.level == wanted)
        .map(|control| (control.minus, control.plus, control.readout))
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
        app.world
            .get::<crate::game::block_ui::BlockButton>(control.minus)
            .is_some()
            && app
                .world
                .get::<crate::game::block_ui::BlockButton>(control.plus)
                .is_some()
    }));
    assert!(
        app.world
            .get::<crate::game::block_ui::BlockButton>(panel.close.expect("a way out"),)
            .is_some(),
        "back is a one-hit-point cube too"
    );
}

#[test]
fn choosing_a_render_scale_saves_and_marks_it() {
    let mut app = settings_app();
    open(&mut app.world);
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
    let (minus, _, readout) = level_controls(&app, Level::Music);
    assert_eq!(label_of(&app.world, readout), "100%");

    for _ in 0..12 {
        click(&mut app.world, minus);
    }

    assert!(app.world.resource::<Settings>().0.music < 0.41);
    assert_eq!(
        label_of(&app.world, readout),
        "40%",
        "the label beside the blocks reads the level back"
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
    let (vibration, _, _) = level_controls(&app, Level::Haptics);

    for _ in 0..15 {
        click(&mut app.world, vibration);
    }

    assert_eq!(app.world.resource::<Meta>().profile.options.haptics, 0.25);
    assert!(!app.world.resource::<Meta>().dirty, "and flushed to disk");
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("haptics=0.25"), "{saved}");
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
