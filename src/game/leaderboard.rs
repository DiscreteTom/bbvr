//! The leaderboard: the player's local best runs, plus Steam's global top ten.
//!
//! The left column is the profile's own score history, saved with the rest of
//! it and read back when the game starts. Steam builds add the right column:
//! the global `BBVR_ArcadeScore` board fetched from Steamworks. The end-of-run
//! summary separately shows the local list beside the run that just finished.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Color, PanelBuilder, Transform, UiNode, Vec2};

use crate::game::components::PanelRoot;
use crate::game::i18n::Key;
use crate::game::meta::Meta;
use crate::game::panel::{self, CANVAS, METERS};

const SCORE_X: f32 = 70.0;
const SCORE_WIDTH: f32 = 680.0;
#[cfg(feature = "steam-runtime")]
const STEAM_X: f32 = 850.0;
const COLUMN_HEADING_TOP: f32 = 202.0;
const ROW_TOP: f32 = 258.0;
const ROW_STEP: f32 = 44.0;
const BACK_AT: Vec2 = Vec2::new(1460.0, 800.0);

/// The leaderboard panel and its way out.
#[derive(Resource, Default)]
pub struct Leaderboard {
    root: Option<Entity>,
    back: Option<Entity>,
    steam_rows: Vec<Entity>,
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
    let note = if cfg!(feature = "steam-runtime") {
        Key::LeaderboardNoteSteam
    } else {
        Key::LeaderboardNote
    };
    panel::translated_label(
        world,
        root,
        note,
        UiNode::bar(Vec2::new(CANVAS.x, 30.0), 142.0),
        24.0,
        Color::rgb(0.55, 0.60, 0.72),
    );

    panel::translated_label(
        world,
        root,
        Key::LeaderboardLocalHeading,
        UiNode::at(
            Vec2::new(SCORE_X, COLUMN_HEADING_TOP),
            Vec2::new(SCORE_WIDTH, 34.0),
        ),
        26.0,
        Color::rgb(0.55, 0.92, 1.0),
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
                    Vec2::new(SCORE_WIDTH, 36.0),
                ),
                28.0,
                color,
            );
        }
    }

    let steam_rows = add_steam_column(world, root);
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
    panel.steam_rows = steam_rows;
    drop(panel);
    refresh_steam_text(world);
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
    world.resource_mut::<Leaderboard>().steam_rows.clear();
    log::debug!("leaderboard closed");
}

/// Act on the way out.
pub fn update(world: &mut World) {
    if world.resource::<Leaderboard>().root.is_none() {
        return;
    }
    refresh_steam_text(world);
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

#[cfg(feature = "steam-runtime")]
fn add_steam_column(world: &mut World, root: Entity) -> Vec<Entity> {
    use crate::game::steam_leaderboard;

    panel::translated_label(
        world,
        root,
        Key::LeaderboardSteamHeading,
        UiNode::at(
            Vec2::new(STEAM_X, COLUMN_HEADING_TOP),
            Vec2::new(SCORE_WIDTH, 34.0),
        ),
        26.0,
        Color::rgb(0.55, 0.92, 1.0),
    );
    let rows = (0..steam_leaderboard::ENTRIES)
        .map(|slot| {
            panel::label(
                world,
                root,
                "",
                UiNode::at(
                    Vec2::new(STEAM_X, ROW_TOP + slot as f32 * ROW_STEP),
                    Vec2::new(SCORE_WIDTH, 36.0),
                ),
                25.0,
                Color::rgb(0.86, 0.90, 0.98),
            )
        })
        .collect();
    steam_leaderboard::refresh(world);
    rows
}

#[cfg(not(feature = "steam-runtime"))]
fn add_steam_column(_world: &mut World, _root: Entity) -> Vec<Entity> {
    Vec::new()
}

#[cfg(feature = "steam-runtime")]
fn refresh_steam_text(world: &mut World) {
    use crate::game::steam_leaderboard::{self, Status};

    let view = steam_leaderboard::view(world);
    let rows = world.resource::<Leaderboard>().steam_rows.clone();
    let mut lines = vec![String::new(); rows.len()];
    match view.status {
        Status::Ready if !view.entries.is_empty() => {
            for (slot, entry) in view.entries.into_iter().take(rows.len()).enumerate() {
                lines[slot] = steam_line(&entry);
            }
        }
        Status::Empty | Status::Ready => {
            if let Some(line) = lines.first_mut() {
                *line = super::i18n::tr(world, Key::LeaderboardSteamEmpty);
            }
        }
        Status::Loading => {
            if let Some(line) = lines.first_mut() {
                *line = super::i18n::tr(world, Key::LeaderboardSteamLoading);
            }
        }
        Status::Failed | Status::Unavailable => {
            if let Some(line) = lines.first_mut() {
                *line = super::i18n::tr(world, Key::LeaderboardSteamUnavailable);
            }
        }
    }
    for (entity, line) in rows.into_iter().zip(lines) {
        if let Some(mut text) = world.get_mut::<draclyn::UiText>(entity) {
            if text.content != line {
                text.content = line;
            }
        }
    }
}

#[cfg(not(feature = "steam-runtime"))]
fn refresh_steam_text(_world: &mut World) {}

#[cfg(feature = "steam-runtime")]
fn steam_line(entry: &crate::game::steam_leaderboard::Entry) -> String {
    let mut name: String = entry.name.chars().take(24).collect();
    if entry.name.chars().count() > 24 {
        name.push('…');
    }
    format!("{}.  {name}    {}", entry.rank.max(1), entry.score)
}

#[cfg(test)]
mod tests;
