//! The panel that stands in front of the player when a run ends.
//!
//! There is no shop behind it: the run's numbers and two buttons — *play again*
//! and *main menu* — are the whole of the interface between one run and the
//! next.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, place_panel_in_front, Color, I18nKey, LabelBuilder, PanelBuilder, TextAlign,
    Transform, UiEvent, UiEvents, UiNode, UiPresenter, UiText, Vec2,
};

use crate::game::components::Game;
use crate::game::flow::{self, Run};
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::game::panel;

use panel::{CANVAS, DISTANCE, HEIGHT, METERS};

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
    let (rounds, best_round, score) = {
        let game = world.resource::<Game>();
        (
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
    // menu's *continue* has nothing to offer from here on.
    flow::set(world, Run::Over);
    log::info!("run over: {rounds} rounds, best round {best_round} damage, {score} score");
    open(world, rounds, best_round, score);
}

fn open(world: &mut World, rounds: u32, best_round: u32, score: u64) {
    let root = world
        .spawn((UiPresenter::panel(CANVAS, METERS), Transform::default()))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.05, 0.06, 0.09, 0.97))
        .corner_radius(24.0)
        .border(Color::rgba(0.26, 0.32, 0.42, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    // There is no heading: the run's numbers and the two buttons are the whole
    // panel, so nothing stands between the player and how the run went. The
    // run's own lines carry numbers, so they are written by `refresh_text`, in
    // whatever language is current when it runs.
    let line = LabelBuilder::new("")
        .font_size(32.0)
        .colored(Color::rgb(0.88, 0.93, 1.0))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(Vec2::new(CANVAS.x, 44.0), 240.0),
            Some(root),
        );
    let score_line = LabelBuilder::new("")
        .font_size(64.0)
        .colored(Color::rgb(0.55, 0.92, 1.0))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(Vec2::new(CANVAS.x, 78.0), 320.0),
            Some(root),
        );
    let records = LabelBuilder::new("")
        .font_size(24.0)
        .colored(Color::rgb(0.72, 0.78, 0.90))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(Vec2::new(CANVAS.x, 34.0), 440.0),
            Some(root),
        );

    // Two fixed words: their keys go on the labels and the engine keeps them in
    // the player's language. *Play again* starts the next run on the spot; *main
    // menu* goes back to the title instead, for a player who is done.
    let play = panel::translated_button(
        world,
        root,
        UiNode::bar(Vec2::new(520.0, 84.0), 596.0),
        30.0,
        Key::PlayAgain,
    );
    let menu = panel::translated_button(
        world,
        root,
        UiNode::bar(Vec2::new(420.0, 72.0), 708.0),
        26.0,
        Key::BackToMenu,
    );

    // The panel is summoned in front of the player and then left there: it is a
    // thing standing in the world, not a label on the player's face, so looking
    // around does not carry it along.
    place_panel_in_front(world, root, DISTANCE, HEIGHT);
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
    log::info!("run summary up");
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
        place_panel_in_front(world, root, DISTANCE, HEIGHT);
    }
}

fn close(world: &mut World) {
    let root = world.resource_mut::<Summary>().root.take();
    if let Some(root) = root {
        despawn_recursive(world, root);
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
    close(world);
    flow::start_run(world);
}

/// Go back to the title screen, leaving the finished run behind.
fn back_to_menu(world: &mut World) {
    close(world);
    flow::set(world, Run::Title);
    log::info!("back to the main menu");
}

/// Keep the records line in step, and act on whatever was clicked.
pub fn update(world: &mut World) {
    if !world.resource::<Summary>().is_open() {
        return;
    }
    refresh_text(world);
    if let Some(root) = world.resource::<Summary>().root {
        panel::report_desktop_pointer(world, root);
    }

    let events = world.resource::<UiEvents>().0.clone();
    let (play, menu) = {
        let summary = world.resource::<Summary>();
        (summary.play, summary.menu)
    };
    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        if Some(entity) == play {
            play_again(world);
            return;
        }
        if Some(entity) == menu {
            back_to_menu(world);
            return;
        }
    }
}

/// Open the summary straight away, for iterating on the panel without playing a
/// whole run first.
pub fn debug_open(app: &mut draclyn::App) {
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
    use draclyn::{Camera, Quat, Time, UiEvents, UiPointers, Vec3};

    use crate::game::components::{Aim, CubePose};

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
        assert!(
            (placed.translation - Vec3::new(0.0, 1.5, -1.4)).length() < 1e-3,
            "the panel is back in front of the camera at {:?}",
            placed.translation
        );
    }
}
