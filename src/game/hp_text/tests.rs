//! The hit-point numbers' own tests: which faces wear a number, how one is
//! rolled, what the block next door does to it, and what a block wears when it
//! takes damage.

use super::*;
use crate::sim::grid::Block;
use crate::sim::Sim;
use draclyn::ecs::prelude::World;
use draclyn::{page_key, Color, CullMode, SpriteTexture};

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

/// The middle of a cell, so a block and the tests agree on where it stands.
fn middle(cell: (i32, i32, i32)) -> Vec3 {
    cell_center(cell.0, cell.1, cell.2)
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

/// Put the player's head at `at`, in the play space.
fn head_at(world: &mut World, at: Vec3) {
    world.resource_mut::<Aim>().head = at;
}

/// The numbers a block wears.
fn number_of(world: &World, block: Entity) -> HpNumber {
    world
        .get::<HpNumber>(block)
        .cloned()
        .expect("a block wears numbers")
}

/// The faces a block is wearing a number on, checked against the quads
/// themselves: what the block records and what is drawn are the same thing.
fn worn_faces(world: &World, block: Entity) -> [Option<Face>; 3] {
    let number = number_of(world, block);
    for (axis, quad) in number.quads.iter().enumerate() {
        let hidden = matches!(world.get::<Visibility>(*quad), Some(Visibility::Hidden));
        assert_eq!(
            number.faces[axis].is_some(),
            !hidden,
            "the face the block records and the quad's own visibility disagree",
        );
    }
    number.faces
}

/// How far off the block's own surface a number floats.
fn lift() -> f32 {
    block_size() * 0.5 + HP_NUMBER_LIFT
}

#[test]
fn a_number_never_lies_on_its_side() {
    for room in rooms() {
        let player_up = room.inverse() * Vec3::Y;
        for face in Face::ALL {
            let normal = face.normal();
            let rotation = face_rotation(player_up, normal);
            let out = rotation * Vec3::Z;
            assert!(
                (out - normal).length() < 1e-4,
                "the number does not look out of {face:?}: {out:?} against {normal:?}"
            );
            let up = rotation * Vec3::Y;
            assert!(
                up.dot(normal).abs() < 1e-4,
                "the number's up is not in its own face: {up:?}"
            );
            if player_up.dot(normal).abs() < 0.99 {
                let wanted = (player_up - normal * player_up.dot(normal)).normalize();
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
    // A player standing upright: a number on any side face is read upwards.
    for face in [Face::PosX, Face::NegX, Face::PosZ, Face::NegZ] {
        let up = face_rotation(Vec3::Y, face.normal()) * Vec3::Y;
        assert!(
            (up - Vec3::Y).length() < 1e-4,
            "an upright player keeps the number's up: {up:?}"
        );
    }

    // A player leaning over: the number leans with them, still in its face.
    let leaning = (Vec3::Y + Vec3::X * 0.5).normalize();
    let up = face_rotation(leaning, Vec3::Z) * Vec3::Y;
    assert!(up.dot(leaning) > 0.0, "the number leans with the player");
    assert_ne!(
        face_rotation(leaning, Vec3::Z),
        face_rotation(Vec3::Y, Vec3::Z),
        "and the roll answered the player's own tip"
    );
}

/// A solid cube shows exactly three of its faces at once: one per axis, the one
/// on the player's side.
#[test]
fn the_three_faces_facing_the_player_wear_the_number() {
    let mut world = world();
    let center = middle((4, 4, 4));
    let block = block(&mut world, center, 3);
    let number = number_of(&world, block);

    // A player off one corner reads the three faces on that corner.
    let head = center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 2.0;
    assert_eq!(
        reading_faces(None, head, &number),
        [Some(Face::PosX), Some(Face::PosY), Some(Face::PosZ)],
        "the three faces on the player's side wear the number"
    );

    // From the opposite corner, the other three.
    let head = center - (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 2.0;
    assert_eq!(
        reading_faces(None, head, &number),
        [Some(Face::NegX), Some(Face::NegY), Some(Face::NegZ)],
        "and the other corner reads the other three"
    );

    // Looking straight down an axis leaves the other two edge-on: a face seen
    // along is a line, and there is nothing to read on it.
    let head = center + Vec3::Z * 2.0;
    assert_eq!(
        reading_faces(None, head, &number),
        [None, None, Some(Face::PosZ)],
        "a face the player is looking along wears no number"
    );
}

#[test]
fn a_block_wears_a_number_on_every_axis() {
    let mut world = world();
    let cell = (4, 4, 4);
    let center = middle(cell);
    let block = block(&mut world, center, 5);
    let number = number_of(&world, block);
    assert_eq!(number.cell, cell, "a block remembers where it stands");

    for (axis, quad) in number.quads.iter().enumerate() {
        assert_eq!(
            world.get::<ChildOf>(*quad).map(|child| child.0),
            Some(block),
            "a number is worn by its own block"
        );
        let mesh = world.get::<Mesh3D>(*quad).expect("a number is a mesh");
        assert!(mesh.unlit, "a number is a readout, not a surface");
        assert_eq!(
            mesh.cull_mode,
            CullMode::Back,
            "and it is drawn on the side it is read from"
        );
        tile_of(&world, *quad);

        // It starts on the positive face of its own axis, so a block is never
        // dressed without a number to draw.
        let face = number.faces[axis].expect("dressed");
        assert_eq!(face.axis(), axis, "one number per axis");
        assert_eq!(face.sign(), 1, "starting on the positive face");
        assert_eq!(
            world.get::<Transform>(*quad).expect("placed").translation,
            face.normal() * lift(),
            "the number sits just off the face it is worn on, not off the room"
        );
    }
}

/// Two blocks that touch leave a slot 2.8 mm wide between them, and a number is
/// drawn inside it: the block next door walls that number off, so it is not
/// drawn at all.
#[test]
fn the_block_next_door_walls_a_number_off() {
    let mut world = world();
    let cell = (4, 4, 4);
    let center = middle(cell);
    let block = block(&mut world, center, 3);
    world
        .resource_mut::<Game>()
        .0
        .field
        .set(5, 4, 4, Entry::Block(Block { hp: 1 }));

    // The player is off the +X +Y +Z corner, so all three faces face them.
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 4.0,
    );
    update(&mut world);

    assert_eq!(
        worn_faces(&world, block),
        [None, Some(Face::PosY), Some(Face::PosZ)],
        "the face the block next door covers wears no number"
    );

    // Clear the neighbour and the number comes back.
    world
        .resource_mut::<Game>()
        .0
        .field
        .set(5, 4, 4, Entry::Empty);
    update(&mut world);
    assert_eq!(
        worn_faces(&world, block),
        [Some(Face::PosX), Some(Face::PosY), Some(Face::PosZ)],
        "nothing walls the face off any more"
    );
}

#[test]
fn damage_rewrites_every_number() {
    let mut world = world();
    let block = block(&mut world, middle((4, 4, 4)), 5);
    let number = number_of(&world, block);
    let worn = tile_of(&world, number.quads[0]);

    renumber(&mut world, block, 2);

    let now = tile_of(&world, number.quads[0]);
    assert_ne!(now, worn, "a struck block wears a smaller number");
    for quad in number.quads {
        assert_eq!(tile_of(&world, quad), now, "every axis stays in step");
    }
}

/// The faces follow the player, and the roll follows the room.
#[test]
fn the_faces_follow_the_player_and_the_roll_follows_the_room() {
    let mut world = world();
    let center = middle((4, 4, 4));
    {
        let mut pose = world.resource_mut::<CubePose>();
        pose.translation = Vec3::ZERO;
        pose.rotation = Quat::IDENTITY;
    }
    let block = block(&mut world, center, 3);
    let number = number_of(&world, block);

    // The player stands off the +X +Y +Z corner of the block.
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 4.0,
    );
    update(&mut world);
    assert_eq!(
        worn_faces(&world, block),
        [Some(Face::PosX), Some(Face::PosY), Some(Face::PosZ)]
    );

    // Walking round to the other side of the block turns the z number around.
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y - Vec3::Z).normalize() * 4.0,
    );
    update(&mut world);
    assert_eq!(
        worn_faces(&world, block),
        [Some(Face::PosX), Some(Face::PosY), Some(Face::NegZ)],
        "the number follows the player round the block"
    );
    let placed = world.get::<Transform>(number.quads[2]).expect("placed");
    assert_eq!(
        placed.translation,
        Face::NegZ.normal() * lift(),
        "and it is on the face now being read"
    );

    // From off the +X +Z corner, the x number is the one to watch: its roll
    // answers the player's own tip, and a turn about their up does not move it.
    head_at(&mut world, center + (Vec3::X + Vec3::Z).normalize() * 4.0);
    update(&mut world);
    let before = world
        .get::<Transform>(number.quads[0])
        .expect("placed")
        .rotation;
    world.resource_mut::<CubePose>().rotation = Quat::from_rotation_y(0.7);
    update(&mut world);
    let after = world
        .get::<Transform>(number.quads[0])
        .expect("placed")
        .rotation;
    assert_eq!(
        before, after,
        "a turn about the player's own up leaves the numbers upright"
    );

    // ...but tipping the room over rolls them back up to the player.
    world.resource_mut::<CubePose>().rotation = Quat::from_rotation_x(0.5);
    update(&mut world);
    let tipped = world
        .get::<Transform>(number.quads[0])
        .expect("placed")
        .rotation;
    assert_ne!(before, tipped, "a tipped room rolls its numbers back up");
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
