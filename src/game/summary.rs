//! The panel that stands in front of the player when a run ends.
//!
//! There is no shop behind it: the run's numbers and one button are the whole
//! of the interface between one run and the next.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, place_panel_in_front, ButtonBuilder, Color, LabelBuilder, PanelBuilder,
    TextAlign, Transform, UiEvent, UiEvents, UiNode, UiPresenter, UiText, Vec2,
};

use crate::game::components::{Game, Views};
use crate::game::meta::{flush, Meta};
use crate::game::panel;
use crate::sim::Sim;

use panel::{CANVAS, DISTANCE, HEIGHT, METERS};

/// The end-of-run panel and the controls inside it.
#[derive(Resource, Default)]
pub struct Summary {
    root: Option<Entity>,
    play: Option<Entity>,
    best: Option<Entity>,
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
    LabelBuilder::new("THE CUBE IS FULL")
        .font_size(52.0)
        .colored(Color::WHITE)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(Vec2::new(CANVAS.x, 64.0), 70.0),
            Some(root),
        );
    LabelBuilder::new(format!(
        "{rounds} ROUNDS      BEST ROUND {best_round} DAMAGE"
    ))
    .font_size(32.0)
    .colored(Color::rgb(0.88, 0.93, 1.0))
    .aligned(TextAlign::Center)
    .spawn(
        world,
        UiNode::bar(Vec2::new(CANVAS.x, 44.0), 190.0),
        Some(root),
    );
    LabelBuilder::new(format!("SCORE {score}"))
        .font_size(64.0)
        .colored(Color::rgb(0.55, 0.92, 1.0))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(Vec2::new(CANVAS.x, 78.0), 300.0),
            Some(root),
        );
    let best = LabelBuilder::new("")
        .font_size(24.0)
        .colored(Color::rgb(0.72, 0.78, 0.90))
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(Vec2::new(CANVAS.x, 34.0), 420.0),
            Some(root),
        );

    let play = ButtonBuilder::new("PLAY AGAIN")
        .font_size(30.0)
        .colored(Color::rgb(0.94, 0.96, 1.0))
        .corner_radius(12.0)
        .fill_normal(Color::rgba(0.17, 0.20, 0.28, 1.0))
        .fill_hover(Color::rgba(0.25, 0.30, 0.40, 1.0))
        .fill_pressed(Color::rgba(0.12, 0.15, 0.22, 1.0))
        .border(Color::rgba(0.36, 0.42, 0.54, 1.0))
        .border_width(2.0)
        .spawn(
            world,
            UiNode::bar(Vec2::new(520.0, 84.0), 600.0),
            Some(root),
        );

    place_panel_in_front(world, root, DISTANCE, HEIGHT);
    let mut summary = world.resource_mut::<Summary>();
    summary.root = Some(root);
    summary.play = Some(play);
    summary.best = Some(best);
    drop(summary);
    refresh_text(world);
    log::info!("run summary up");
}

fn close(world: &mut World) {
    let root = world.resource_mut::<Summary>().root.take();
    if let Some(root) = root {
        despawn_recursive(world, root);
    }
    let mut summary = world.resource_mut::<Summary>();
    summary.play = None;
    summary.best = None;
}

/// Start a fresh run.
fn play_again(world: &mut World) {
    close(world);
    forget_views(world);
    super::sync::restore_the_room(world);
    world.resource_mut::<Game>().0 = Sim::new(crate::game::input::fresh_seed());
    log::info!("new run");
}

/// Drop every mesh the view is tracking so the next run rebuilds the cube.
fn forget_views(world: &mut World) {
    let cells = world.resource::<Views>().cells.clone();
    for entity in cells.into_iter().flatten() {
        despawn_recursive(world, entity);
    }
    super::balls::forget(world);
    world.resource_mut::<Views>().forget();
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
    let play = world.resource::<Summary>().play;
    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        if Some(entity) == play {
            play_again(world);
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
    let line = {
        let meta = world.resource::<Meta>();
        format!(
            "BEST SCORE {}      BEST ROUND {} DAMAGE",
            meta.profile.best_score, meta.profile.best_round_damage
        )
    };
    if let Some(entity) = world.resource::<Summary>().best {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            text.content = line;
        }
    }
}
