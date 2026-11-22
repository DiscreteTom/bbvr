//! The panel that stands in front of the player when a run ends.
//!
//! There is no shop behind it: the run's numbers on the left, the machine's
//! leaderboard on the right (where the run has just landed), and two buttons —
//! *play again* and *main menu* — are the whole of the interface between one run
//! and the next.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    Color, I18nKey, LabelBuilder, PanelBuilder, TextAlign, Transform, UiNode, UiText, Vec2,
};

use crate::game::components::{Game, PanelRoot};
use crate::game::flow::{self, Run};
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel;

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
    {
        let mut meta = world.resource_mut::<Meta>();
        meta.profile.bank(score, best_round);
        meta.dirty = true;
    }
    flush(world);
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
    // The panel is two columns: the run's own numbers on the left, and the
    // machine's leaderboard on the right, so the run that has just finished is
    // read against the ones before it. The numbers carry values, so they are
    // written by `refresh_text`, in whatever language is current when it runs.
    let line = LabelBuilder::new("")
        .font_size(30.0)
        .colored(Color::rgb(0.88, 0.93, 1.0))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::at(Vec2::new(70.0, 150.0), Vec2::new(680.0, 44.0)),
            Some(root),
        );
    let score_line = LabelBuilder::new("")
        .font_size(64.0)
        .colored(Color::rgb(0.55, 0.92, 1.0))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::at(Vec2::new(70.0, 216.0), Vec2::new(680.0, 80.0)),
            Some(root),
        );
    let records = LabelBuilder::new("")
        .font_size(24.0)
        .colored(Color::rgb(0.72, 0.78, 0.90))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::at(Vec2::new(70.0, 326.0), Vec2::new(680.0, 70.0)),
            Some(root),
        );

    // The leaderboard, under its own heading. Its lines are fixed the moment the
    // panel opens — the run is banked before this — so they wear their keys and
    // the engine keeps them in the player's language.
    panel::translated_label(
        world,
        root,
        Key::Leaderboard,
        UiNode::at(Vec2::new(850.0, 146.0), Vec2::new(680.0, 50.0)),
        40.0,
        Color::WHITE,
    );
    let scores = world.resource::<Meta>().profile.leaderboard.clone();
    if scores.is_empty() {
        panel::translated_label(
            world,
            root,
            Key::LeaderboardEmpty,
            UiNode::at(Vec2::new(950.0, 216.0), Vec2::new(480.0, 40.0)),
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
                    Vec2::new(950.0, 216.0 + slot as f32 * 54.0),
                    Vec2::new(480.0, 40.0),
                ),
                28.0,
                color,
            );
        }
    }

    // Two fixed words: their keys go on the labels and the engine keeps them in
    // the player's language. *Play again* starts the next run on the spot; *main
    // menu* goes back to the title instead, for a player who is done.
    let tile = super::block_ui::number_tile();
    let play = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(400.0, 680.0), 0.08),
        &tile,
        Key::PlayAgain,
    )
    .cube;
    let menu = super::block_ui::button(
        world,
        root,
        super::block_ui::local(CANVAS, METERS, Vec2::new(1200.0, 680.0), 0.08),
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::{Camera, Quat, Time, UiEvents, UiPointers, UiPresenter, Vec3};

    use crate::game::components::{Aim, CubePose, Game};
    use crate::sim::Sim;

    /// A world with a camera and an open summary whose root is already placed,
    /// plus the resources `update` reads. Nothing else is set up: the test is
    /// about where the panel is, not what is written on it.
    fn world_with_open_summary() -> (World, Entity, Entity) {
        let mut world = World::default();
        world.init_resource::<Time>();
        let camera = world
            .spawn((
                Camera::default_3d(),
                Transform {
                    translation: Vec3::new(0.0, 1.6, 0.0),
                    ..Default::default()
                },
            ))
            .id();
        let root = world
            .spawn((
                UiPresenter::panel(CANVAS, METERS),
                Transform {
                    translation: Vec3::new(0.2, 1.4, -1.3),
                    rotation: Quat::from_rotation_y(0.6),
                    ..Default::default()
                },
            ))
            .id();
        world.insert_resource(Summary {
            root: Some(root),
            ..Default::default()
        });
        world.insert_resource(Meta::default());
        world.insert_resource(UiEvents::default());
        world.insert_resource(UiPointers::default());
        world.insert_resource(Aim::default());
        world.insert_resource(CubePose::default());
        (world, camera, root)
    }

    /// The panel is a thing standing in the world, not a label on the player's
    /// face. A frame that follows the head would be carried along by every turn;
    /// the design's own rule is that nothing the player has to read follows
    /// their head, so the panel holds the place it was put.
    #[test]
    fn an_open_summary_holds_its_place_as_the_head_turns() {
        let (mut world, camera, root) = world_with_open_summary();
        let placed = *world.get::<Transform>(root).expect("the panel");

        // The player looks somewhere else and steps aside.
        *world.get_mut::<Transform>(camera).expect("the camera") = Transform {
            translation: Vec3::new(1.1, 1.5, 0.4),
            rotation: Quat::from_rotation_y(-1.0),
            ..Default::default()
        };
        update(&mut world);

        let after = *world.get::<Transform>(root).expect("the panel");
        assert_eq!(
            (after.translation, after.rotation),
            (placed.translation, placed.rotation),
            "the panel is fixed in the world"
        );
    }

    /// A recentred play space moves the player out from under a panel that is
    /// standing in the world, so the open summary goes back in front of them.
    #[test]
    fn a_recentred_play_space_puts_the_open_summary_back_in_front() {
        let (mut world, _camera, root) = world_with_open_summary();
        // Somewhere off to the side and behind, where a recentre can leave a
        // panel that was in front of the player a moment ago.
        *world.get_mut::<Transform>(root).expect("the panel") = Transform {
            translation: Vec3::new(3.0, 1.0, 2.0),
            rotation: Quat::from_rotation_y(1.0),
            ..Default::default()
        };
        world.insert_resource(crate::game::recenter::test_support::recentred_play_space(
            Some(crate::game::recenter::test_support::standing_at_the_origin()),
        ));

        crate::game::recenter::follow(&mut world);

        let placed = *world.get::<Transform>(root).expect("the panel");
        let ahead = Vec3::new(0.0, 1.6 + panel::HEIGHT, -panel::DISTANCE);
        assert!(
            (placed.translation - ahead).length() < 1e-3,
            "the panel is back in front of the camera at {:?}",
            placed.translation
        );
    }

    /// The run is banked *before* the summary is drawn, so the board the player
    /// reads is the one their run has just landed on — and it names their score.
    #[test]
    fn a_finished_run_is_banked_and_shown_on_the_leaderboard() {
        let mut world = World::default();
        world.init_resource::<Time>();
        world.spawn((Camera::default_3d(), Transform::default()));
        world.insert_resource(Summary::default());
        world.insert_resource(Meta::default());
        world.insert_resource(UiEvents::default());
        world.insert_resource(UiPointers::default());
        world.insert_resource(crate::game::flow::Run::default());
        let mut sim = Sim::new(7);
        sim.score = 4137;
        world.insert_resource(Game(sim));

        on_run_lost(&mut world);

        assert!(world.resource::<Summary>().is_open(), "the summary is up");
        assert_eq!(
            world.resource::<Meta>().profile.leaderboard,
            vec![4137],
            "the run went on the board"
        );
        let mut query = QueryState::<&draclyn::UiText>::new(&mut world);
        let shown: Vec<String> = query
            .iter(&world)
            .map(|text| text.content.clone())
            .collect();
        assert!(
            shown.iter().any(|text| text.contains("4137")),
            "the board on the panel names the run: {shown:?}"
        );
        let mut buttons = QueryState::<&crate::game::block_ui::BlockButton>::new(&mut world);
        assert_eq!(
            buttons.iter(&world).count(),
            2,
            "play again and main menu are one-hit-point cubes"
        );
        let play = world
            .get::<Transform>(world.resource::<Summary>().play.expect("play again"))
            .expect("the play-again cube is placed")
            .translation;
        let menu = world
            .get::<Transform>(world.resource::<Summary>().menu.expect("main menu"))
            .expect("the main-menu cube is placed")
            .translation;
        assert!(
            (play.y - menu.y).abs() < 1e-6,
            "the summary actions share a horizontal row: {play:?} vs {menu:?}"
        );
        assert!(
            play.x < menu.x,
            "play again is the left action and main menu the right: {play:?} vs {menu:?}"
        );
    }

    /// Button words are separate world panels from the summary backdrop. Their
    /// depth order can flip as the player's eye moves, so they use a later named
    /// canvas band and always compose after the dark panel.
    #[test]
    fn summary_button_words_compose_after_the_backdrop_at_any_head_pose() {
        let mut world = World::default();
        world.init_resource::<Time>();
        world.spawn((Camera::default_3d(), Transform::default()));
        world.insert_resource(Summary::default());
        world.insert_resource(Meta::default());
        world.insert_resource(UiEvents::default());
        world.insert_resource(UiPointers::default());
        world.insert_resource(crate::game::flow::Run::default());
        world.insert_resource(Game(Sim::new(7)));

        on_run_lost(&mut world);

        let root = world.resource::<Summary>().root.expect("the summary root");
        let backdrop = panel_layer(&world, root);
        let mut buttons = QueryState::<&crate::game::block_ui::BlockButton>::new(&mut world);
        let labels: Vec<Entity> = buttons.iter(&world).map(|button| button.0.label).collect();
        assert_eq!(
            labels.len(),
            2,
            "play again and main menu are both labelled"
        );
        for label in labels {
            assert!(
                panel_layer(&world, label) > backdrop,
                "every action word uses a later named band than the summary backdrop"
            );
        }
    }

    fn panel_layer(world: &World, entity: Entity) -> draclyn::SortingLayer {
        world
            .get::<UiPresenter>(entity)
            .expect("a world panel presenter")
            .layer
    }
}
