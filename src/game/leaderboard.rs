//! The leaderboard: the machine's best finished runs.
//!
//! One panel listing the player's best runs, high to low. It is not a network
//! board — there is no other machine in it — but the profile's own score
//! history, saved with the rest of it and read back when the game starts. The
//! main menu opens it; the end-of-run summary shows the same list beside the run
//! that has just finished (see [`super::summary`]), so a run is read against the
//! ones before it rather than on its own.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiEvent, UiEvents, UiNode, UiPresenter, Vec2};

use crate::game::components::PanelRoot;
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::game::panel::{self, CANVAS, METERS};

/// The leaderboard panel and its way out.
#[derive(Resource, Default)]
pub struct Leaderboard {
    root: Option<Entity>,
    back: Option<Entity>,
}

/// Whether the leaderboard is standing in front of the player.
pub fn is_open(world: &World) -> bool {
    world.resource::<Leaderboard>().root.is_some()
}

/// Open the leaderboard, in place of the menu.
pub(crate) fn open(world: &mut World) {
    if is_open(world) {
        return;
    }
    let root = world
        .spawn((
            UiPresenter::panel(CANVAS, METERS),
            Transform::default(),
            PanelRoot,
        ))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.05, 0.06, 0.09, 0.97))
        .corner_radius(24.0)
        .border(Color::rgba(0.26, 0.32, 0.42, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));

    panel::translated_label(
        world,
        root,
        Key::Leaderboard,
        UiNode::bar(Vec2::new(CANVAS.x, 84.0), 80.0),
        64.0,
        Color::WHITE,
    );
    panel::translated_label(
        world,
        root,
        Key::LeaderboardNote,
        UiNode::bar(Vec2::new(CANVAS.x, 30.0), 168.0),
        24.0,
        Color::rgb(0.55, 0.60, 0.72),
    );

    // One line per entry, high to low. The top of the board wears the readout's
    // own accent so a best run reads at a glance; the rest are plain.
    let scores = world.resource::<Meta>().profile.leaderboard.clone();
    if scores.is_empty() {
        panel::translated_label(
            world,
            root,
            Key::LeaderboardEmpty,
            UiNode::bar(Vec2::new(760.0, 40.0), 250.0),
            30.0,
            Color::rgb(0.72, 0.78, 0.90),
        );
    } else {
        for (slot, score) in scores.into_iter().enumerate() {
            let color = if slot == 0 {
                Color::rgb(0.55, 0.92, 1.0)
            } else {
                Color::rgb(0.86, 0.90, 0.98)
            };
            panel::translated_label(
                world,
                root,
                Key::LeaderboardRow {
                    rank: slot as u32 + 1,
                    score,
                },
                UiNode::bar(Vec2::new(760.0, 40.0), 250.0 + slot as f32 * 50.0),
                30.0,
                color,
            );
        }
    }

    let back = panel::translated_button(
        world,
        root,
        UiNode::bar(Vec2::new(400.0, 80.0), 780.0),
        30.0,
        Key::Back,
    );

    // The panel the menu is standing in for: one interface, one place, so
    // opening the leaderboard does not move what the player is reading.
    panel::stand(world, root);
    let mut panel = world.resource_mut::<Leaderboard>();
    panel.root = Some(root);
    panel.back = Some(back);
    log::info!("leaderboard opened");
}

/// Close the leaderboard.
pub(crate) fn close(world: &mut World) {
    let root = world.resource_mut::<Leaderboard>().root.take();
    if let Some(root) = root {
        super::fade::dismiss(world, root);
    }
    world.resource_mut::<Leaderboard>().back = None;
    log::info!("leaderboard closed");
}

/// Act on the way out, and keep the desktop pointer aimed at the panel.
pub fn update(world: &mut World) {
    let Some(root) = world.resource::<Leaderboard>().root else {
        return;
    };
    panel::report_desktop_pointer(world, root);

    let events = world.resource::<UiEvents>().0.clone();
    let back = world.resource::<Leaderboard>().back;
    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        if Some(entity) == back {
            close(world);
            return;
        }
    }
}

/// Put the open leaderboard back in front of the player.
///
/// Like the menu it is drawn from, the panel holds the place the interface was
/// summoned to — and it stands there from then on, so the screen that replaces
/// the leaderboard stands there too. Only a play-space recentre — or the desktop
/// stand-in's own reset key — moves it back (see [`super::recenter`]).
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<Leaderboard>()
        .and_then(|panel| panel.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

/// Open the leaderboard straight away, for iterating on its layout.
pub fn debug_open(app: &mut draclyn::App) {
    open(&mut app.world);
}

#[cfg(test)]
mod tests;
