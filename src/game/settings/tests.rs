//! The settings panel: one button per choice, one slider per level, and the
//! choices stick.

use super::*;
use crate::game::i18n::{self, Key};
use crate::game::meta::Meta;

use crate::sim::options::{Language, LaserSweep};
use draclyn::ecs::prelude::World;
use draclyn::{
    App, Camera, Fs, I18n, I18nModule, InputModule, Range, SceneModule, UiEvents, UiModule, Vec3,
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
            (Choice::LaserSweep(a), Choice::LaserSweep(b)) => a == b,
            (Choice::Language(a), Choice::Language(b)) => a == b,
            _ => false,
        })
        .map(|(button, _)| *button)
        .expect("the panel offers this choice")
}

/// The slider that sets `level`, and the label beside it that reads the level
/// back.
fn slider_for(app: &App, wanted: Level) -> (Entity, Entity) {
    app.world
        .resource::<SettingsPanel>()
        .sliders
        .iter()
        .find(|(_, level, _)| *level == wanted)
        .map(|(slider, _, readout)| (*slider, *readout))
        .expect("the panel offers this level")
}

/// Move a slider the way the engine's own dragging does: the value changes and
/// the panel is told about it.
fn drag(world: &mut World, slider: Entity, value: f32) {
    world.get_mut::<Range>(slider).unwrap().set_value(value);
    world
        .resource_mut::<UiEvents>()
        .0
        .push(UiEvent::ValueChanged(slider));
    update(world);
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
        LaserSweep::ALL.len() + Language::ALL.len(),
        "a button per choice"
    );
    assert_eq!(
        panel.sliders.len(),
        3,
        "and a slider each for the vibration, the music and the effects"
    );
}

#[test]
fn choosing_a_value_changes_it_and_marks_it() {
    let mut app = settings_app();
    open(&mut app.world);
    let quick = button_for(&app, Choice::LaserSweep(LaserSweep::Quick));

    click(&mut app.world, quick);

    let options = app.world.resource::<Settings>().0;
    assert_eq!(options.laser_sweep, LaserSweep::Quick);
    let label = label_of(&app.world, quick);
    assert!(
        label.starts_with('-'),
        "the chosen value is marked in the panel: {label}"
    );
}

/// A level is a slider rather than a set of buttons: moving it changes the
/// option, and the panel reads the number back beside it.
#[test]
fn a_level_slider_sets_its_option_and_reads_it_back() {
    let mut app = settings_app();
    open(&mut app.world);
    let (slider, readout) = slider_for(&app, Level::Music);
    assert_eq!(label_of(&app.world, readout), "100%");

    drag(&mut app.world, slider, 0.4);

    assert_eq!(app.world.resource::<Settings>().0.music, 0.4);
    assert_eq!(
        label_of(&app.world, readout),
        "40%",
        "the label beside the slider reads the level back"
    );
    assert_eq!(
        app.world.resource::<Settings>().0.haptics,
        1.0,
        "and the other levels are left alone"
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
    let quick = button_for(&app, Choice::LaserSweep(LaserSweep::Quick));

    click(&mut app.world, quick);

    assert_eq!(
        app.world.resource::<Meta>().profile.options.laser_sweep,
        LaserSweep::Quick
    );
    assert!(!app.world.resource::<Meta>().dirty, "and flushed to disk");
    let saved = app
        .world
        .resource::<Fs>()
        .read_user(crate::sim::profile::PROFILE_KEY)
        .expect("the profile was written");
    assert!(saved.contains("laser_sweep=quick"), "{saved}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A level is saved with the profile too, so a player only sets it once.
#[test]
fn a_level_slider_is_saved_with_the_profile() {
    let mut app = settings_app();
    let dir = std::env::temp_dir().join("bbvr-levels-test");
    app.world.insert_resource(Fs {
        public: dir.clone(),
        user: dir.clone(),
    });
    open(&mut app.world);
    let (vibration, _) = slider_for(&app, Level::Haptics);

    drag(&mut app.world, vibration, 0.25);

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
