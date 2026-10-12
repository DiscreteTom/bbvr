//! The settings panel: one button per choice, and the choices stick.

use super::*;
use crate::game::i18n::{self, Key};
use crate::game::meta::Meta;

use crate::sim::options::{AimLine, AimWidth, Haptics, Language, RoomLight};
use draclyn::ecs::prelude::World;
use draclyn::{
    App, Camera, Fs, I18n, I18nModule, InputModule, SceneModule, UiEvents, UiModule, Vec3,
};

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
    world
        .resource_mut::<UiEvents>()
        .0
        .push(UiEvent::Pressed(entity));
    update(world);
}

fn button_for(app: &App, wanted: Choice) -> Entity {
    app.world
        .resource::<SettingsPanel>()
        .buttons
        .iter()
        .find(|(_, choice)| match (choice, &wanted) {
            (Choice::AimLine(a), Choice::AimLine(b)) => a == b,
            (Choice::AimWidth(a), Choice::AimWidth(b)) => a == b,
            (Choice::AimBrightness(a), Choice::AimBrightness(b)) => a == b,
            (Choice::LaserSweep(a), Choice::LaserSweep(b)) => a == b,
            (Choice::RoomLight(a), Choice::RoomLight(b)) => a == b,
            (Choice::Language(a), Choice::Language(b)) => a == b,
            _ => false,
        })
        .map(|(button, _)| *button)
        .expect("the panel offers this choice")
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
        AimLine::ALL.len()
            + AimWidth::ALL.len()
            + AimBrightness::ALL.len()
            + LaserSweep::ALL.len()
            + RoomLight::ALL.len()
            + Haptics::ALL.len()
            + Language::ALL.len()
    );
}

#[test]
fn choosing_a_value_changes_it_and_marks_it() {
    let mut app = settings_app();
    open(&mut app.world);
    let short = button_for(&app, Choice::AimLine(AimLine::Short));
    let dim = button_for(&app, Choice::AimBrightness(AimBrightness::Dim));

    click(&mut app.world, short);
    click(&mut app.world, dim);

    let options = app.world.resource::<Settings>().0;
    assert_eq!(options.aim_line, AimLine::Short);
    assert_eq!(options.aim_brightness, AimBrightness::Dim);
    let label = app
        .world
        .get::<UiText>(short)
        .expect("the button has a label")
        .content
        .clone();
    assert!(
        label.starts_with('-'),
        "the chosen value is marked in the panel: {label}"
    );
}

#[test]
fn a_choice_is_saved_with_the_profile() {
    let mut app = settings_app();
    // A save path this test owns, so it never touches the player's own profile.
    let dir = std::env::temp_dir().join("bbvr-settings-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
    });
    open(&mut app.world);
    let thick = button_for(&app, Choice::AimWidth(AimWidth::Thick));

    click(&mut app.world, thick);

    assert!(app.world.resource::<Meta>().profile.options.aim_width == AimWidth::Thick);
    assert!(!app.world.resource::<Meta>().dirty, "and flushed to disk");
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("aim_width=thick"), "{saved}");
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
    let zh = button_for(&app, Choice::Language(Language::Zh));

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
        .get::<UiText>(zh)
        .expect("the button has a label")
        .content
        .clone();
    assert!(
        label.contains(&i18n::tr(&app.world, Key::Language(Language::Zh))),
        "the chosen language is marked in the panel: {label}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
