//! The hit-point numbers' own tests: where a number sits and how it rolls,
//! which faces are drawn, and what a block wears when it takes damage.

use super::*;
use crate::game::components::Game;
use crate::sim::Sim;
use draclyn::ecs::prelude::World;
use draclyn::{page_key, Color, SpriteTexture};

/// The room rotations worth checking: the room starts turned, and a player
/// can roll it any way at all.
fn rooms() -> Vec<Quat> {
    let mut out = vec![Quat::IDENTITY];
    for yaw in [0.35, 1.2, -2.0] {
        for roll in [0.0, 0.6, -1.4] {
            for pitch in [0.0, 0.9] {
                out.push(
                    Quat::from_rotation_y(yaw)
                        * Quat::from_rotation_x(pitch)
                        * Quat::from_rotation_z(roll),
                );
            }
        }
    }
    out
}

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(HpText::new());
    world.insert_resource(CubePose::default());
    world.insert_resource(Aim::default());
    world.insert_resource(Game(Sim::new(1)));
    world
}

fn tile_of(world: &World, entity: Entity) -> (u64, (u32, u32, u32, u32)) {
    let texture = world
        .get::<Mesh3D>(entity)
        .expect("a number is a mesh")
        .texture
        .clone()
        .expect("a number wears the page");
    match texture {
        SpriteTexture::Runtime(tile) => {
            (page_key(&SpriteTexture::Runtime(tile.clone())), tile.rect)
        }
        SpriteTexture::Embedded(_) => panic!("a number comes from the page"),
    }
}

/// A block at `center` in the room's own space, wearing `hp`.
fn block(world: &mut World, center: Vec3, hp: i32) -> Entity {
    let block = world
        .spawn((
            Mesh3D::cube(block_size(), Color::rgb(0.98, 0.30, 0.24)),
            Transform {
                translation: center,
                ..Default::default()
            },
        ))
        .id();
    dress(world, block, center, hp);
    block
}

#[test]
fn a_number_never_lies_on_its_side() {
    for room in rooms() {
        for face in Face::ALL {
            let normal = face.normal();
            let full = room * face_rotation(room, normal);
            let out = full * Vec3::Z;
            let expected = room * normal;
            assert!(
                (out - expected).length() < 1e-4,
                "the number does not look out of {face:?}: {out:?} against {expected:?}"
            );
            let up = full * Vec3::Y;
            assert!(
                up.dot(expected).abs() < 1e-4,
                "the number's up is not in its own face: {up:?}"
            );
            let flat = expected.dot(Vec3::Y).abs();
            if flat < 0.99 {
                let wanted = (Vec3::Y - expected * expected.dot(Vec3::Y)).normalize();
                assert!(
                    (up - wanted).length() < 1e-4,
                    "the number is not as upright as its face allows: {up:?} against {wanted:?}"
                );
            }
        }
    }
}

/// A room that is tipped over is the whole reason the numbers do not live
/// in the room's own frame: turning the room must not tip them with it.
#[test]
fn the_numbers_keep_the_players_up_however_the_room_is_turned() {
    let yawed = Quat::from_rotation_y(0.9);
    for face in [Face::PosX, Face::NegX, Face::PosZ, Face::NegZ] {
        let full = yawed * face_rotation(yawed, face.normal());
        let up = full * Vec3::Y;
        assert!(
            (up - Vec3::Y).length() < 1e-4,
            "a room turned about the player's own up keeps the number's up: {up:?}"
        );
    }

    let tipped = Quat::from_rotation_z(1.0) * Quat::from_rotation_y(0.35);
    let up = tipped * face_rotation(tipped, Vec3::Z) * Vec3::Y;
    assert!(
        up.y > 0.0 && (up.length() - 1.0).abs() < 1e-4,
        "a number on a tipped room is still read upwards: {up:?}"
    );
    assert_ne!(
        face_rotation(tipped, Vec3::Z),
        face_rotation(yawed, Vec3::Z),
        "and the roll answered the room's own tip"
    );
}

#[test]
fn only_the_faces_a_player_can_look_at_are_drawn() {
    let center = Vec3::new(0.0, 1.0, 0.0);
    let head = center + Vec3::Z * 2.0;
    assert!(faces_the_player(head, center, Vec3::Z));
    assert!(!faces_the_player(head, center, Vec3::NEG_Z));
    assert!(!faces_the_player(head, center, Vec3::Y));
    assert!(faces_the_player(
        center - Vec3::Y * 2.0,
        center,
        Vec3::NEG_Y
    ));
}

#[test]
fn a_block_wears_one_number_on_every_face() {
    let mut world = world();
    // Somewhere off the room's middle, so a number placed from the room's
    // own origin instead of from the block's would show up here.
    let center = Vec3::new(-0.105, 0.035, -0.245);
    let block = block(&mut world, center, 5);
    let faces = world
        .get::<HpFaces>(block)
        .cloned()
        .expect("a block wears its numbers");
    assert_eq!(faces.faces.len(), Face::ALL.len());
    assert_eq!(faces.center, center, "a block remembers where it stands");

    let wanted = tile_of(&world, faces.faces[0].entity);
    let offset = block_size() * 0.5 + HP_NUMBER_LIFT;
    for (slot, face) in faces.faces.iter().enumerate() {
        assert_eq!(face.normal, Face::ALL[slot].normal());
        assert_eq!(
            world.get::<ChildOf>(face.entity).map(|child| child.0),
            Some(block),
            "a number is worn by its own block"
        );
        let transform = *world.get::<Transform>(face.entity).expect("placed");
        assert_eq!(
            transform.translation,
            face.normal * offset,
            "the number sits just off the face it belongs to, not off the room"
        );
        assert_eq!(
            tile_of(&world, face.entity),
            wanted,
            "every face of one block wears the same number"
        );
    }
}

#[test]
fn damage_rewrites_every_number_on_the_block() {
    let mut world = world();
    let block = block(&mut world, Vec3::ZERO, 5);
    let faces = world.get::<HpFaces>(block).cloned().expect("dressed");
    let worn = tile_of(&world, faces.faces[0].entity);

    renumber(&mut world, block, 2);

    let now = tile_of(&world, faces.faces[0].entity);
    assert_ne!(now, worn, "a struck block wears a smaller number");
    for face in &faces.faces {
        assert_eq!(
            tile_of(&world, face.entity),
            now,
            "all six faces stay in step"
        );
    }
}

#[test]
fn turning_the_room_turns_the_numbers_and_the_hidden_faces_are_left_out() {
    let mut world = world();
    world.resource_mut::<CubePose>().rotation = Quat::IDENTITY;
    let block = block(&mut world, Vec3::ZERO, 3);
    let faces = world.get::<HpFaces>(block).cloned().expect("dressed");

    // The player stands past +Z of the room, so only the +Z number is in
    // sight: the rest are behind their own block.
    {
        let center = world.resource::<CubePose>().to_world(Vec3::ZERO);
        let mut aim = world.resource_mut::<Aim>();
        aim.head = center + Vec3::Z * 4.0;
    }
    update(&mut world);
    for (slot, face) in faces.faces.iter().enumerate() {
        let drawn = !matches!(
            world.get::<Visibility>(face.entity),
            Some(Visibility::Hidden)
        );
        assert_eq!(
            drawn,
            Face::ALL[slot] == Face::PosZ,
            "{:?} is drawn from +Z: {drawn}",
            Face::ALL[slot]
        );
    }

    // Turning the room rolls the numbers: the +Z face's own number turns
    // with the room until it is upright again.
    let before = world
        .get::<Transform>(faces.faces[0].entity)
        .expect("placed")
        .rotation;
    world.resource_mut::<CubePose>().rotation = Quat::from_rotation_y(0.7);
    update(&mut world);
    let after = world
        .get::<Transform>(faces.faces[0].entity)
        .expect("placed")
        .rotation;
    assert_ne!(before, after, "a turned room rolls its numbers back up");
}

#[test]
fn a_number_is_drawn_at_the_size_the_view_asks_for() {
    let world = world();
    let size = number_size(&world);
    assert!((size.y - HP_NUMBER_HEIGHT).abs() < 1e-6);
    assert!(
        size.x > size.y,
        "a number is wider than it is tall: {size:?}"
    );
    assert!(
        size.x < block_size(),
        "a number has to fit on the face it is worn on: {size:?}"
    );
}
