//! The physics world against the rules: headless integration tests.
//!
//! These are the tests that need a real solver and a real world: does a ball
//! go in through the window and bounce off the five closed faces, does a cannon
//! fit where a pebble does not, does a hit take a hit point off a block, does
//! turning the container change the shot, and does a whole run end in the time a
//! player would sit through.
//!
//! The rules' own tests live in `src/sim/tests.rs`, against a flight the test
//! performs itself. Here the game's own assembly is driven instead: the physics
//! module, the container's cage, the field's blocks and the balls, with no renderer,
//! no sound and no headset.

use draclyn::ecs::prelude::Mut;
use draclyn::ecs::schedule::IntoScheduleConfigs;
use draclyn::{App, Collider3D, Fs, LayerSet, PhysicsWorld3D, Quat, Time, Vec3};

use crate::sim::grid::{cell_center, idx};
use crate::sim::tuning::*;
use crate::sim::{BallType, Block, Device, Entry, Event, Face, Phase, Sim, State};

use super::balls::Balls;
use super::components::{ContainerMotion, CubePose, Game, Views};
use super::physics::{self, ContainerCage};
use super::{field, flow, hp_text, magazine, pickup_text, rules};

mod tutorial;

/// The whole game, built the way the shipped app builds it.
///
/// Every other test here assembles its own world, so this is the one that would
/// catch a system reading something `build_game` has not put in the world yet:
/// the order those resources and meshes are created in is part of the game.
///
/// It stops at the build. A *frame* is the whole engine — the UI, the text, the
/// renderer — which a test has no window or GPU to run; what this covers is the
/// game's own assembly, which is where the order matters.
#[test]
fn the_whole_game_builds() {
    let mut app = App::new_frame_loop();
    app.add_module(draclyn::UiModule);
    super::build_game(&mut app);

    let theme = app.world.resource::<draclyn::UiTheme>();
    assert_eq!(theme.font_outline_size, super::tuning::TEXT_OUTLINE);
    assert_eq!(theme.font_outline_color, super::tuning::TEXT_OUTLINE_COLOR);

    {
        let mut meshes = draclyn::ecs::prelude::QueryState::<
            draclyn::ecs::prelude::Entity,
            draclyn::ecs::prelude::With<super::blocks::Blocks>,
        >::new(&mut app.world);
        assert_eq!(
            meshes.iter(&app.world).count(),
            1,
            "the field is drawn as one mesh"
        );
    }
    {
        let mut meshes = draclyn::ecs::prelude::QueryState::<
            draclyn::ecs::prelude::Entity,
            draclyn::ecs::prelude::With<hp_text::Numbers>,
        >::new(&mut app.world);
        assert_eq!(
            meshes.iter(&app.world).count(),
            1,
            "and the container's numbers as one more"
        );
    }
    {
        // Face buttons do not have a second path into menus: the trigger is the
        // only button that clicks engine panels.
        let click = app.world.get_resource::<draclyn::XrUiClick>();
        assert!(
            click.is_none_or(|click| click.0.is_empty()),
            "no face button is registered as a UI click: {:?}",
            click.map(|click| &click.0)
        );
    }
}

/// The profile is read before the opening run is built, so the title and the
/// first shot use the ball the player equipped in their last session.
#[test]
fn the_opening_state_uses_the_saved_ball() {
    let base = std::env::temp_dir().join("bbvr-opening-ball");
    std::fs::remove_dir_all(&base).ok();
    let user = base.join("user");
    std::fs::create_dir_all(&user).unwrap();
    std::fs::write(
        user.join(crate::sim::profile::PROFILE_KEY),
        "arcade_summary_seen=1\nselected_ball=DRIFT\n",
    )
    .unwrap();

    let mut app = App::new_frame_loop();
    app.add_module(draclyn::UiModule);
    app.world.insert_resource(Fs {
        public: base.join("public"),
        user: user.clone(),
        web_public_url: None,
    });
    super::build_game(&mut app);

    assert_eq!(
        app.world.resource::<Game>().0.ball_type,
        BallType::Drift,
        "the opening run is built with the saved ball"
    );
    let (ball, shown) = super::balls::spawn_interface_ball(&mut app.world, Vec3::ZERO);
    assert_eq!(shown, BallType::Drift, "and so is the title's ball");
    assert_eq!(
        app.world
            .get::<draclyn::Mesh3D>(ball)
            .expect("the title ball mesh")
            .color,
        super::tuning::ball_color(BallType::Drift)
    );

    std::fs::remove_dir_all(base).ok();
}

/// How many frames a test will let a round run before it gives up. A round is
/// a few seconds of flight; this is minutes of it.
const PATIENCE: u32 = 20_000;

/// Two sessions of the game, one save between them: a run is played, saved and
/// picked back up, and what the second session draws is what the run was.
#[test]
fn a_run_picked_back_up_is_drawn_as_the_run_it_was_saved_as() {
    // A user data directory of the test's own, so the run is saved and read
    // back through the real files rather than through the resource alone.
    let base = std::env::temp_dir().join("bbvr-resume-view");
    std::fs::remove_dir_all(&base).ok();
    let fs = Fs {
        public: base.join("public"),
        user: base.join("user"),
        web_public_url: None,
    };
    let pickup_at = (5, 4, 4);
    let block_at = (4, 4, 4);

    // The session that leaves the run behind: a container with a pickup standing in
    // it, and a magazine that a pickup has already paid into.
    let mut app = App::new_frame_loop();
    app.world.insert_resource(fs.clone());
    super::build_game(&mut app);
    let mut sim = Sim::new(7);
    sim.round = 3;
    sim.score = 224;
    sim.magazine = 2;
    sim.field.clear();
    sim.field.set(
        block_at.0,
        block_at.1,
        block_at.2,
        Entry::Block(Block { hp: 3 }),
    );
    sim.field.set(
        pickup_at.0,
        pickup_at.1,
        pickup_at.2,
        Entry::Device(Device::BallPickup),
    );
    app.world.insert_resource(Game(sim));
    flow::save_the_run(&mut app.world);

    // The session that picks it back up: the app opened again, the player is at
    // the title, and the counter is wearing the fresh run's one ball.
    let mut app = App::new_frame_loop();
    app.world.insert_resource(fs);
    super::build_game(&mut app);
    magazine::update(&mut app.world, 0.0);
    assert_eq!(
        app.world.resource::<magazine::Magazine>().shown(),
        Some((1, 1)),
        "a session that has just opened has the fresh run's ball on the counter"
    );

    assert!(
        flow::resume(&mut app.world),
        "the save is there to continue"
    );

    // The frame that follows draws it.
    field::sync(&mut app.world);
    pickup_text::update(&mut app.world);
    magazine::update(&mut app.world, 0.0);

    let game = app.world.resource::<Game>();
    assert_eq!(
        game.0.magazine, 2,
        "the run has the balls it was saved with"
    );
    assert!(
        game.0
            .field
            .get(pickup_at.0, pickup_at.1, pickup_at.2)
            .device()
            .is_some(),
        "and the pickup it left standing in the container"
    );
    let drawn = app.world.resource::<Views>().cells[idx(pickup_at.0, pickup_at.1, pickup_at.2)]
        .expect("the pickup is drawn");
    assert!(
        app.world.get::<pickup_text::PlusOne>(drawn).is_some(),
        "and it is a `+1`: the marker is dressed on the ball the container drew"
    );
    assert_eq!(
        app.world.resource::<magazine::Magazine>().shown(),
        Some((2, 2)),
        "and the counter wears the ball the run was saved with"
    );
}

/// What the engine's two readings of the frame's steps say about one ball: the
/// contacts it began (the transitions, which the design turns into hit points),
/// and the steps it spent in contact (the state, which lingers after a bounce).
#[derive(Clone, Copy, Debug, Default)]
struct Tracked {
    enters: u32,
    contacts: u32,
}

/// A whole game: the physics world, the container, the field and the rules, with
/// nothing that needs a screen.
struct Table {
    app: App,
    pose: CubePose,
    cage: ContainerCage,
}

impl Table {
    fn new(seed: u64) -> Self {
        let mut app = App::new_frame_loop();
        physics::install(&mut app);
        let pose = CubePose::default();
        let sim = Sim::new(seed);
        let cage = physics::spawn_container(&mut app, sim.window);
        app.world.insert_resource(pose);
        app.world.insert_resource(ContainerMotion::default());
        app.world.insert_resource(Game(sim));
        app.world.insert_resource(Views::default());
        app.world.insert_resource(Balls::default());
        app.world.insert_resource(hp_text::HpText::new());
        app.world.insert_resource(pickup_text::PickupText::new());
        app.world
            .insert_resource(super::scrambler_text::ScramblerIcon::new());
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
    /// Returns what the engine's own two readings say over those steps, counted
    /// per ball and without going through the code that implements the rule:
    /// the contacts a ball began (the design's hit points), and the steps it
    /// spent in contact (the state that lingers after a bounce).
    fn step_steps(&mut self, steps: u32) -> Tracked {
        let dt = steps as f32 / 60.0;
        let window = self.sim().window;
        physics::set_window(&mut self.app.world, &self.cage, window);
        self.app.world.resource_mut::<Time>().delta_secs = dt;
        let mut tracked = Tracked::default();
        for _ in 0..steps {
            self.app.world.run_schedule(draclyn::schedule::FixedUpdate);
            let live: Vec<u32> = self.sim().balls.iter().map(|ball| ball.id).collect();
            for id in live {
                let (enters, contacts) = step_readings(&self.app.world, id);
                tracked.enters += enters;
                tracked.contacts += contacts;
            }
        }
        self.app.world.run_schedule(draclyn::schedule::Update);
        // Place the container *after* the step, as `drive_world` does: the step
        // flies the balls in the pose the frame before left, and the systems
        // that follow read where the container is now — including how it moved, which
        // is what a ball on its way home is flown against.
        self.place();
        let pose = self.pose;
        self.app
            .world
            .resource_mut::<ContainerMotion>()
            .record(pose, dt);
        rules::advance(&mut self.app.world, dt);
        self.sync_views();
        tracked
    }

    /// Rebuild whatever the field's own change calls for: the view's span of
    /// the grid, which is also what puts the blocks into the physics world.
    ///
    /// The container's own pose is written first, exactly as `drive_world` does: the
    /// scene draws the container's own space, so where the cube is held has to be
    /// known before anything new is put into it.
    fn sync_views(&mut self) {
        self.place();
        field::sync(&mut self.app.world);
    }

    /// Put the container where this table says it is: the pose the view reads, which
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

    /// The way a ball is flying, in the play space: what the player sees it
    /// doing, rather than what the container's own axes say.
    fn ball_way(&self, id: u32) -> Option<Vec3> {
        let entity = self.app.world.resource::<Balls>().entity(id)?;
        let physics = self.app.world.get_resource::<PhysicsWorld3D>()?;
        let (linear, _) = physics.velocity(entity)?;
        Some((self.pose.rotation * linear).normalize_or_zero())
    }
}

/// An empty table: no blocks in the way, so a shot crosses the container.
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
            .any(|event| matches!(event, Event::Collected { .. })),
        "the ball came home"
    );
    assert_eq!(
        table.sim().rounds_survived(),
        0,
        "a ball that only crossed an empty container leaves the round open"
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

/// A ball bouncing off the container's own walls is collected for the ears: a wall
/// takes no damage, so the rules never see the contact, but its sound is the
/// view's to play.
#[test]
fn a_bounce_off_the_container_s_own_wall_is_heard_where_it_struck() {
    let mut table = empty_table(4);
    // A shot at the window crosses the container and meets the far, closed face.
    table.fire_and_play(Face::NegZ);

    let walls = table
        .app
        .world
        .resource_mut::<super::touches::Touches>()
        .take_walls();

    assert!(
        !walls.is_empty(),
        "the shot bounced off the container's own wall"
    );
    for wall in walls {
        assert!(
            wall.at.abs().max_element() <= CUBE_HALF + 0.1,
            "a wall bounce is heard inside the container: {:?}",
            wall.at
        );
    }
}

/// The field's own edge is not a surface: a ball flies through the layer around
/// the field, and the container's own faces are what it bounces off.
#[test]
fn a_full_field_leaves_a_ball_the_container_s_outer_layer_to_fly_in() {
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

    // The ball has to fly in the container's own outer layer, where the field never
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
    assert!(
        in_the_layer,
        "the ball never reached the container's own layer"
    );
    assert!(
        table
            .events()
            .iter()
            .any(|event| matches!(event, Event::Collected { .. })),
        "the shot found its way back out of a container walled in by the field"
    );
}

/// A volley the player calls home comes out of the container to the gun, whatever
/// the field has done to it: a ball the field has closed in on has no way out
/// of its own, and the button is the answer to that.
///
/// This is the one flight the rules do not fly: a ball on its last leg is done
/// with the cube, so the game hands its body a velocity and takes away its
/// collision, and it flies through whatever stands between it and the hand.
#[test]
fn a_volley_called_home_comes_out_of_a_full_field_to_the_gun() {
    let mut table = Table::new(6);
    {
        let mut game = table.game_mut();
        game.0.field.clear();
        game.0.magazine = 3;
        game.0.field_dirty = true;
    }
    table.sync_views();

    // Fired across the window rather than straight into it, so the volley is
    // working the container instead of bouncing straight back out of the window it
    // came in by.
    let (muzzle, dir) = table.aim_at(Face::NegZ);
    table.fire(muzzle, (dir + Vec3::X * 0.6).normalize());

    // The whole magazine out of the muzzle, and every ball of it in the container.
    let mut frames = 0;
    loop {
        table.step();
        frames += 1;
        assert!(frames < 600, "the volley never got into the container");
        let sim = table.sim();
        if sim.pending == 0
            && sim.balls.len() == 3
            && sim.balls.iter().all(|ball| ball.phase == Phase::Inside)
        {
            break;
        }
    }

    // And the container closes around it: every cell of the inner container fills, so the
    // volley that is in there has nothing to find its way out by.
    {
        let mut game = table.game_mut();
        let sim = &mut game.0;
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    sim.field
                        .set(i, j, k, Entry::Block(crate::sim::Block { hp: 99 }));
                }
            }
        }
        sim.field_dirty = true;
    }
    table.sync_views();

    let ids: Vec<u32> = table.sim().balls.iter().map(|ball| ball.id).collect();

    assert!(table.game_mut().0.recall(), "the volley is called home");
    // The frame that follows is the one that lets the container go: a ball on its way
    // home is done with the cube, so nothing standing in it can turn the ball
    // around.
    table.step();
    for id in &ids {
        let entity = table
            .app
            .world
            .resource::<Balls>()
            .entity(*id)
            .expect("a ball in the world");
        let collider = table
            .app
            .world
            .get::<Collider3D>(entity)
            .expect("a collider");
        assert_eq!(
            collider.mask,
            LayerSet::NONE,
            "ball {id} is done with the container"
        );
    }

    let (home_frames, collected) = {
        let mut frames = 0;
        while table.sim().state == State::Resolving {
            table.step();
            frames += 1;
            assert!(frames < PATIENCE, "the round never finished");
        }
        let collected = table
            .events()
            .iter()
            .filter(|event| matches!(event, Event::Collected { .. }))
            .count();
        (frames, collected)
    };

    assert_eq!(collected, 3, "every ball came home to the gun");
    assert!(
        table.sim().balls.is_empty(),
        "and the container is left with nothing of the volley in it"
    );
    assert!(
        home_frames < 300,
        "a called ball is caught in seconds, not ground out of the field: {home_frames} frames"
    );
}

/// One hole in one plane. The pebble threads it; the BB ball cannot.
#[test]
fn the_bb_ball_needs_a_wider_opening_than_a_pebble() {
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
    assert!(!through(BallType::Bb), "the BB ball does not");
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

/// Turning the container is turning the *physical world*: the shot inside it is the
/// same shot, in the same place in the cube, however the player holds it.
#[test]
fn holding_the_container_differently_does_not_change_the_shot() {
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

/// A ball on its way home is flown in the play space, absolute of the container: the
/// player can keep working the container while it is out, and it still comes back.
///
/// A flight measured in the container's own space would chase the gun around the
/// container instead. The gun sits about a metre from the container's middle, so a stick
/// turned all the way carries it through the container's own space faster than a
/// ball flies — the ball could never catch up, it would never be collected, and
/// the round would never end.
#[test]
fn a_container_worked_under_a_ball_on_its_way_home_does_not_keep_it_from_coming_back() {
    let mut table = empty_table(4);
    let (muzzle, dir) = table.aim_at(Face::NegZ);
    // The gun, in the play space: it stays where the player holds it while the
    // container is worked under the ball.
    let gun = table.pose.to_world(muzzle);
    let gun_dir = table.pose.rotation * dir;
    table.fire(muzzle, dir);

    let mut caught_home = false;
    let mut frames = 0;
    while table.sim().state == State::Resolving {
        if table
            .sim()
            .balls
            .iter()
            .any(|ball| ball.phase == Phase::Home)
        {
            caught_home = true;
            // Work the container as hard as the left stick and the right one can,
            // while the ball is out: a full-rate turn, and a full-rate slide.
            table.pose.rotation = Quat::from_rotation_y(0.05) * table.pose.rotation;
            table.pose.translation += Vec3::new(0.02, 0.0, 0.0);
            // Track the gun into the container's own space, exactly as the aiming
            // system does every frame.
            let aim = (
                table.pose.to_local(gun),
                table.pose.rotation.inverse() * gun_dir,
            );
            table.game_mut().0.track(aim.0, aim.1);
        }
        table.step();
        frames += 1;
        assert!(frames < PATIENCE, "the round never finished");
    }

    assert!(
        caught_home,
        "the test never caught the ball on its way home"
    );
    assert!(
        table
            .events()
            .iter()
            .any(|event| matches!(event, Event::Collected { .. })),
        "the ball came home with the container still being worked"
    );
}

/// A ball that has left the container comes round onto the run at the gun rather
/// than turning on the spot.
///
/// Where the gun is when a ball comes out of the window is the player's own
/// business — it is in their hand — so a ball can leave the container going one way
/// with most of a metre of play space to cover sideways. The turn it makes is a
/// bend, spread over the frames of the flight: a flight that changed direction
/// in one frame is a corner in the ball's path, and that is what the player
/// sees.
#[test]
fn a_ball_out_of_the_container_bends_round_onto_the_gun() {
    let mut table = empty_table(11);
    let (muzzle, dir) = table.aim_at(Face::NegZ);
    // The player carries the gun a long way to the side while the ball is in
    // the container, so the ball comes out with a corner's worth of a turn to make.
    let carried = table.pose.to_world(muzzle) + table.pose.rotation * Vec3::new(0.9, 0.3, 0.0);
    table.fire(muzzle, dir);

    // Where the ball is drawn, and the way it is flying there, on every frame of
    // its way home.
    let mut flight: Vec<(Vec3, Vec3)> = Vec::new();
    let mut frames = 0;
    while table.sim().state == State::Resolving {
        // Track the gun into the container's own space every frame, exactly as the
        // aiming system does.
        let carried_in_container = table.pose.to_local(carried);
        table.game_mut().0.track(carried_in_container, dir);
        table.step();
        frames += 1;
        assert!(frames < PATIENCE, "the round never finished");
        for ball in table.sim().balls.clone() {
            if ball.phase != Phase::Home {
                continue;
            }
            if let Some(way) = table.ball_way(ball.id) {
                flight.push((way, table.pose.to_world(ball.pos)));
            }
        }
    }

    let (leaving, _) = *flight.first().expect("the ball left the container");
    let (arriving, at) = *flight.last().expect("the ball came home");
    let corner = leaving.angle_between(arriving);
    assert!(
        corner > 0.25,
        "the ball had a real corner to make: {corner} rad"
    );
    for pair in flight.windows(2) {
        let turned = pair[0].0.angle_between(pair[1].0);
        assert!(
            turned < 0.3,
            "and it is bent round a frame at a time rather than turned on the \
             spot: {turned} rad in one frame"
        );
    }
    let to_gun = (carried - at).normalize_or_zero();
    assert!(
        arriving.angle_between(to_gun) < 0.2,
        "and it has come round onto the run at the gun: {arriving:?} against \
         {to_gun:?}"
    );
}

/// The bend is read in the play space rather than in the container's own axes: a
/// ball comes out of the window flying the way it arrived, however hard the
/// container is being worked under it.
///
/// This is the rule the straight leg home has always had, and the handoff is
/// the frame that shows it: up to that frame the ball is the container's, and from
/// it the ball is the player's. Read off the container's own axes, a container being
/// turned under the ball would step it sideways in the player's view the moment
/// it left the window, by as much as the container is carrying it.
#[test]
fn the_flight_out_of_the_container_is_not_bent_by_the_container_being_worked() {
    let mut table = empty_table(4);
    let (muzzle, dir) = table.aim_at(Face::NegZ);
    // The gun, in the play space: it stays where the player holds it while the
    // container is worked under the ball.
    let gun = table.pose.to_world(muzzle);
    let gun_dir = table.pose.rotation * dir;
    table.fire(muzzle, dir);

    // Which leg of its journey the ball was on, and where it was drawn, frame by
    // frame.
    let mut flown: Vec<(Phase, Vec3)> = Vec::new();
    let mut frames = 0;
    while table.sim().state == State::Resolving {
        // The player works the container as hard as the sticks can, all the way
        // through: the container is being turned when the ball leaves it.
        table.pose.rotation = Quat::from_rotation_y(0.05) * table.pose.rotation;
        table.pose.translation += Vec3::new(0.02, 0.0, 0.0);
        let aim = (
            table.pose.to_local(gun),
            table.pose.rotation.inverse() * gun_dir,
        );
        table.game_mut().0.track(aim.0, aim.1);
        table.step();
        frames += 1;
        assert!(frames < PATIENCE, "the round never finished");
        for ball in table.sim().balls.clone() {
            flown.push((ball.phase, table.pose.to_world(ball.pos)));
        }
    }

    // The way the ball is going, in the play space: what the player sees it do.
    let ways: Vec<Vec3> = flown
        .windows(2)
        .map(|pair| (pair[1].1 - pair[0].1).normalize_or_zero())
        .collect();
    let handoff = flown
        .windows(2)
        .position(|pair| pair[0].0 != Phase::Home && pair[1].0 == Phase::Home)
        .expect("the ball left the container");

    // From the last frame the ball was the container's, over the handoff and through
    // every frame it is the player's.
    for i in handoff.saturating_sub(1)..ways.len().saturating_sub(1) {
        let turned = ways[i].angle_between(ways[i + 1]);
        assert!(
            turned < 0.4,
            "the container being worked steps the ball's flight at frame {i}: \
             {turned} rad in one frame"
        );
    }
    assert!(
        table
            .events()
            .iter()
            .any(|event| matches!(event, Event::Collected { .. })),
        "and the ball still came home"
    );
}

/// A slice of a run, played by a bot that aims at the material: every round has
/// to finish in a time a player would sit through.
///
/// The container holds 1000 cells and a run is tens of rounds long, so playing one
/// out through the physics world is far too heavy for a test. The bot plays a
/// bounded slice here — the opening rounds at the small scatter and the rounds
/// where it has doubled — and asserts every one of them finishes in a time a
/// player would sit through. The rule that a run ends only when the container is
/// full is proven against the rules directly, in `crate::sim::tests`.
#[test]
fn every_round_of_a_bot_run_finishes_in_a_time_a_player_would_sit_through() {
    const ROUNDS: usize = 24;
    let mut table = Table::new(5);
    let report = std::env::var_os("BBVR_BOT_REPORT").is_some();
    let mut total = 0.0f32;
    let mut longest = 0.0f32;

    for round in 0..ROUNDS {
        let face = Face::ALL[(table.sim().round as usize * 5) % Face::ALL.len()];
        let target = nearest_material(table.sim());
        let (muzzle, dir) = table.bot_shot(face, target);
        table.fire(muzzle, dir);
        table.play_round();

        total += table.sim().last_round_secs;
        longest = longest.max(table.sim().last_round_secs);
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
        assert_eq!(
            table.sim().state,
            State::Ready,
            "round {} did not finish",
            round + 1
        );
    }
    if report {
        println!("{ROUNDS} rounds, {total:.1}s, score {}", table.sim().score);
    }

    // The design asks for "a second to about a dozen seconds of flight". A ball
    // wedged in a pocket of the field chews its way out rather than slipping
    // out. The numbers are in `docs/gdd/10-tuning-values.md`.
    assert!(longest < 15.0, "a round took {longest:.1}s");
    assert!(
        !table.sim().field.is_full(),
        "the container is nowhere near full after {ROUNDS} rounds"
    );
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

/// What the engine says about this ball during the step that just ran: the
/// blocks it *began* touching (the enter transitions), and the blocks it is
/// *still* touching (the active-contact state).
///
/// One per block on each side: a ball caught in a corner begins touching and
/// stays touching each of the blocks it is caught on, so each count is of
/// blocks, not of contact points.
fn step_readings(world: &draclyn::ecs::prelude::World, id: u32) -> (u32, u32) {
    let Some(entity) = world.resource::<Balls>().entity(id) else {
        return (0, 0);
    };
    let mut entered: Vec<(i32, i32, i32)> = Vec::new();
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
                entered.push(cell.0);
            }
        }
    }
    let mut still: Vec<(i32, i32, i32)> = Vec::new();
    if let Some(physics) = world.get_resource::<draclyn::PhysicsWorld3D>() {
        for other in physics.contacts(entity) {
            if let Some(cell) = world.get::<field::Cell>(other) {
                still.push(cell.0);
            }
        }
    }
    entered.sort_unstable();
    entered.dedup();
    still.sort_unstable();
    still.dedup();
    (entered.len() as u32, still.len() as u32)
}

/// A ball that meets a block takes one hit point off it for the whole contact,
/// however many steps the engine spends holding the pair together.
///
/// The engine announces a contact once, on the step it begins, and then keeps
/// the pair "in contact" for a couple of steps after the ball has already
/// bounced away. Reading that state instead of the announcement would take
/// three hit points off a block for one bounce the player saw happen once.
#[test]
fn a_ball_takes_one_hit_point_for_the_whole_contact() {
    let mut table = empty_table(11);
    {
        let mut game = table.game_mut();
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

    // One step a frame, so each reading is the engine's own and not a frame's.
    let (mut enters, mut contact_steps) = (0u32, 0u32);
    for _ in 0..PATIENCE {
        let tracked = table.step_steps(1);
        enters += tracked.enters;
        contact_steps += tracked.contacts;
        if table.sim().state != State::Resolving {
            break;
        }
    }

    assert!(
        contact_steps > 1,
        "the contact has to outlast a step for this to say anything: {contact_steps} steps"
    );
    assert_eq!(enters, 1, "the whole contact is one enter: {enters}");
    assert_eq!(
        table.sim().best_round_damage,
        1,
        "one contact is one hit point, not one per step spent in contact"
    );
}

/// Two balls fired straight at one block take two hit points off it: one
/// contact each, however many steps the engine keeps each contact warm for.
#[test]
fn two_balls_take_two_hit_points_off_the_block_they_meet() {
    let mut table = empty_table(11);
    {
        let mut game = table.game_mut();
        game.0.magazine = 2;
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

    assert_eq!(
        table.sim().best_round_damage,
        2,
        "two balls, two contacts, two hit points"
    );
    let left = table
        .sim()
        .field
        .get(4, 4, 4)
        .block()
        .map(|block| block.hp)
        .unwrap_or(0);
    assert_eq!(
        left, 38,
        "a six-hit-point block cannot be broken by two balls"
    );
}
