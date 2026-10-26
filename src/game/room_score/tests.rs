use super::*;
use crate::sim::Sim;
use draclyn::{Quat, UiText};

fn world_with_score() -> World {
    let mut world = World::new();
    let room = world.spawn(Transform::default()).id();
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(Aim::default());
    world.insert_resource(CubePose::default());
    let score = spawn(&mut world, room);
    world.insert_resource(score);
    world
}

#[test]
fn the_scoreboard_shows_the_standing_score_and_the_current_round_gain() {
    let mut world = world_with_score();
    world.resource_mut::<Game>().0.score = 123;
    update(&mut world);

    let score = *world.resource::<RoomScore>();
    assert_eq!(
        world.get::<UiText>(score.text).expect("score text").content,
        "0 +123"
    );
}

#[test]
fn the_scoreboard_stays_above_the_room_and_turns_toward_the_camera() {
    let mut world = world_with_score();
    let score = *world.resource::<RoomScore>();
    assert!(
        world
            .get::<Transform>(score.root)
            .is_some_and(|at| at.translation.y > CUBE_HALF),
        "the panel starts above the room's top face"
    );
    assert!(
        world.get::<ChildOf>(score.root).is_some(),
        "the room carries the panel when it moves"
    );

    for pose in [
        CubePose::default(),
        CubePose {
            translation: Vec3::new(0.7, 1.2, -1.1),
            rotation: Quat::from_rotation_y(0.8) * Quat::from_rotation_x(-0.35),
            ..Default::default()
        },
    ] {
        world.insert_resource(pose);
        let eye = pose.to_world(Vec3::new(0.0, 1.5, 0.9));
        world.resource_mut::<Aim>().head = eye;
        update(&mut world);

        let panel = *world.get::<Transform>(score.root).expect("score panel");
        let to_eye = (pose.to_local(eye) - panel.translation).normalize();
        assert!(
            (panel.rotation * Vec3::Z).dot(to_eye) > 0.999,
            "the panel faces the camera from the room's frame"
        );
        assert!(
            (panel.rotation * Vec3::X).dot(Vec3::X) > 0.999,
            "the room's turn does not roll the scoreboard"
        );
    }
}
