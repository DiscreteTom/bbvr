//! The flow between one thing and the next: which phases count as a run being
//! played, what *continue* has to offer, and that nothing steps while it does
//! not.

use super::*;
use crate::game::balls::Balls;
use draclyn::ecs::prelude::World;

/// A world with the things a flow transition touches and nothing that draws.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Run::default());
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(Views::default());
    world.insert_resource(Balls::default());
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
