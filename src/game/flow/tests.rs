//! The flow between one thing and the next: which phases count as a run being
//! played, what *continue* has to offer, and that nothing steps while it does
//! not.

use super::*;
use crate::game::balls::Balls;
use crate::game::components::{CubePose, Grab, RigRefs};
use crate::game::meta::Meta;
use crate::game::physics::ContainerCage;
use crate::game::spawn::{CubeParts, FaceParts};
use crate::game::tuning::CUBE_HOME_OFFSET;
use crate::sim::{BallType, RunSave};
use draclyn::ecs::prelude::World;
use draclyn::{Light3D, Quat, RenderEnvironment, Transform, Vec3};

/// A world with the things a flow transition touches and nothing that draws.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Run::default());
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(Views::default());
    world.insert_resource(Balls::default());
    world.insert_resource(CubePose::default());
    world.insert_resource(Meta::default());
    world
}

/// A run saved a few rounds in: the run a session that ended mid-run left
/// behind, and the one *continue* has to rebuild.
fn saved_run(round: u32, score: u64, magazine: u32) -> RunSave {
    let mut sim = Sim::new(3);
    sim.round = round;
    sim.score = score;
    sim.magazine = magazine;
    sim.save()
}

#[test]
fn the_title_screen_is_not_playing_and_has_nothing_to_continue() {
    let world = world();

    assert_eq!(get(&world), Run::Title, "the app opens on the title");
    assert!(!playing(&world), "no run is being played yet");
    assert!(!live(&world), "and there is nothing to continue");
}

#[test]
fn a_pause_is_a_live_run_that_is_not_being_played() {
    let mut world = world();

    set(&mut world, Run::Playing);
    assert!(playing(&world) && live(&world));

    set(&mut world, Run::Paused);
    assert!(!playing(&world), "the run waits under the pause");
    assert!(live(&world), "but there is still something to continue");

    set(&mut world, Run::Over);
    assert!(
        !playing(&world) && !live(&world),
        "a finished run is neither"
    );
}

#[test]
fn leaving_the_game_waits_for_the_interface_seam_to_reset_the_container() {
    let container = CubePose {
        translation: Vec3::new(0.9, 0.7, 0.4),
        rotation: Quat::from_rotation_y(2.0),
        ..Default::default()
    };
    let (mut world, head) = world_with_a_container(container);

    set(&mut world, Run::Playing);
    let playing = *world.resource::<CubePose>();
    assert_eq!(playing.translation, container.translation);
    assert_eq!(playing.rotation, container.rotation);

    set(&mut world, Run::Paused);
    assert_eq!(
        world.resource::<CubePose>().rotation,
        container.rotation,
        "the pause keeps the container the run was using"
    );

    begin_return_to_title(&mut world);
    assert_eq!(get(&world), Run::ReturningToTitle);
    assert_eq!(
        world.resource::<CubePose>().rotation,
        container.rotation,
        "the old gameplay pose survives the pause menu's fade"
    );

    finish_handover(&mut world);
    assert_eq!(get(&world), Run::Title);
    let reset = *world.resource::<CubePose>();
    assert!(
        (reset.translation - container_in_front_of(head)).length() < 1e-4,
        "leaving the run puts the container back in front of the player"
    );
    assert_eq!(
        reset.rotation,
        Quat::from_rotation_y(crate::game::cube::yaw_of(head.rotation))
            * CubePose::default().rotation,
        "the menu does not inherit the game container's rotation"
    );
}

#[test]
fn returning_to_the_title_restores_the_key_light_frame_and_state() {
    let container = CubePose {
        translation: Vec3::new(0.2, 1.1, -0.5),
        rotation: Quat::from_rotation_y(1.4) * Quat::from_rotation_x(-0.3),
        ..Default::default()
    };
    let (mut world, _head) = world_with_a_container(container);
    let origin = world.resource::<RigRefs>().origin;
    let light = world
        .spawn((
            Transform::default(),
            Light3D {
                energy: crate::game::tuning::LOSS_LIGHT_ENERGY,
                color: crate::game::tuning::LOSS_LIGHT_COLOR,
                ..Default::default()
            },
        ))
        .id();
    world.resource_mut::<RigRefs>().light = light;
    world.insert_resource(RenderEnvironment {
        rotation: Quat::from_rotation_y(2.0),
        ..Default::default()
    });

    set(&mut world, Run::Playing);
    set(&mut world, Run::Failing);
    set(&mut world, Run::Over);
    begin_return_to_title(&mut world);
    finish_handover(&mut world);

    assert_eq!(get(&world), Run::Title);
    let key = world.get::<Light3D>(light).expect("the key light");
    assert_eq!(key.energy, crate::game::tuning::KEY_LIGHT_ENERGY);
    assert_eq!(key.color, crate::game::tuning::KEY_LIGHT_COLOR);

    let rig = *world.get::<Transform>(origin).expect("the play-space rig");
    let lamp = *world
        .get::<Transform>(light)
        .expect("the key light transform");
    let light_frame = rig.rotation * lamp.rotation;
    let authored = CubePose::default().rotation.inverse();
    assert!(
        light_frame.dot(authored).abs() > 1.0 - 1e-5,
        "the light's relative frame did not return to its opening pose: \
         {light_frame:?} against {authored:?}"
    );
    let environment = world.resource::<RenderEnvironment>();
    assert!(
        environment.rotation.dot(authored).abs() > 1.0 - 1e-5,
        "the environment frame did not return to its opening pose: {:?}",
        environment.rotation
    );
}

#[test]
fn the_failed_board_keeps_its_pose_until_the_summary_handover() {
    let container = CubePose {
        translation: Vec3::new(0.2, 1.1, -0.5),
        rotation: Quat::from_rotation_y(1.4),
        ..Default::default()
    };
    let (mut world, _head) = world_with_a_container(container);

    set(&mut world, Run::Playing);
    set(&mut world, Run::Failing);
    begin_summary(&mut world);

    assert_eq!(get(&world), Run::AwaitingSummary);
    let waiting = *world.resource::<CubePose>();
    assert_eq!(
        (waiting.translation, waiting.rotation),
        (container.translation, container.rotation),
        "the container is reset only after the failed board has faded"
    );
}

#[test]
fn starting_a_run_replaces_whatever_run_there_was() {
    let mut world = world();
    {
        let mut game = world.resource_mut::<Game>();
        game.0.score = 1234;
        game.0.round = 8;
    }

    start_run(&mut world);

    assert_eq!(
        get(&world),
        Run::Briefing,
        "the fresh arcade run waits for its objective"
    );
    assert_eq!(world.resource::<Game>().0.score, 0, "and it is a new run");
    assert_eq!(world.resource::<Game>().0.round, 1);
}

#[test]
fn a_new_run_uses_the_gallery_ball_and_enabled_devices() {
    let mut world = world();
    {
        let mut meta = world.resource_mut::<Meta>();
        meta.profile.arcade_finishes = 2;
        meta.profile.arcade_summary_seen = true;
        meta.profile.selected_ball = BallType::Drift;
        meta.profile.laser_enabled = false;
        meta.profile.scrambler_enabled = true;
    }

    start_run(&mut world);

    let sim = &world.resource::<Game>().0;
    assert_eq!(sim.ball_type, BallType::Drift);
    assert!(!sim.devices.laser);
    assert!(sim.devices.scrambler);
}

#[test]
fn begin_plays_the_run_already_set_up() {
    let mut world = world();
    world.resource_mut::<Game>().0.score = 42;

    begin(&mut world);

    assert_eq!(get(&world), Run::Playing);
    assert_eq!(
        world.resource::<Game>().0.score,
        42,
        "the run it was handed is the run it plays"
    );
}

/// A run is written down the moment it starts, so *continue* always has the
/// run that is really in progress to offer — one not a round old yet included.
#[test]
fn starting_a_run_writes_the_run_down() {
    let mut world = world();

    start_run(&mut world);

    let saved = world
        .resource::<Meta>()
        .run(GameMode::Arcade)
        .cloned()
        .expect("the fresh run is saved");
    assert_eq!(
        saved,
        world.resource::<Game>().0.save(),
        "the save on record is the run on the table"
    );
    assert_eq!(saved.round, 1, "and it is the round the run opens on");
}

/// *Continue* with a run in memory resumes that run rather than the save: a
/// pause can land mid-volley, and the run the player paused is the one they
/// expect to get back, whatever the disk has.
#[test]
fn continue_resumes_the_run_in_memory_rather_than_the_save() {
    let mut world = world();
    world.resource_mut::<Meta>().runs[GameMode::Arcade.index()] = Some(saved_run(6, 1500, 4));
    set(&mut world, Run::Paused);
    world.resource_mut::<Game>().0.score = 41;

    assert!(resume(&mut world), "there was a run to continue");

    assert_eq!(get(&world), Run::Playing, "the run is being played");
    assert_eq!(
        world.resource::<Game>().0.score,
        41,
        "and it is the run that was paused, not the one on the disk"
    );
}

/// With no run in memory, *continue* rebuilds the run saved at the end of its
/// last round: its numbers, its container and the round it stopped at — and a run
/// opens with the container in front of the player, so that is where the saved one
/// opens too.
#[test]
fn continue_rebuilds_the_saved_run_when_there_is_no_run_in_memory() {
    let saved = saved_run(6, 1500, 4);
    let container = CubePose {
        translation: Vec3::new(0.9, 0.7, 0.4),
        rotation: Quat::from_rotation_y(2.0),
        ..Default::default()
    };
    let (mut world, head) = world_with_a_container(container);
    world.resource_mut::<Meta>().runs[GameMode::Arcade.index()] = Some(saved.clone());

    assert!(resume(&mut world), "there was a run to continue");

    assert_eq!(get(&world), Run::Playing, "the saved run is being played");
    let game = world.resource::<Game>();
    assert_eq!(game.0.round, 6);
    assert_eq!(game.0.score, 1500);
    assert_eq!(game.0.magazine, 4);
    assert_eq!(
        game.0.field.entries(),
        Sim::restore(&saved, BallType::Standard).field.entries(),
        "the container the save left standing"
    );
    let pose = *world.resource::<CubePose>();
    assert!(
        (pose.translation - container_in_front_of(head)).length() < 1e-4,
        "and the container is in front of the player, not where the last run left it"
    );
}

/// Nothing to continue — no run under a pause, nothing on the disk — leaves the
/// game exactly where it was.
#[test]
fn continue_with_nothing_to_continue_leaves_the_game_where_it_is() {
    let mut world = world();
    let before = world.resource::<Game>().0.save();

    assert!(!resume(&mut world), "there was nothing to continue");

    assert_eq!(get(&world), Run::Title, "still at the title screen");
    assert_eq!(world.resource::<Game>().0.save(), before);
}

/// A save can name a run that was already over — a file a hand has edited, or
/// one from some other build — and a full container has no move left in it. Such a
/// save is let go of rather than opened on a run that can never be fired.
#[test]
fn continue_lets_go_of_a_save_whose_container_is_already_full() {
    use crate::sim::tuning::{INNER_MAX, INNER_MIN};
    use crate::sim::{Block, Entry};

    let mut world = world();
    {
        let mut game = world.resource_mut::<Game>();
        game.0.field.clear();
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    game.0.field.set(i, j, k, Entry::Block(Block { hp: 1 }));
                }
            }
        }
    }
    let full_container = world.resource::<Game>().0.save();
    world.resource_mut::<Meta>().runs[GameMode::Arcade.index()] = Some(full_container);

    assert!(!resume(&mut world), "there was no run to play");

    assert_eq!(get(&world), Run::Title, "the game stays at the title");
    assert!(
        world.resource::<Meta>().run(GameMode::Arcade).is_none(),
        "and the save goes with the run that was over"
    );
}

/// The physical world is held whenever a run is not being played, so a pause
/// with a volley in the air resumes with the volley exactly where it was.
#[test]
fn the_physics_world_steps_only_while_a_run_is_being_played() {
    let mut world = world();
    world.insert_resource(PhysicsWorld3D::default());

    // The title screen: nothing to step.
    enforce(&mut world);
    assert!(!world.resource::<PhysicsWorld3D>().is_active());

    // Playing: the world steps.
    set(&mut world, Run::Playing);
    enforce(&mut world);
    assert!(world.resource::<PhysicsWorld3D>().is_active());

    // Paused and over: the world holds still again.
    set(&mut world, Run::Paused);
    enforce(&mut world);
    assert!(!world.resource::<PhysicsWorld3D>().is_active());

    set(&mut world, Run::Over);
    enforce(&mut world);
    assert!(!world.resource::<PhysicsWorld3D>().is_active());
}

/// A world with a rig so a head can be read, and a container in the given pose. The
/// player stands off to the side and turned away from the container's own home, the
/// way they are after looking about the title screen.
fn world_with_a_container(container: CubePose) -> (World, Transform) {
    let mut world = world();
    world.insert_resource(container);
    let origin = world.spawn(Transform::default()).id();
    let head = Transform {
        translation: Vec3::new(-0.9, 1.5, 0.7),
        rotation: Quat::from_rotation_y(1.1),
        ..Default::default()
    };
    let camera = world.spawn(head).id();
    let face = || FaceParts {
        glass: origin,
        frame: Vec::new(),
        ribs: Vec::new(),
    };
    world.insert_resource(RigRefs {
        origin,
        camera,
        gun: origin,
        aim_line: Vec::new(),
        barrel: origin,
        cube: CubeParts {
            root: origin,
            faces: [face(), face(), face(), face(), face(), face()],
        },
        cage: ContainerCage { faces: [origin; 6] },
        light: origin,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    });
    (world, head)
}

/// Where a reset leaves the container for a player standing and turned as `head`: in
/// front of their own eye, out past it and below it, and turned to meet them.
fn container_in_front_of(head: Transform) -> Vec3 {
    let facing = Quat::from_rotation_y(crate::game::cube::yaw_of(head.rotation));
    head.translation + facing * CUBE_HOME_OFFSET
}

/// A run opens with the container in front of the player rather than wherever the
/// last run left it: the player has been reading the menu and looking about,
/// and the container has held its place in the world while they did.
#[test]
fn starting_a_run_puts_the_container_back_in_front_of_the_player() {
    let container = CubePose {
        translation: Vec3::new(0.9, 0.7, 0.4),
        rotation: Quat::from_rotation_y(2.0),
        ..Default::default()
    };
    let (mut world, head) = world_with_a_container(container);

    start_run(&mut world);

    let pose = *world.resource::<CubePose>();
    let in_front = container_in_front_of(head);
    assert!(
        (pose.translation - in_front).length() < 1e-4,
        "the container is in front of the player at {:?} against {in_front:?}",
        pose.translation
    );
    assert_eq!(
        pose.rotation,
        Quat::from_rotation_y(crate::game::cube::yaw_of(head.rotation))
            * CubePose::default().rotation,
        "turned to meet the player, level with the ground"
    );
}

/// A recentre leaves a container a hand is holding alone, but a run being started
/// sets it down: the run opens with the container in front of the player rather than
/// in their grip.
#[test]
fn starting_a_run_takes_the_container_out_of_a_hand() {
    let container = CubePose {
        translation: Vec3::new(0.2, 1.1, -0.5),
        grab: Some(Grab {
            hand: draclyn::XrHand::Right,
            offset_translation: Vec3::ZERO,
        }),
        ..Default::default()
    };
    let (mut world, head) = world_with_a_container(container);

    start_run(&mut world);

    let pose = *world.resource::<CubePose>();
    assert!(
        pose.grab.is_none(),
        "the run opens with the container set down"
    );
    assert!(
        (pose.translation - container_in_front_of(head)).length() < 1e-4,
        "and in front of the player"
    );
}
