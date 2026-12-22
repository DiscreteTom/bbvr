//! The panel that stands in front of the player when a run ends.
//!
//! There is no shop behind it: the run's numbers on the left, the machine's
//! leaderboard on the right (where the run has just landed), and two buttons —
//! *play again* and *main menu* — are the whole of the interface between one run
//! and the next.

use draclyn::ecs::prelude::{Entity, Resource, World};
#[cfg(test)]
use draclyn::Transform;
#[cfg(all(test, feature = "steam-runtime"))]
use draclyn::UiNode;
use draclyn::{I18nKey, TextWrap, UiText};

use crate::game::components::Game;
use crate::game::flow::{self, Run};
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel;

#[cfg(test)]
use panel::{CANVAS, METERS};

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
    #[cfg(feature = "steam-runtime")]
    let doc = crate::assets::prefabs::panels::summary_steam::prefab();
    #[cfg(not(feature = "steam-runtime"))]
    let doc = crate::assets::prefabs::panels::summary::prefab();
    let Some((root, (line, score_line, records, steam_rows, play, menu))) =
        panel::load(world, doc, |p| {
            let local = if cfg!(feature = "steam-runtime") {
                Key::LeaderboardLocalHeading
            } else {
                Key::Leaderboard
            };
            Ok((
                p.text("run")?,
                p.text("score")?,
                p.text("records")?,
                p.scores(local)?,
                p.button("play", Some(Key::PlayAgain))?.cube,
                p.button("menu", Some(Key::BackToMenu))?.cube,
            ))
        })
    else {
        return;
    };
    for label in [line, records] {
        if let Some(mut text) = world.get_mut::<UiText>(label) {
            text.wrap = TextWrap::Word;
        }
    }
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
