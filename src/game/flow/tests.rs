//! The flow between one thing and the next: which phases count as a run being
//! played, what *continue* has to offer, and that nothing steps while it does
//! not.

use super::*;
use crate::game::balls::Balls;
use crate::game::components::{CubePose, Grab, RigRefs};
use crate::game::physics::RoomCage;
use crate::game::spawn::{CubeParts, FaceParts};
use crate::game::tuning::CUBE_HOME_OFFSET;
use draclyn::ecs::prelude::World;
use draclyn::{Quat, Transform, Vec3};

/// A world with the things a flow transition touches and nothing that draws.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Run::default());
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(Views::default());
    world.insert_resource(Balls::default());
    world.insert_resource(CubePose::default());
    world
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
fn starting_a_run_replaces_whatever_run_there_was() {
    let mut world = world();
    {
        let mut game = world.resource_mut::<Game>();
        game.0.score = 1234;
        game.0.round = 8;
    }

    start_run(&mut world);

    assert_eq!(get(&world), Run::Playing, "the fresh run is being played");
    assert_eq!(world.resource::<Game>().0.score, 0, "and it is a new run");
    assert_eq!(world.resource::<Game>().0.round, 1);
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

/// A world with a rig so a head can be read, and a room in the given pose. The
/// player stands off to the side and turned away from the room's own home, the
/// way they are after looking about the title screen.
fn world_with_a_room(room: CubePose) -> (World, Transform) {
    let mut world = world();
    world.insert_resource(room);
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
        cage: RoomCage { faces: [origin; 6] },
        light: origin,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    });
    (world, head)
}

/// Where a reset leaves the room for a player standing and turned as `head`: in
/// front of their own eye, out past it and below it, and turned to meet them.
fn room_in_front_of(head: Transform) -> Vec3 {
    let facing = Quat::from_rotation_y(crate::game::cube::yaw_of(head.rotation));
    head.translation + facing * CUBE_HOME_OFFSET
}

/// A run opens with the room in front of the player rather than wherever the
/// last run left it: the player has been reading the menu and looking about,
/// and the room has held its place in the world while they did.
#[test]
fn starting_a_run_puts_the_room_back_in_front_of_the_player() {
    let room = CubePose {
        translation: Vec3::new(0.9, 0.7, 0.4),
        rotation: Quat::from_rotation_y(2.0),
        ..Default::default()
    };
    let (mut world, head) = world_with_a_room(room);

    start_run(&mut world);

    let pose = *world.resource::<CubePose>();
    let in_front = room_in_front_of(head);
    assert!(
        (pose.translation - in_front).length() < 1e-4,
        "the room is in front of the player at {:?} against {in_front:?}",
        pose.translation
    );
    assert_eq!(
        pose.rotation,
        Quat::from_rotation_y(crate::game::cube::yaw_of(head.rotation))
            * CubePose::default().rotation,
        "turned to meet the player, level with the ground"
    );
}

/// A recentre leaves a room a hand is holding alone, but a run being started
/// sets it down: the run opens with the room in front of the player rather than
/// in their grip.
#[test]
fn starting_a_run_takes_the_room_out_of_a_hand() {
    let room = CubePose {
        translation: Vec3::new(0.2, 1.1, -0.5),
        grab: Some(Grab {
            hand: draclyn::XrHand::Right,
            offset_translation: Vec3::ZERO,
            offset_rotation: Quat::IDENTITY,
        }),
        ..Default::default()
    };
    let (mut world, head) = world_with_a_room(room);

    start_run(&mut world);

    let pose = *world.resource::<CubePose>();
    assert!(pose.grab.is_none(), "the run opens with the room set down");
    assert!(
        (pose.translation - room_in_front_of(head)).length() < 1e-4,
        "and in front of the player"
    );
}
