//! The leaderboard: the machine's best finished runs.
//!
//! One panel listing the player's best runs, high to low. It is not a network
//! board — there is no other machine in it — but the profile's own score
//! history, saved with the rest of it and read back when the game starts. The
//! main menu opens it; the end-of-run summary shows the same list beside the run
//! that has just finished (see [`super::summary`]), so a run is read against the
//! ones before it rather than on its own.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiNode, Vec2};

use crate::game::components::PanelRoot;
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::game::panel::{self, CANVAS, METERS};

const SCORE_X: f32 = 70.0;
const SCORE_WIDTH: f32 = 680.0;
const ROW_TOP: f32 = 250.0;
const ROW_STEP: f32 = 50.0;
const BACK_AT: Vec2 = Vec2::new(1460.0, 780.0);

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
            panel::backdrop(CANVAS, METERS),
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
            UiNode::at(Vec2::new(SCORE_X, ROW_TOP), Vec2::new(SCORE_WIDTH, 40.0)),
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
                UiNode::at(
                    Vec2::new(SCORE_X, ROW_TOP + slot as f32 * ROW_STEP),
                    Vec2::new(SCORE_WIDTH, 40.0),
                ),
                30.0,
                color,
            );
        }
    }

    let tile = super::block_ui::number_tile();
    let back = super::block_ui::compact_button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, BACK_AT, 0.08),
        &tile,
        Key::Back,
    )
    .cube;

    // The panel the menu is standing in for: one interface, one place, so
    // opening the leaderboard does not move what the player is reading.
    panel::stand(world, root);
    super::block_ui::open(world, root);
    let mut panel = world.resource_mut::<Leaderboard>();
    panel.root = Some(root);
    panel.back = Some(back);
    log::debug!("leaderboard opened");
}

/// Close the leaderboard.
pub(crate) fn close(world: &mut World) {
    let root = world.resource_mut::<Leaderboard>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    world.resource_mut::<Leaderboard>().back = None;
    log::debug!("leaderboard closed");
}

/// Act on the way out.
pub fn update(world: &mut World) {
    if world.resource::<Leaderboard>().root.is_none() {
        return;
    }
    let back = world.resource::<Leaderboard>().back;
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == back {
            super::fade::return_to_menu(world);
        }
    }
}

/// Put the open leaderboard back in front of the player.
///
/// Like the menu it is drawn from, the panel holds the place the interface was
/// summoned to — and it stands there from then on, so the screen that replaces
/// the leaderboard stands there too. Only a play-space recentre moves it back
/// (see [`super::recenter`]).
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
