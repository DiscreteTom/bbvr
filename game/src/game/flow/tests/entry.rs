//! Entering a run keeps the coordinate frame already established by the title.

use super::*;
use crate::game::components::Grab;

/// Entering either scored mode keeps the title's play-space frame instead of
/// recentring the room and rig around the player.
#[test]
fn starting_a_run_keeps_the_current_play_space_frame() {
    for mode in [GameMode::Arcade, GameMode::Endless] {
        let container = CubePose {
            translation: Vec3::new(0.9, 0.7, 0.4),
            rotation: Quat::from_rotation_y(2.0) * Quat::from_rotation_x(-0.3),
            ..Default::default()
        };
        let (mut world, _head) = world_with_a_container(container);
        let origin = world.resource::<RigRefs>().origin;
        let rig_before = *world.get::<Transform>(origin).expect("the rig");

        start_run_in(&mut world, mode);

        let pose = *world.resource::<CubePose>();
        assert_eq!(
            (pose.translation, pose.rotation),
            (container.translation, container.rotation),
            "{mode:?}: entering the mode keeps the container's position and rotation"
        );
        let rig_after = *world.get::<Transform>(origin).expect("the rig");
        assert_eq!(
            (rig_after.translation, rig_after.rotation),
            (rig_before.translation, rig_before.rotation),
            "{mode:?}: the play-space rig does not jump on entry"
        );
    }
}

/// Starting a run clears stale grab state without moving the held container, so
/// letting go cannot reset the player's frame either.
#[test]
fn starting_a_run_releases_a_held_container_without_moving_it() {
    let container = CubePose {
        translation: Vec3::new(0.2, 1.1, -0.5),
        rotation: Quat::from_rotation_y(1.4),
        grab: Some(Grab {
            hand: draclyn::XrHand::Right,
            offset_translation: Vec3::ZERO,
        }),
        ..Default::default()
    };
    let (mut world, _head) = world_with_a_container(container);
    let origin = world.resource::<RigRefs>().origin;
    let rig_before = *world.get::<Transform>(origin).expect("the rig");

    start_run(&mut world);

    let pose = *world.resource::<CubePose>();
    assert!(pose.grab.is_none(), "the stale grab is cleared");
    assert_eq!(
        (pose.translation, pose.rotation),
        (container.translation, container.rotation),
        "releasing the container does not move its position or coordinate frame"
    );
    let rig_after = *world.get::<Transform>(origin).expect("the rig");
    assert_eq!(
        (rig_after.translation, rig_after.rotation),
        (rig_before.translation, rig_before.rotation),
        "and the rig stays where it was"
    );
}

/// The tutorial is entered from the same title and follows the same rule.
#[test]
fn starting_the_tutorial_keeps_the_current_play_space_frame() {
    let container = CubePose {
        translation: Vec3::new(-0.4, 0.8, 0.6),
        rotation: Quat::from_rotation_y(-1.2),
        ..Default::default()
    };
    let (mut world, _head) = world_with_a_container(container);
    let origin = world.resource::<RigRefs>().origin;
    let rig_before = *world.get::<Transform>(origin).expect("the rig");

    start_tutorial(&mut world);

    let pose = *world.resource::<CubePose>();
    assert_eq!(
        (pose.translation, pose.rotation),
        (container.translation, container.rotation),
        "the tutorial keeps the container's position and coordinate frame"
    );
    let rig_after = *world.get::<Transform>(origin).expect("the rig");
    assert_eq!(
        (rig_after.translation, rig_after.rotation),
        (rig_before.translation, rig_before.rotation),
        "the play-space rig does not jump when the tutorial starts"
    );
}
