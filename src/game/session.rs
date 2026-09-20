//! The shape of a session, as opposed to the shape of a run.
//!
//! One thing belongs to the sitting rather than to the run: confirming that the
//! player has room to step around in before their first round. It is not a
//! settings menu, and it does not come back once it has been answered.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, place_panel_in_front, ButtonBuilder, Color, LabelBuilder, PanelBuilder,
    TextAlign, Transform, UiEvent, UiEvents, UiNode, UiPresenter, Vec2,
};

use crate::game::panel::{self, CANVAS, DISTANCE, HEIGHT, METERS};

/// What this sitting has already been told.
#[derive(Resource, Default)]
pub struct Session {
    welcome: Option<Entity>,
    /// The button that dismisses the welcome panel.
    welcome_button: Option<Entity>,
    /// Whether the player has confirmed the play space this sitting.
    confirmed: bool,
}

impl Session {
    /// Whether the clear-the-area screen is standing in front of the player.
    pub fn is_open(&self) -> bool {
        self.welcome.is_some()
    }
}

/// Show the clear-the-area screen, if the game has not shown it yet.
pub fn open_welcome(world: &mut World) {
    if world.resource::<Session>().confirmed || world.resource::<Session>().welcome.is_some() {
        return;
    }
    let root = world
        .spawn((UiPresenter::panel(CANVAS, METERS), Transform::default()))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.05, 0.06, 0.09, 0.97))
        .corner_radius(24.0)
        .border(Color::rgba(0.26, 0.32, 0.42, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    let lines = [
        ("CLEAR THE AREA", 64.0, Color::WHITE, 110.0),
        (
            "YOU NEED ABOUT 2.0 x 1.5 M OF FLOOR",
            34.0,
            Color::rgb(0.90, 0.93, 1.0),
            220.0,
        ),
        (
            "THE CUBE IS HELD, NOT WALKED TO: YOU STAY WHERE YOU STAND",
            26.0,
            Color::rgb(0.66, 0.72, 0.84),
            285.0,
        ),
        (
            "STANDING IS ENOUGH, AND SO IS SITTING",
            26.0,
            Color::rgb(0.66, 0.72, 0.84),
            330.0,
        ),
    ];
    for (text, size, color, y) in lines {
        LabelBuilder::new(text)
            .font_size(size)
            .colored(color)
            .aligned(TextAlign::Center)
            .spawn(
                world,
                UiNode::bar(Vec2::new(CANVAS.x, size + 12.0), y),
                Some(root),
            );
    }
    // The button sits in the middle of the panel, which is where the player is
    // already looking when it appears: one press and the sitting starts.
    let button = ButtonBuilder::new("I HAVE THE SPACE")
        .font_size(34.0)
        .colored(Color::rgb(0.94, 0.96, 1.0))
        .corner_radius(12.0)
        .fill_normal(Color::rgba(0.17, 0.20, 0.28, 1.0))
        .fill_hover(Color::rgba(0.25, 0.30, 0.40, 1.0))
        .fill_pressed(Color::rgba(0.12, 0.15, 0.22, 1.0))
        .border(Color::rgba(0.36, 0.42, 0.54, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::bar(Vec2::new(760.0, 120.0), 390.0), Some(root));
    LabelBuilder::new("POINT AT IT AND PRESS THE TRIGGER")
        .font_size(22.0)
        .colored(Color::rgb(0.55, 0.60, 0.72))
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::bar(Vec2::new(CANVAS.x, 30.0), 540.0), Some(root));

    place_panel_in_front(world, root, DISTANCE, HEIGHT);
    let mut session = world.resource_mut::<Session>();
    session.welcome = Some(root);
    session.welcome_button = Some(button);
    log::info!("welcome panel up: confirm the play space");
}

/// Answer whatever the player pressed on the clear-the-area screen.
pub fn update(world: &mut World) {
    // The autoplay switch is a development tool: it plays a whole run on its
    // own, so there is nobody to answer a panel.
    if crate::game::input::autoplay() {
        if !world.resource::<Session>().confirmed {
            close(world);
        }
    }

    let events = world.resource::<UiEvents>().0.clone();
    let (welcome_button, root) = {
        let session = world.resource::<Session>();
        (session.welcome_button, session.welcome)
    };
    if let Some(root) = root {
        panel::report_desktop_pointer(world, root);
    }

    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        if Some(entity) == welcome_button {
            close(world);
        }
    }
}

/// Whether a session panel is standing in front of the player.
///
/// The trigger is a click while one is up, exactly as it is while a summary is
/// open: a panel that says "clear the area" must not also fire the gun.
pub fn panels_open(world: &World) -> bool {
    world.resource::<Session>().welcome.is_some()
}

fn close(world: &mut World) {
    let root = {
        let mut session = world.resource_mut::<Session>();
        session.confirmed = true;
        session.welcome_button = None;
        session.welcome.take()
    };
    if let Some(root) = root {
        despawn_recursive(world, root);
    }
    log::info!("play space confirmed");
}

#[cfg(test)]
mod tests;
