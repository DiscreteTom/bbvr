use super::*;
use crate::game::tuning::{ROOM_SCORE_METERS, ROOM_SCORE_RADIUS};
use crate::sim::tuning::CUBE_HALF;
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
    update(&mut world, 0.0);

    let score = *world.resource::<RoomScore>();
    assert_eq!(
        world.get::<UiText>(score.text).expect("score text").content,
        "0 +123"
    );
}

#[test]
fn the_scoreboard_stays_world_up_above_the_room_as_it_rotates() {
    let mut world = world_with_score();
    let score = *world.resource::<RoomScore>();
    assert!(
        (ROOM_SCORE_RADIUS - CUBE_HALF * 3.0_f32.sqrt()).abs() < 1e-5,
        "the panel sits on the cube's circumscribed sphere"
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
        update(&mut world, 0.0);

        let panel = *world.get::<Transform>(score.root).expect("score panel");
        let panel_at = pose.to_world(panel.translation);
        let wanted = pose.translation + Vec3::Y * ROOM_SCORE_RADIUS;
        let played_rotation = pose.rotation * panel.rotation;
        let panel_bottom = panel_at - played_rotation * Vec3::Y * (ROOM_SCORE_METERS.y * 0.5);
        assert!(
            (panel_bottom - wanted).length() < 1e-4,
            "the panel's bottom-centre stays on the world-space vertical above the \
             room centre: {panel_bottom:?} vs {wanted:?}"
        );

        let to_eye = (eye - panel_at).normalize();
        assert!(
            (played_rotation * Vec3::Z).dot(to_eye) > 0.999,
            "the panel faces the camera"
        );
        let upright = (Vec3::Y - to_eye * Vec3::Y.dot(to_eye)).normalize();
        assert!(
            (played_rotation * Vec3::Y).dot(upright) > 0.999,
            "the room's turn does not roll the scoreboard"
        );
    }
}
