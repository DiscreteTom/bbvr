//! The panel that stands in front of the player when a run ends.
//!
//! There is no shop behind it: the run's numbers on the left, the machine's
//! leaderboard on the right (where the run has just landed), and two buttons —
//! *play again* and *main menu* — are the whole of the interface between one run
//! and the next.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    Color, I18nKey, LabelBuilder, PanelBuilder, TextAlign, TextWrap, Transform, UiNode, UiText,
    Vec2,
};

use crate::game::components::{Game, PanelRoot};
use crate::game::flow::{self, Run};
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel;

use panel::{CANVAS, METERS};

#[cfg(feature = "steam-runtime")]
const RUN_X: f32 = 40.0;
#[cfg(not(feature = "steam-runtime"))]
const RUN_X: f32 = 70.0;
#[cfg(feature = "steam-runtime")]
const RUN_WIDTH: f32 = 400.0;
#[cfg(not(feature = "steam-runtime"))]
const RUN_WIDTH: f32 = 560.0;
#[cfg(feature = "steam-runtime")]
const LOCAL_X: f32 = 470.0;
#[cfg(not(feature = "steam-runtime"))]
const LOCAL_X: f32 = 700.0;
#[cfg(feature = "steam-runtime")]
const LOCAL_WIDTH: f32 = 500.0;
#[cfg(not(feature = "steam-runtime"))]
const LOCAL_WIDTH: f32 = 830.0;
#[cfg(feature = "steam-runtime")]
const STEAM_X: f32 = 1010.0;
#[cfg(feature = "steam-runtime")]
const STEAM_WIDTH: f32 = 550.0;
#[cfg(feature = "steam-runtime")]
const BOARD_HEADING_TOP: f32 = 130.0;
#[cfg(not(feature = "steam-runtime"))]
const BOARD_HEADING_TOP: f32 = 146.0;
#[cfg(feature = "steam-runtime")]
const BOARD_ROW_TOP: f32 = 190.0;
#[cfg(not(feature = "steam-runtime"))]
const BOARD_ROW_TOP: f32 = 210.0;
const BOARD_ROW_STEP: f32 = 42.0;
const BOARD_ROW_HEIGHT: f32 = 34.0;
#[cfg(feature = "steam-runtime")]
const RUN_LINE_TOP: f32 = 92.0;
#[cfg(not(feature = "steam-runtime"))]
const RUN_LINE_TOP: f32 = 132.0;
#[cfg(feature = "steam-runtime")]
const SCORE_TOP: f32 = 148.0;
#[cfg(not(feature = "steam-runtime"))]
const SCORE_TOP: f32 = 202.0;
#[cfg(feature = "steam-runtime")]
const RECORDS_TOP: f32 = 252.0;
#[cfg(not(feature = "steam-runtime"))]
const RECORDS_TOP: f32 = 320.0;
#[cfg(feature = "steam-runtime")]
const PLAY_X: f32 = 640.0;
#[cfg(feature = "steam-runtime")]
const MENU_X: f32 = 960.0;
#[cfg(not(feature = "steam-runtime"))]
const PLAY_X: f32 = 360.0;
#[cfg(not(feature = "steam-runtime"))]
const MENU_X: f32 = 720.0;
const ACTIONS_Y: f32 = 760.0;

/// The end-of-run panel and the controls inside it.
#[derive(Resource, Default)]
pub struct Summary {
    root: Option<Entity>,
    play: Option<Entity>,
    /// The way back to the main menu, beside *play again*.
    menu: Option<Entity>,
    /// The lines the run's own numbers go on: its rounds, its score, and the
    /// records it has to beat.
    run: Option<Entity>,
    score: Option<Entity>,
    records: Option<Entity>,
    steam_rows: Vec<Entity>,
    /// Those numbers themselves, so the lines can be written again — in the
    /// other language, if the player changes it while the panel is up.
    numbers: Numbers,
}

/// One finished run's numbers.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Numbers {
    rounds: u32,
    best_round: u32,
    score: u64,
}

impl Summary {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }
}

/// Bank the finished run and stand the summary up.
pub fn on_run_lost(world: &mut World) {
    if world.resource::<Summary>().is_open() {
        return;
    }
    let (mode, rounds, best_round, score) = {
        let game = world.resource::<Game>();
        (
            game.0.mode,
            game.0.rounds_survived(),
            game.0.best_round_damage,
            game.0.score,
        )
    };
    let newly = {
        let mut meta = world.resource_mut::<Meta>();
        let mut newly = meta.profile.bank(score, best_round);
        newly.extend(meta.profile.enter_arcade_summary());
        meta.dirty = true;
        newly
    };
    flush(world);
    #[cfg(feature = "steam-runtime")]
    super::steam_leaderboard::submit(world, score);
    super::notice::announce_unlocks(world, &newly);
    // The run is over: there is nothing left to play until the next one, so the
    // menu's *continue* has nothing to offer from here on — and the save a
    // round end would have written is taken down with it.
    super::meta::discard_run(world, mode);
    // The failed board has already faded by the time the normal transition gets
    // here. Reset before the panel is built so its pose comes from the player's
    // interface frame rather than the container's last gameplay rotation.
    flow::reset_for_interface(world);
    flow::set(world, Run::Over);
    log::info!("run over: {rounds} rounds, best round {best_round} damage, {score} score");
    open(world, rounds, best_round, score);
}

fn open(world: &mut World, rounds: u32, best_round: u32, score: u64) {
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
    // The run's numbers stay in their own column. Steam builds put the local
    // room board and the global board beside them, so the run is read against
    // both without either top-ten list crossing the panel edge.
    let line = LabelBuilder::new("")
        .font_size(24.0)
        .colored(Color::rgb(0.88, 0.93, 1.0))
        .aligned(TextAlign::Center)
        .wrapping(TextWrap::Word)
        .spawn(
            world,
            UiNode::at(Vec2::new(RUN_X, RUN_LINE_TOP), Vec2::new(RUN_WIDTH, 48.0)),
            Some(root),
        );
    let score_line = LabelBuilder::new("")
        .font_size(54.0)
        .colored(Color::rgb(0.55, 0.92, 1.0))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::at(Vec2::new(RUN_X, SCORE_TOP), Vec2::new(RUN_WIDTH, 84.0)),
            Some(root),
        );
    let records = LabelBuilder::new("")
        .font_size(20.0)
        .colored(Color::rgb(0.72, 0.78, 0.90))
        .aligned(TextAlign::Center)
        .wrapping(TextWrap::Word)
        .spawn(
            world,
            UiNode::at(Vec2::new(RUN_X, RECORDS_TOP), Vec2::new(RUN_WIDTH, 84.0)),
            Some(root),
        );

    // The local board, under its own heading. Its lines are fixed the moment
    // the panel opens — the run is banked before this — so they wear their keys
    // and the engine keeps them in the player's language.
    #[cfg(feature = "steam-runtime")]
    let local_heading = Key::LeaderboardLocalHeading;
    #[cfg(not(feature = "steam-runtime"))]
    let local_heading = Key::Leaderboard;
    panel::translated_label(
        world,
        root,
        local_heading,
        UiNode::at(
            Vec2::new(LOCAL_X, BOARD_HEADING_TOP),
            Vec2::new(LOCAL_WIDTH, 50.0),
        ),
        40.0,
        Color::WHITE,
    );
    let scores = world.resource::<Meta>().profile.leaderboard.clone();
    if scores.is_empty() {
        panel::translated_label(
            world,
            root,
            Key::LeaderboardEmpty,
            UiNode::at(
                Vec2::new(LOCAL_X + 40.0, BOARD_ROW_TOP),
                Vec2::new(LOCAL_WIDTH - 80.0, BOARD_ROW_HEIGHT),
            ),
            28.0,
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
                    Vec2::new(LOCAL_X + 30.0, BOARD_ROW_TOP + slot as f32 * BOARD_ROW_STEP),
                    Vec2::new(LOCAL_WIDTH - 60.0, BOARD_ROW_HEIGHT),
                ),
                25.0,
                color,
            );
        }
    }
    let steam_rows = add_steam_column(world, root);

    // Two fixed words: their keys go on the labels and the engine keeps them in
    // the player's language. *Play again* starts the next run on the spot; *main
    // menu* goes back to the title instead, for a player who is done.
    let tile = super::block_ui::number_tile();
    let play = super::block_ui::paired_button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(PLAY_X, ACTIONS_Y), 0.08),
        &tile,
        Key::PlayAgain,
    )
    .cube;
    let menu = super::block_ui::paired_button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(MENU_X, ACTIONS_Y), 0.08),
        &tile,
        Key::BackToMenu,
    )
    .cube;

    // The run that has just ended had no interface over it, so the summary is
    // summoned in front of the player and then left there: it is a thing
    // standing in the world, not a label on the player's face, so looking
    // around does not carry it along.
    panel::stand(world, root);
    super::block_ui::open(world, root);
    let mut summary = world.resource_mut::<Summary>();
    summary.root = Some(root);
    summary.play = Some(play);
    summary.menu = Some(menu);
    summary.run = Some(line);
    summary.score = Some(score_line);
    summary.records = Some(records);
    summary.steam_rows = steam_rows;
    summary.numbers = Numbers {
        rounds,
        best_round,
        score,
    };
    drop(summary);
    refresh_text(world);
    log::debug!("run summary up");
}

/// Put the open panel back in front of the player.
///
/// The panel stands in the world, so nothing moves it while the player looks
/// around - but a recentred play space (see [`super::recenter`]) moves the
/// player out from under it, and the run's numbers have to be read from the
/// front.
pub(crate) fn replace_in_front(world: &mut World) {
    let root = world
        .get_resource::<Summary>()
        .and_then(|summary| summary.root);
    if let Some(root) = root {
        panel::in_front(world, root);
    }
}

pub(crate) fn close(world: &mut World) {
    let root = world.resource_mut::<Summary>().root.take();
    if let Some(root) = root {
        super::block_ui::close(world, root);
        super::fade::dismiss(world, root);
    }
    let mut summary = world.resource_mut::<Summary>();
    summary.play = None;
    summary.menu = None;
    summary.run = None;
    summary.score = None;
    summary.records = None;
    summary.steam_rows.clear();
}

/// Start a fresh run.
fn play_again(world: &mut World) {
    // The run starts before the panel it replaces is stood down: that is what
    // tells the fade the summary is fading *into* a run (see
    // [`super::fade::dismiss`]).
    let mode = world.resource::<Game>().0.mode;
    flow::start_run_in(world, mode);
    if mode == crate::sim::GameMode::Arcade {
        super::fade::replace(world, super::fade::Panel::ArcadeBriefing);
    } else {
        close(world);
    }
}

/// Go back to the title screen, leaving the finished run behind.
fn back_to_menu(world: &mut World) {
    flow::begin_return_to_title(world);
    close(world);
    log::debug!("back to the main menu");
}

/// Keep the records line in step, and act on whatever was clicked.
pub fn update(world: &mut World) {
    if !world.resource::<Summary>().is_open() {
        return;
    }
    refresh_text(world);
    let (play, menu) = {
        let summary = world.resource::<Summary>();
        (summary.play, summary.menu)
    };
    if let Some(pressed) = super::block_ui::take_pressed(world) {
        if Some(pressed) == play {
            play_again(world);
            return;
        }
        if Some(pressed) == menu {
            back_to_menu(world);
            return;
        }
    }
}

/// Open the summary straight away, for iterating on the panel without playing a
/// whole run first.
pub fn debug_open(app: &mut draclyn::App) {
    flow::reset_for_interface(&mut app.world);
    open(&mut app.world, 21, 12, 2400);
}

#[cfg(feature = "steam-runtime")]
fn add_steam_column(world: &mut World, root: Entity) -> Vec<Entity> {
    use crate::game::steam_leaderboard;

    panel::translated_label(
        world,
        root,
        Key::LeaderboardSteamHeading,
        UiNode::at(
            Vec2::new(STEAM_X, BOARD_HEADING_TOP),
            Vec2::new(STEAM_WIDTH, 50.0),
        ),
        40.0,
        Color::WHITE,
    );
    let rows = (0..steam_leaderboard::ENTRIES)
        .map(|slot| {
            panel::label(
                world,
                root,
                "",
                UiNode::at(
                    Vec2::new(STEAM_X + 20.0, BOARD_ROW_TOP + slot as f32 * BOARD_ROW_STEP),
                    Vec2::new(STEAM_WIDTH - 40.0, BOARD_ROW_HEIGHT),
                ),
                23.0,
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

fn refresh_text(world: &mut World) {
    let language = i18n::language_of(world);
    let writes: Vec<(Entity, String)> = {
        let summary = world.resource::<Summary>();
        let meta = world.resource::<Meta>();
        let numbers = summary.numbers;
        [
            (
                summary.run,
                Key::RoundsAndBest {
                    rounds: numbers.rounds,
                    best: numbers.best_round,
                },
            ),
            (
                summary.score,
                Key::Score {
                    score: numbers.score,
                },
            ),
            (
                summary.records,
                Key::BestScore {
                    score: meta.profile.best_score,
                    damage: meta.profile.best_round_damage,
                },
            ),
        ]
        .into_iter()
        .filter_map(|(entity, key)| Some((entity?, key.tr(language).into_owned())))
        .collect()
    };
    for (entity, content) in writes {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            if text.content != content {
                text.content = content;
            }
        }
    }
    refresh_steam_text(world);
}

#[cfg(feature = "steam-runtime")]
fn refresh_steam_text(world: &mut World) {
    let rows = world.resource::<Summary>().steam_rows.clone();
    super::steam_leaderboard::fill_rows(world, &rows);
}

#[cfg(not(feature = "steam-runtime"))]
fn refresh_steam_text(_world: &mut World) {}

#[cfg(test)]
mod tests;
