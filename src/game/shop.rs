//! The shop: the panel that opens after a run, and the pointer that drives it.
//!
//! It is a panel in the world rather than a screen overlay because that is what
//! a headset can point at: the XR module turns each controller's aim ray into a
//! UI pointer. On the desktop there are no controllers, so the same aim ray is
//! reported here as a pointer by hand — the shop behaves identically in the
//! preview window and in the headset, and the gun's own aim line is the cursor.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    despawn_recursive, place_panel_in_front, ButtonBuilder, Color, LabelBuilder, PanelBuilder,
    TextAlign, Transform, UiEvent, UiEvents, UiNode, UiPresenter, UiText, Vec2,
};

use crate::game::components::{Game, Views};
use crate::game::meta::{flush, Meta};
use crate::game::panel;
use crate::sim::ball_types::BallType;
use crate::sim::profile::Standing;
use crate::sim::tuning::COIN_PAYOUT_PER_ROUND;
use crate::sim::Sim;

use panel::{CANVAS, DISTANCE, HEIGHT, METERS};

/// The shop's panel and the controls inside it.
#[derive(Resource, Default)]
pub struct Shop {
    root: Option<Entity>,
    rows: Vec<(Entity, BallType)>,
    play: Option<Entity>,
    coins: Option<Entity>,
    summary: Option<Entity>,
}

impl Shop {
    pub fn is_open(&self) -> bool {
        self.root.is_some()
    }
}

/// Bank the finished run and open the shop.
pub fn on_run_lost(world: &mut World) {
    if world.resource::<Shop>().is_open() {
        return;
    }
    let (coins, rounds, score, best_round) = {
        let game = world.resource::<Game>();
        (
            game.0.coins,
            game.0.rounds_survived(),
            game.0.score,
            game.0.best_round_damage,
        )
    };
    // A run that finds no coins still has to make progress toward the shop, so
    // surviving rounds pays on its own.
    let payout = rounds * COIN_PAYOUT_PER_ROUND;
    log::info!("run over: {rounds} rounds, best round {best_round} damage, {score} score, {coins} coins found, {payout} paid");
    {
        let mut meta = world.resource_mut::<Meta>();
        meta.profile.bank(coins + payout, rounds, score);
        meta.dirty = true;
    }
    flush(world);
    open(world, rounds, best_round, payout);
}

fn open(world: &mut World, rounds: u32, best_round: u32, payout: u32) {
    let root = world
        .spawn((UiPresenter::panel(CANVAS, METERS), Transform::default()))
        .id();
    PanelBuilder::new()
        .fill(Color::rgba(0.05, 0.06, 0.09, 0.97))
        .corner_radius(24.0)
        .border(Color::rgba(0.26, 0.32, 0.42, 1.0))
        .border_width(2.0)
        .spawn(world, UiNode::full_rect(), Some(root));
    LabelBuilder::new("SHOP")
        .font_size(58.0)
        .colored(Color::WHITE)
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::bar(Vec2::new(CANVAS.x, 70.0), 40.0), Some(root));
    let coins = LabelBuilder::new("")
        .font_size(32.0)
        .colored(Color::rgb(1.0, 0.82, 0.25))
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::bar(Vec2::new(CANVAS.x, 50.0), 118.0), Some(root));
    let summary = LabelBuilder::new("")
        .font_size(24.0)
        .colored(Color::rgb(0.72, 0.78, 0.90))
        .aligned(TextAlign::Center)
        .spawn(world, UiNode::bar(Vec2::new(CANVAS.x, 34.0), 176.0), Some(root));

    let mut rows = Vec::new();
    for (index, ball) in BallType::ALL.into_iter().enumerate() {
        let y = 228.0 + index as f32 * 104.0;
        LabelBuilder::new(ball.name())
            .font_size(30.0)
            // The ball's own look, so a player can see which ball is which
            // without holding anything.
            .colored(crate::game::tuning::ball_color(ball))
            .spawn(
                world,
                UiNode::at(Vec2::new(92.0, y), Vec2::new(700.0, 36.0)),
                Some(root),
            );
        LabelBuilder::new(ball.blurb())
            .font_size(19.0)
            .colored(Color::rgb(0.62, 0.66, 0.76))
            .spawn(
                world,
                UiNode::at(Vec2::new(92.0, y + 36.0), Vec2::new(700.0, 28.0)),
                Some(root),
            );
        let button = shop_button(world, root, UiNode::at(Vec2::new(830.0, y), Vec2::new(670.0, 72.0)));
        rows.push((button, ball));
    }
    let play = shop_button(
        world,
        root,
        UiNode::bar(Vec2::new(520.0, 84.0), 780.0),
    );
    if let Some(mut text) = world.get_mut::<UiText>(play) {
        text.content = "PLAY AGAIN".to_string();
    }

    place_panel_in_front(world, root, DISTANCE, HEIGHT);
    let mut shop = world.resource_mut::<Shop>();
    shop.root = Some(root);
    shop.rows = rows;
    shop.play = Some(play);
    shop.coins = Some(coins);
    shop.summary = Some(summary);
    drop(shop);
    set_summary(world, rounds, best_round, payout);
    log::info!("shop opened");
}

/// The run's measurement: rounds survived and the best round come first, then
/// the score. The player should leave with a number to beat, not a verdict.
fn set_summary(world: &mut World, rounds: u32, best_round: u32, payout: u32) {
    let Some(entity) = world.resource::<Shop>().summary else {
        return;
    };
    let line = format!(
        "SURVIVED {rounds} ROUNDS      BEST ROUND {best_round} DAMAGE      {} COINS EARNED",
        payout + world.resource::<Game>().0.coins
    );
    if let Some(mut text) = world.get_mut::<UiText>(entity) {
        text.content = line;
    }
}

fn shop_button(world: &mut World, root: Entity, node: UiNode) -> Entity {
    ButtonBuilder::new("")
        .font_size(28.0)
        .colored(Color::rgb(0.94, 0.96, 1.0))
        .corner_radius(12.0)
        .fill_normal(Color::rgba(0.17, 0.20, 0.28, 1.0))
        .fill_hover(Color::rgba(0.25, 0.30, 0.40, 1.0))
        .fill_pressed(Color::rgba(0.12, 0.15, 0.22, 1.0))
        .border(Color::rgba(0.36, 0.42, 0.54, 1.0))
        .border_width(2.0)
        .spawn(world, node, Some(root))
}

fn close(world: &mut World) {
    let root = world.resource_mut::<Shop>().root.take();
    if let Some(root) = root {
        despawn_recursive(world, root);
    }
    let mut shop = world.resource_mut::<Shop>();
    shop.rows.clear();
    shop.play = None;
    shop.coins = None;
    shop.summary = None;
}

/// Start a fresh run with the ball the player has equipped.
fn play_again(world: &mut World) {
    let ball = world.resource::<Meta>().profile.equipped;
    close(world);
    forget_views(world);
    super::sync::restore_the_room(world);
    world.resource_mut::<Game>().0 = Sim::with_ball(crate::game::input::fresh_seed(), ball);
    log::info!("new run with the {ball:?} ball");
}

/// Drop every mesh the view is tracking so the next run rebuilds the room.
fn forget_views(world: &mut World) {
    let cells = world.resource::<Views>().cells.clone();
    for entity in cells.into_iter().flatten() {
        despawn_recursive(world, entity);
    }
    super::trail::forget(world);
    world.resource_mut::<Views>().forget();
}

/// Refresh the shop's text and act on whatever was clicked.
pub fn update(world: &mut World) {
    if !world.resource::<Shop>().is_open() {
        return;
    }
    refresh_text(world);
    if let Some(root) = world.resource::<Shop>().root {
        panel::report_desktop_pointer(world, root);
    }

    let events = world.resource::<UiEvents>().0.clone();
    let (rows, play) = {
        let shop = world.resource::<Shop>();
        (shop.rows.clone(), shop.play)
    };
    for event in events {
        let UiEvent::Pressed(entity) = event else {
            continue;
        };
        if Some(entity) == play {
            play_again(world);
            return;
        }
        let Some((_, ball)) = rows.iter().find(|(button, _)| *button == entity) else {
            continue;
        };
        let ball = *ball;
        let mut meta = world.resource_mut::<Meta>();
        match meta.profile.standing(ball) {
            Standing::Equipped => {}
            Standing::Owned => {
                meta.profile.equip(ball);
                meta.dirty = true;
            }
            Standing::Affordable => {
                if meta.profile.buy(ball) {
                    meta.dirty = true;
                    log::info!("bought the {ball:?} ball");
                }
            }
            Standing::TooExpensive => {}
        }
        drop(meta);
        flush(world);
    }
}

/// Open the shop straight away, for iterating on the panel without playing a
/// whole run first.
pub fn debug_open(app: &mut draclyn::App) {
    open(&mut app.world, 0, 0, 0);
}

fn refresh_text(world: &mut World) {
    let mut writes: Vec<(Entity, String)> = Vec::new();
    {
        let meta = world.resource::<Meta>();
        let shop = world.resource::<Shop>();
        if let Some(coins) = shop.coins {
            writes.push((
                coins,
                format!(
                    "{} COINS      BEST {} ROUNDS      BEST SCORE {}",
                    meta.profile.coins, meta.profile.best_round, meta.profile.best_score
                ),
            ));
        }
        for (button, ball) in &shop.rows {
            let label = match meta.profile.standing(*ball) {
                Standing::Equipped => "EQUIPPED".to_string(),
                Standing::Owned => "EQUIP".to_string(),
                Standing::Affordable => format!("BUY {} COINS", ball.price()),
                Standing::TooExpensive => format!("{} COINS", ball.price()),
            };
            writes.push((*button, label));
        }
    }
    for (entity, content) in writes {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            if text.content != content {
                text.content = content;
            }
        }
    }
}

#[cfg(test)]
mod tests;
