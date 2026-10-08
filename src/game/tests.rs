//! The physics world against the rules: headless integration tests.
//!
//! These are the tests that need a real solver and a real world: does a ball
//! go in through the window and bounce off the five closed faces, does a cannon
//! fit where a pebble does not, does a hit take a hit point off a block, does
//! turning the room change the shot, and does a whole run end in the time a
//! player would sit through.
//!
//! The rules' own tests live in `src/sim/tests.rs`, against a flight the test
//! performs itself. Here the game's own assembly is driven instead: the physics
//! module, the room's cage, the field's blocks and the balls, with no renderer,
//! no sound and no headset.

use draclyn::ecs::prelude::Mut;
use draclyn::ecs::schedule::IntoScheduleConfigs;
use draclyn::{App, Quat, Time, Vec3};

use crate::sim::grid::cell_center;
use crate::sim::tuning::*;
use crate::sim::{BallType, Entry, Event, Face, Sim, State};

use super::balls::Balls;
use super::components::{CubePose, Game, Views};
use super::physics::{self, RoomCage};
use super::{field, hp_text, pickup_text, rules};

/// How many frames a test will let a round run before it gives up. A round is
/// a few seconds of flight; this is minutes of it.
const PATIENCE: u32 = 20_000;

/// A whole game: the physics world, the room, the field and the rules, with
/// nothing that needs a screen.
struct Table {
    app: App,
    pose: CubePose,
    cage: RoomCage,
}

impl Table {
    fn new(seed: u64) -> Self {
        let mut app = App::new_frame_loop();
        physics::install(&mut app);
        let pose = CubePose::default();
        let sim = Sim::new(seed);
        let cage = physics::spawn_room(&mut app, sim.window);
        app.world.insert_resource(pose);
        app.world.insert_resource(Game(sim));
        app.world.insert_resource(Views::default());
        app.world.insert_resource(Balls::default());
        app.world.insert_resource(hp_text::HpText::new());
        app.world.insert_resource(pickup_text::PickupText::new());
        app.world
            .insert_resource(super::touches::Touches::default());
        app.add_fixed_update_systems(super::touches::sample.after(draclyn::PhysicsSet3D::Step));
        let mut table = Table { app, pose, cage };
        table.sync_views();
        table
    }

    fn sim(&self) -> &Sim {
        &self.app.world.resource::<Game>().0
    }

    /// The game state for writing. It is a guard rather than a reference, so a
    /// caller can reach into the world without borrowing it beyond the call.
    fn game_mut(&mut self) -> Mut<'_, Game> {
        self.app.world.resource_mut::<Game>()
    }

    /// One frame: the physics world steps, the frame's collision events are
    /// collected, and the rules read both.
    ///
    /// This is the same order `drive_world` runs in, minus the drawing.
    fn step(&mut self) {
        self.step_steps(1);
    }

    /// One frame that takes `steps` physics steps, the way a frame does when
    /// the display runs slower than the physics.
    ///
    /// Returns how many steps a live ball spent touching a block, counted per
    /// ball and per step: the number the design's rule turns into hit points,
    /// measured without going through the code that implements it.
    fn step_steps(&mut self, steps: u32) -> u32 {
        let dt = steps as f32 / 60.0;
        self.place();
        let window = self.sim().window;
        physics::set_window(&mut self.app.world, &self.cage, window);
        self.app.world.resource_mut::<Time>().delta_secs = dt;
        let mut touches = 0;
        for _ in 0..steps {
            self.app.world.run_schedule(draclyn::schedule::FixedUpdate);
            let live: Vec<u32> = self.sim().balls.iter().map(|ball| ball.id).collect();
            touches += live
                .into_iter()
                .map(|id| touched_on_step(&self.app.world, id))
                .sum::<u32>();
        }
        self.app.world.run_schedule(draclyn::schedule::Update);
        rules::advance(&mut self.app.world, dt);
        self.sync_views();
        touches
    }

    /// Rebuild whatever the field's own change calls for: the view's span of
    /// the grid, which is also what puts the blocks into the physics world.
    ///
    /// The room's own pose is written first, exactly as `drive_world` does: the
    /// scene draws the room's own space, so where the cube is held has to be
    /// known before anything new is put into it.
    fn sync_views(&mut self) {
        self.place();
        field::sync(&mut self.app.world);
    }

    /// Put the room where this table says it is: the pose the view reads, which
    /// is what the player's own things are placed from.
    fn place(&mut self) {
        *self.app.world.resource_mut::<CubePose>() = self.pose;
    }

    /// Play the round out, and report how many frames it took.
    fn play_round(&mut self) -> u32 {
        let mut frames = 0;
        while self.sim().state == State::Resolving {
            self.step();
            frames += 1;
            assert!(frames < PATIENCE, "the round never finished");
        }
        self.sync_views();
        frames
    }

    /// The muzzle a shot at `face` comes from, and the way it goes: aiming at
    /// the face's middle from outside it, in the cube's own space.
    fn aim_at(&mut self, face: Face) -> (Vec3, Vec3) {
        let muzzle = face.normal() * (CUBE_HALF + 0.4);
        (muzzle, -face.normal())
    }

    /// Fire at `face` and play the round out.
    fn fire_and_play(&mut self, face: Face) -> u32 {
        let (muzzle, dir) = self.aim_at(face);
        self.fire(muzzle, dir);
        self.play_round()
    }

    /// Aim at a point and pull the trigger.
    fn fire(&mut self, muzzle: Vec3, dir: Vec3) {
        let mut game = self.game_mut();
        game.0.track(muzzle, dir);
        assert!(game.0.fire(muzzle, dir), "the round armed");
    }

    /// Whether every ball of the round is home, and what the round did.
    fn events(&self) -> Vec<Event> {
        self.sim().events.clone()
    }
}

/// An empty table: no blocks in the way, so a shot crosses the room.
fn empty_table(seed: u64) -> Table {
    let mut table = Table::new(seed);
    {
        let mut game = table.game_mut();
        game.0.field.clear();
        game.0.field_dirty = true;
    }
    table.sync_views();
    table
}

#[test]
fn a_ball_fired_at_the_window_goes_in_and_comes_home() {
    let mut table = empty_table(4);
    table.fire_and_play(Face::NegZ);

    assert!(
        table
            .events()
            .iter()
            .any(|event| matches!(event, Event::Collected)),
        "the ball came home"
    );
    assert_eq!(
        table.sim().rounds_survived(),
        1,
        "and the round it was fired in is over"
    );
}

/// A shot at a face the round did not open is a shot at a wall: it bounces off
/// the outside and never finds its way in.
#[test]
fn a_closed_face_bounces_a_ball_off_the_outside() {
    let mut table = empty_table(4);
    let (muzzle, dir) = table.aim_at(Face::NegZ);
    table.fire(muzzle, dir);
    // The round was fired at -Z but the cube's window is somewhere else: the
    // face the ball is flying at is closed.
    table.game_mut().0.window = Face::PosZ;

    let mut entered = false;
    let mut frames = 0;
    while table.sim().state == State::Resolving {
        table.step();
        entered |= table.sim().balls.iter().any(|ball| ball.inside());
        frames += 1;
        assert!(frames < PATIENCE, "the round never finished");
    }
    assert!(!entered, "a closed face let the ball in");
}

/// The field's own edge is not a surface: a ball flies through the layer around
/// the field, and the room's own faces are what it bounces off.
#[test]
fn a_full_field_leaves_a_ball_the_room_s_outer_layer_to_fly_in() {
    let mut table = Table::new(7);
    {
        let mut game = table.game_mut();
        let sim = &mut game.0;
        sim.field.clear();
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    sim.field
                        .set(i, j, k, Entry::Block(crate::sim::Block { hp: 9 }));
                }
            }
        }
        sim.field_dirty = true;
    }
    table.sync_views();

    let (muzzle, dir) = table.aim_at(Face::NegZ);
    table.fire(muzzle, dir);

    // The ball has to fly in the room's own outer layer, where the field never
    // grows, and still find its way out: the field's boundary is not a surface.
    let mut in_the_layer = false;
    let mut frames = 0;
    while table.sim().state == State::Resolving {
        table.step();
        in_the_layer |= table
            .sim()
            .balls
            .iter()
            .any(|ball| ball.pos.abs().max_element() > CUBE_HALF - CELL);
        frames += 1;
        assert!(frames < PATIENCE, "the round never finished");
    }
    assert!(in_the_layer, "the ball never reached the room's own layer");
    assert!(
        table
            .events()
            .iter()
            .any(|event| matches!(event, Event::Collected)),
        "the shot found its way back out of a room walled in by the field"
    );
}

/// One hole in one plane. The pebble threads it; the cannon cannot.
#[test]
fn a_cannon_needs_a_wider_opening_than_a_pebble() {
    let (k, hole) = (5, (4, 4));
    let through = |ball: BallType| {
        let mut table = empty_table(2);
        {
            let mut game = table.game_mut();
            let sim = &mut game.0;
            sim.ball_type = ball;
            for j in 0..GRID_N {
                for i in 0..GRID_N {
                    if (i, j) == hole {
                        continue;
                    }
                    sim.field
                        .set(i, j, k, Entry::Block(crate::sim::Block { hp: 50 }));
                }
            }
            sim.field_dirty = true;
        }
        table.sync_views();

        let muzzle = Vec3::new(
            cell_center(hole.0, hole.1, 0).x,
            cell_center(hole.0, hole.1, 0).y,
            -CUBE_HALF - 0.4,
        );
        table.fire(muzzle, Vec3::Z);

        let mut past = false;
        let mut frames = 0;
        while table.sim().state == State::Resolving {
            table.step();
            past |= table
                .sim()
                .balls
                .iter()
                .any(|ball| cell_center(hole.0, hole.1, k).z < ball.pos.z);
            frames += 1;
            assert!(frames < PATIENCE, "the round never finished");
        }
        past
    };

    assert!(
        through(BallType::Pebble),
        "the pebble fits through one cell"
    );
    assert!(!through(BallType::Cannon), "the cannon does not");
}

/// A hit is a contact, and a contact takes one hit point off the block.
#[test]
fn a_ball_takes_hit_points_off_the_block_it_meets() {
    let mut table = empty_table(11);
    {
        let mut game = table.game_mut();
        game.0.field.clear();
        game.0
            .field
            .set(4, 4, 4, Entry::Block(crate::sim::Block { hp: 40 }));
        game.0.field_dirty = true;
    }
    table.sync_views();

    let muzzle = Vec3::new(
        cell_center(4, 4, 0).x,
        cell_center(4, 4, 0).y,
        -CUBE_HALF - 0.4,
    );
    table.fire(muzzle, Vec3::Z);
    table.play_round();

    assert!(
        table.sim().best_round_damage > 0,
        "the volley took hit points off the block it met"
    );
    let left = table
        .sim()
        .field
        .get(4, 4, 4)
        .block()
        .map(|block| block.hp)
        .unwrap_or(0);
    assert!(left < 40, "the block is worn: {left} hit points left");
}

/// Turning the room is turning the *physical world*: the shot inside it is the
/// same shot, in the same place in the cube, however the player holds it.
#[test]
fn holding_the_room_differently_does_not_change_the_shot() {
    let shot = |pose: CubePose| {
        let mut table = empty_table(19);
        {
            let mut game = table.game_mut();
            game.0
                .field
                .set(4, 4, 4, Entry::Block(crate::sim::Block { hp: 40 }));
            game.0
                .field
                .set(4, 4, 6, Entry::Block(crate::sim::Block { hp: 40 }));
            game.0.field_dirty = true;
        }
        table.pose = pose;
        table.sync_views();

        let muzzle = Vec3::new(
            cell_center(4, 4, 0).x,
            cell_center(4, 4, 0).y,
            -CUBE_HALF - 0.4,
        );
        table.fire(muzzle, Vec3::Z);
        table.play_round();

        (
            table.sim().best_round_damage,
            table.sim().last_round_secs,
            table.sim().score,
        )
    };

    let upright = shot(CubePose::default());
    let turned = shot(CubePose {
        translation: Vec3::new(-0.6, 1.9, 0.4),
        rotation: Quat::from_rotation_y(2.1) * Quat::from_rotation_x(-0.8),
        ..Default::default()
    });

    assert_eq!(
        (upright.0, upright.2),
        (turned.0, turned.2),
        "the same shot, held differently: the physics space is the cube's own"
    );
    assert!(
        (upright.1 - turned.1).abs() < 0.1,
        "and it takes the same time: {}s against {}s",
        upright.1,
        turned.1
    );
}

/// A whole run, played by a bot that aims at the material: every round has to
/// finish in a time a player would sit through, and the run has to end.
#[test]
fn every_round_of_a_bot_run_finishes_in_a_time_a_player_would_sit_through() {
    let mut table = Table::new(5);
    let report = std::env::var_os("BBVR_BOT_REPORT").is_some();
    let mut total = 0.0f32;
    let mut longest = 0.0f32;
    let mut rounds = 0;

    while table.sim().state != State::Lost {
        let face = Face::ALL[(table.sim().round as usize * 5) % Face::ALL.len()];
        let target = nearest_material(table.sim());
        let (muzzle, dir) = table.bot_shot(face, target);
        table.fire(muzzle, dir);
        table.play_round();

        total += table.sim().last_round_secs;
        longest = longest.max(table.sim().last_round_secs);
        rounds += 1;
        if report {
            println!(
                "round {:>2} on {:?}: {:.1}s, best damage {}, {} blocks left, score {}",
                table.sim().round - 1,
                table.sim().window,
                table.sim().last_round_secs,
                table.sim().best_round_damage,
                table.sim().field.count_blocks(),
                table.sim().score
            );
        }
        assert!(rounds <= GROWABLE_PLANES, "the run never ended");
    }
    if report {
        println!(
            "run over after {} rounds, {total:.1}s, score {}",
            table.sim().rounds_survived(),
            table.sim().score
        );
    }

    // The design asks for "a second to about a dozen seconds of flight". A ball
    // wedged in a pocket of the field chews its way out rather than slipping
    // out the way the old grid stepper's point-ball did; with every touch
    // counting as a hit, the measured worst case on this seed is 11.1 s. The
    // numbers are in `docs/gdd/10-tuning-values.md`.
    assert!(longest < 15.0, "a round took {longest:.1}s");
    assert!(total < 300.0, "a whole run should not take five minutes");
    assert_eq!(table.sim().state, State::Lost);
}

impl Table {
    /// The line a bot fires along at `face`: through the material nearest the
    /// middle of the cube, from an angle, so the shot crosses the field rather
    /// than bouncing straight back out.
    fn bot_shot(&self, face: Face, target: Vec3) -> (Vec3, Vec3) {
        let lateral = match face.axis() {
            0 => Vec3::Y,
            1 => Vec3::Z,
            _ => Vec3::X,
        } * (CUBE_HALF * 0.5);
        let muzzle = face.normal() * (CUBE_HALF + 0.4) + lateral;
        (muzzle, (target - muzzle).normalize())
    }
}

/// The centre of the occupied cell nearest the middle of the cube: what a
/// player trying to hit something would aim at.
fn nearest_material(sim: &Sim) -> Vec3 {
    let mut best: Option<(f32, Vec3)> = None;
    for i in 0..GRID_N {
        for j in 0..GRID_N {
            for k in 0..GRID_N {
                if sim.field.get(i, j, k).is_empty() {
                    continue;
                }
                let at = cell_center(i, j, k);
                let d = at.length_squared();
                if best.map(|(known, _)| d < known).unwrap_or(true) {
                    best = Some((d, at));
                }
            }
        }
    }
    best.map(|(_, at)| at).unwrap_or(Vec3::ZERO)
}

/// Whether this ball touched a block during the step that just ran: it is on
/// one now, or it began on one during the step and was off it again by the end.
///
/// One per block: a ball caught in a corner takes a hit point off each of the
/// blocks it is caught on, so the count is of touches, not of steps.
fn touched_on_step(world: &draclyn::ecs::prelude::World, id: u32) -> u32 {
    let Some(entity) = world.resource::<Balls>().entity(id) else {
        return 0;
    };
    let mut cells: Vec<(i32, i32, i32)> = Vec::new();
    if let Some(events) = world.get_resource::<draclyn::StepCollisionEvents3D>() {
        for (a, b) in events.started() {
            let other = if a == entity {
                b
            } else if b == entity {
                a
            } else {
                continue;
            };
            if let Some(cell) = world.get::<field::Cell>(other) {
                cells.push(cell.0);
            }
        }
    }
    if let Some(physics) = world.get_resource::<draclyn::PhysicsWorld3D>() {
        for other in physics.contacts(entity) {
            if let Some(cell) = world.get::<field::Cell>(other) {
                cells.push(cell.0);
            }
        }
    }
    cells.sort_unstable();
    cells.dedup();
    cells.len() as u32
}

/// A ball that cannot get free of a block takes a hit point off it for every
/// frame it spends in contact, not one for the whole rattle.
///
/// The engine announces a contact once, on the step it begins. A ball squeezed
/// into a face stays in that contact while the solver works it free, so with the
/// announcement alone a rattle worth a dozen steps would be worth a single hit
/// point — and the design asks for the opposite: a ball wedged in a pocket
/// touches its neighbours many times a second, and each of those touches is a
/// hit point.
#[test]
fn a_ball_wedged_in_a_block_keeps_taking_hit_points_off_it() {
    let mut table = Table::new(11);
    let at = cell_center(4, 4, 4);
    {
        let mut game = table.game_mut();
        game.0
            .field
            .set(4, 4, 4, Entry::Block(crate::sim::Block { hp: 40 }));
        game.0.field_dirty = true;
    }
    table.sync_views();
    // Fired from the middle of the block: the ball starts inside it, and the
    // solver spends several steps working it back out.
    table.fire(at, Vec3::Z);

    // Two steps a frame, as a display slower than the physics gives: the
    // rattle is the same rattle, and it must cost the same hit points as it
    // would one step a frame.
    let (mut touches, mut damage) = (0u32, 0u32);
    for _ in 0..12 {
        let before = table.sim().damage_this_round;
        let step_touches = table.step_steps(2);
        let dealt = table.sim().damage_this_round - before;
        touches += step_touches;
        damage += dealt;
        if table.sim().state != State::Resolving {
            break;
        }
    }

    assert!(
        touches >= 2,
        "the ball has to stay caught on the block for this to say anything: {touches} steps"
    );
    assert_eq!(
        damage, touches,
        "every step spent in contact takes a hit point off the block, whatever the frame rate"
    );
}
