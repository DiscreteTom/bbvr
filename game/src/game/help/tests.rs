//! The help panel: the controls it names and the one way back out.

use super::*;
use crate::game::components::{Aim, CubePose};
use crate::sim::options::Language;
use draclyn::ecs::prelude::{QueryState, World};
use draclyn::{
    App, Camera, I18nKey, I18nModule, InputModule, SceneModule, UiModule, UiPointers, Vec3,
};

fn help_app() -> App {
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
    app.world.insert_resource(Help::default());
    app.world.insert_resource(Aim::default());
    app.world.insert_resource(CubePose::default());
    app.world.insert_resource(UiPointers::default());
    app
}

fn panel_text(world: &mut World) -> Vec<String> {
    let mut query = QueryState::<&draclyn::UiText>::new(world);
    query
        .iter(world)
        .map(|text| text.content.clone())
        .filter(|text| !text.is_empty())
        .collect()
}

#[test]
fn the_help_panel_names_every_headset_operation_and_offers_a_way_back() {
    let mut app = help_app();

    open(&mut app.world);

    assert!(is_open(&app.world));
    assert!(
        app.world.resource::<Help>().back.is_some(),
        "there is a way out of help"
    );
    assert!(
        app.world
            .get::<crate::game::block_ui::BlockButton>(
                app.world.resource::<Help>().back.expect("a way out"),
            )
            .is_some(),
        "the way out is a one-hit-point cube"
    );
    let worn = panel_text(&mut app.world);
    let body = Key::HelpBody.tr(Language::En);
    assert!(
        worn.iter().any(|text| text == &body),
        "the panel wears the full controls reference: {worn:?}"
    );
    for control in [
        "TRIGGER",
        "A / B / X / Y (TAP)",
        "A / B / X / Y (HOLD)",
        "MENU (LEFT)",
        "SYSTEM BUTTON",
        "SQUEEZE",
        "THUMBSTICK",
    ] {
        assert!(body.contains(control), "help omits {control}: {body}");
    }
    assert!(
        !body.contains("DESKTOP"),
        "help is the headset reference only: {body}"
    );
    assert!(
        worn.iter().any(|text| text == &Key::Back.tr(Language::En)),
        "and offers the way back: {worn:?}"
    );
}

#[test]
fn back_closes_help() {
    let mut app = help_app();
    open(&mut app.world);
    let back = app.world.resource::<Help>().back.expect("a way out");

    crate::game::block_ui::press_for_test(&mut app.world, back);
    update(&mut app.world);

    assert!(!is_open(&app.world), "the help panel is gone");
}

#[test]
fn opening_help_twice_keeps_the_panel_already_standing() {
    let mut app = help_app();

    open(&mut app.world);
    let held = app.world.resource::<Help>().root.expect("a panel");
    open(&mut app.world);

    assert_eq!(app.world.resource::<Help>().root, Some(held));
}
