//! The clear-the-area screen: one question, asked once.

use super::*;
use crate::game::components::Aim;
use draclyn::ecs::prelude::World;
use draclyn::{App, Camera, InputModule, SceneModule, UiEvents, UiModule, Vec3};

fn session_app() -> App {
    let mut app = App::new_frame_loop();
    app.add_module(SceneModule);
    app.add_module(UiModule);
    app.add_module(InputModule);
    app.world.spawn((
        Camera::default_3d(),
        Transform {
            translation: Vec3::new(0.0, 1.6, 0.0),
            ..Default::default()
        },
    ));
    app.world.insert_resource(Session::default());
    app.world.insert_resource(Aim::default());
    app
}

fn click(world: &mut World, entity: Entity) {
    world
        .resource_mut::<UiEvents>()
        .0
        .push(UiEvent::Pressed(entity));
    update(world);
}

#[test]
fn the_session_asks_about_the_play_space_once_and_only_once() {
    let mut app = session_app();
    open_welcome(&mut app.world);
    let (root, button) = {
        let session = app.world.resource::<Session>();
        (
            session.welcome.expect("the panel is up"),
            session.welcome_button.expect("it has a way out"),
        )
    };
    assert!(app.world.get::<UiPresenter>(root).is_some());
    assert!(panels_open(&app.world), "and it holds fire while it is up");

    click(&mut app.world, button);

    assert!(
        app.world.get_entity(root).is_err(),
        "answering puts the panel away"
    );
    assert!(!panels_open(&app.world));
    open_welcome(&mut app.world);
    assert!(
        app.world.resource::<Session>().welcome.is_none(),
        "and it does not come back this sitting"
    );
}
