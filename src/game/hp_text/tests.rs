//! The hit-point numbers' own tests: which faces wear a number, how one is
//! rolled, what the block next door does to it, and what a block wears when it
//! takes damage.

use super::*;
use crate::sim::grid::Block;
use crate::sim::Sim;
use draclyn::ecs::prelude::World;
use draclyn::{AlphaMode3D, CullMode};

/// The container rotations worth checking: the container starts turned, and a player
/// can roll it any way at all.
fn containers() -> Vec<Quat> {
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
    world.insert_resource(Views::default());
    let container = world.spawn(()).id();
    spawn(&mut world, container);
    world
}

/// An empty container, so a test that counts numbers counts its own blocks and not
/// the seed core the container opens with.
fn empty(world: &mut World) {
    world.resource_mut::<Game>().0.field.clear();
    changed(world);
}

/// Put a block in a cell, the way the field and its own sync report one: the
/// block is there, and the field's version has moved on.
fn set(world: &mut World, cell: (i32, i32, i32), hp: i32) {
    world
        .resource_mut::<Game>()
        .0
        .field
        .set(cell.0, cell.1, cell.2, Entry::Block(Block { hp }));
    changed(world);
}

/// The field has moved on, the way [`crate::game::field::sync`] reports one.
fn changed(world: &mut World) {
    let mut views = world.resource_mut::<Views>();
    views.version = views.version.wrapping_add(1);
}

/// The middle of a cell, so a block and the tests agree on where it stands.
fn middle(cell: (i32, i32, i32)) -> Vec3 {
    cell_center(cell.0, cell.1, cell.2)
}

/// Put the player's head at `at`, in the play space.
fn head_at(world: &mut World, at: Vec3) {
    world.resource_mut::<Aim>().head = at;
}

/// One number the container is wearing: the quad's four corners, the way it faces,
/// the cell of the page it reads, and where it stands.
#[derive(Clone, Debug)]
struct Worn {
    normal: Vec3,
    up: Vec3,
    uv: [[f32; 2]; 4],
    center: Vec3,
}

impl Worn {
    /// The `[min_u, min_v, max_u, max_v]` rect the quad's own UVs cover.
    fn uv_rect(&self) -> [f32; 4] {
        let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
        for uv in &self.uv {
            for axis in 0..2 {
                min[axis] = min[axis].min(uv[axis]);
                max[axis] = max[axis].max(uv[axis]);
            }
        }
        [min[0], min[1], max[0], max[1]]
    }
}

/// Every number the container is wearing, read back out of the one mesh they are
/// drawn with.
fn worn(world: &mut World) -> Vec<Worn> {
    worn_on(world, None)
}

/// The numbers worn on one block, or every number in the container.
fn worn_on(world: &mut World, cell: Option<(i32, i32, i32)>) -> Vec<Worn> {
    let entity = mesh(world).expect("the numbers have a mesh");
    let mesh = world.get::<Mesh3D>(entity).expect("a mesh").clone();
    mesh.vertices
        .chunks(4)
        .map(|quad| {
            let corners: Vec<Vec3> = quad
                .iter()
                .map(|vertex| Vec3::from(vertex.position))
                .collect();
            let center = corners.iter().copied().sum::<Vec3>() / corners.len() as f32;
            let normal = Vec3::from(quad[0].normal);
            // The quad's own up, read off its corners: the way it was rolled.
            let up = (corners[1] - corners[0]).normalize_or(Vec3::Y);
            Worn {
                normal,
                up,
                uv: quad
                    .iter()
                    .map(|vertex| vertex.uv)
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("four corners"),
                center,
            }
        })
        .filter(|number| match cell {
            Some(cell) => (number.center - middle(cell)).length() < block_size(),
            None => true,
        })
        .collect()
}

/// How far off the block's own surface a number floats.
fn lift() -> f32 {
    block_size() * 0.5 + HP_NUMBER_LIFT
}

#[test]
fn a_number_never_lies_on_its_side() {
    for container in containers() {
        let player_up = container.inverse() * Vec3::Y;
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

/// A container that is tipped over is the whole reason the numbers do not live
/// in the container's own frame: turning the container must not tip them with it.
#[test]
fn the_numbers_keep_the_players_up_however_the_container_is_turned() {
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
    empty(&mut world);
    let cell = (4, 4, 4);
    let center = middle(cell);
    let head = |at: Vec3| {
        let field = world.resource::<Game>().0.field.clone();
        reading_faces(&field, at, cell)
    };

    // A player off one corner reads the three faces on that corner.
    let at = center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 2.0;
    assert_eq!(
        head(at),
        [Some(Face::PosX), Some(Face::PosY), Some(Face::PosZ)],
        "the three faces on the player's side wear the number"
    );

    // From the opposite corner, the other three.
    let at = center - (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 2.0;
    assert_eq!(
        head(at),
        [Some(Face::NegX), Some(Face::NegY), Some(Face::NegZ)],
        "and the other corner reads the other three"
    );

    // Looking straight down an axis leaves the other two edge-on: a face seen
    // along is a line, and there is nothing to read on it.
    let at = center + Vec3::Z * 2.0;
    assert_eq!(
        head(at),
        [None, None, Some(Face::PosZ)],
        "a face the player is looking along wears no number"
    );
}

/// A block wears one number per axis, each on its own face, each reading the
/// cell of the page its own hit points are painted in — and the container's numbers
/// are one mesh, not one mesh per number.
#[test]
fn a_block_wears_a_number_on_every_axis() {
    let mut world = world();
    empty(&mut world);
    let cell = (4, 4, 4);
    let center = middle(cell);
    set(&mut world, cell, 5);
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 4.0,
    );

    update(&mut world);

    let entity = mesh(&mut world).expect("a mesh");
    let mesh = world.get::<Mesh3D>(entity).expect("a mesh");
    assert!(mesh.unlit, "a number is a readout, not a surface");
    assert_eq!(
        mesh.cull_mode,
        CullMode::Back,
        "and it is drawn on the side it is read from"
    );
    assert_eq!(
        mesh.alpha_mode,
        AlphaMode3D::Blend,
        "and blended, where it crosses the container's glass"
    );
    assert_eq!(
        mesh.samplers.base_color.max_mip_level, 0,
        "the authored number stays crisp instead of sampling a blurred mip"
    );

    let numbers = worn(&mut world);
    assert_eq!(numbers.len(), 3, "one number per axis");
    for (axis, number) in numbers.iter().enumerate() {
        let face = Face::from_axis_sign(axis, 1);
        assert!(
            (number.normal - face.normal()).length() < 1e-4,
            "the number {axis} looks out of its own face: {:?}",
            number.normal
        );
        assert!(
            (number.center - (center + face.normal() * lift())).length() < 1e-4,
            "the number sits just off the face it is worn on, not off the container: {:?}",
            number.center
        );
        let tile = world.resource::<HpText>().page.tile_uvs(5);
        let rect = number.uv_rect();
        for corner in 0..4 {
            assert!(
                (rect[corner] - tile[corner]).abs() < 1e-4,
                "the number reads the cell of its own value: {rect:?} against {tile:?}"
            );
        }
    }
}

/// Two blocks that touch leave a slot 2.8 mm wide between them, and a number is
/// drawn inside it: the block next door walls that number off, so it is not
/// drawn at all.
#[test]
fn the_block_next_door_walls_a_number_off() {
    let mut world = world();
    empty(&mut world);
    let cell = (4, 4, 4);
    let center = middle(cell);
    set(&mut world, cell, 3);
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 4.0,
    );
    update(&mut world);
    assert_eq!(worn(&mut world).len(), 3, "the block wears all three");

    // The block next door covers the +X face.
    set(&mut world, (5, 4, 4), 1);
    update(&mut world);
    let numbers = worn_on(&mut world, Some(cell));
    assert_eq!(
        numbers.len(),
        2,
        "the face the block next door covers is bare"
    );
    assert!(
        numbers
            .iter()
            .all(|number| (number.normal.x - 1.0).abs() > 1e-4),
        "and it is the x face that is missing"
    );

    // Clear the neighbour and the number comes back.
    world
        .resource_mut::<Game>()
        .0
        .field
        .set(5, 4, 4, Entry::Empty);
    changed(&mut world);
    update(&mut world);
    assert_eq!(
        worn_on(&mut world, Some(cell)).len(),
        3,
        "nothing walls the face off any more"
    );
}

#[test]
fn damage_rewrites_every_number() {
    let mut world = world();
    empty(&mut world);
    let cell = (4, 4, 4);
    let center = middle(cell);
    set(&mut world, cell, 5);
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 4.0,
    );
    update(&mut world);
    let wearing = worn(&mut world);
    let before = wearing[0].uv_rect();

    set(&mut world, cell, 2);
    update(&mut world);

    let now = worn(&mut world);
    assert_eq!(
        now.len(),
        wearing.len(),
        "a struck block wears the same faces"
    );
    for number in &now {
        assert_ne!(
            number.uv_rect(),
            before,
            "a struck block wears a smaller number"
        );
        assert_eq!(
            number.uv_rect(),
            now[0].uv_rect(),
            "every axis stays in step"
        );
    }
}

/// The faces follow the player, and the roll follows the container.
#[test]
fn the_faces_follow_the_player_and_the_roll_follows_the_container() {
    let mut world = world();
    empty(&mut world);
    let cell = (4, 4, 4);
    let center = middle(cell);
    {
        let mut pose = world.resource_mut::<CubePose>();
        pose.translation = Vec3::ZERO;
        pose.rotation = Quat::IDENTITY;
    }
    set(&mut world, cell, 3);

    // The player stands off the +X +Y +Z corner of the block.
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y + Vec3::Z).normalize() * 4.0,
    );
    update(&mut world);
    let numbers = worn(&mut world);
    assert!(
        [Face::PosX, Face::PosY, Face::PosZ]
            .iter()
            .all(|face| numbers
                .iter()
                .any(|number| (number.normal - face.normal()).length() < 1e-4)),
        "the numbers are on the faces the player is looking at: {:?}",
        numbers
            .iter()
            .map(|number| number.normal)
            .collect::<Vec<_>>()
    );

    // Walking round to the other side of the block turns the z number around.
    head_at(
        &mut world,
        center + (Vec3::X + Vec3::Y - Vec3::Z).normalize() * 4.0,
    );
    update(&mut world);
    let numbers = worn(&mut world);
    let z = numbers
        .iter()
        .find(|number| number.normal.z.abs() > 0.9)
        .expect("the z number");
    assert!(
        z.normal.z < 0.0,
        "the number follows the player round the block: {:?}",
        z.normal
    );
    assert!(
        (z.center - (center + Face::NegZ.normal() * lift())).length() < 1e-4,
        "and it is on the face now being read"
    );

    // ...and the roll answers the container: tipping it rolls the numbers back up to
    // the player, while a turn about their own up does not move them.
    let standing = worn(&mut world)
        .iter()
        .find(|number| number.normal.x.abs() > 0.9)
        .expect("the x number")
        .up;
    world.resource_mut::<CubePose>().rotation = Quat::from_rotation_y(0.7);
    update(&mut world);
    let turned = worn(&mut world)
        .iter()
        .find(|number| number.normal.x.abs() > 0.9)
        .expect("the x number")
        .up;
    assert!(
        (standing - turned).length() < 1e-3,
        "a turn about the player's own up leaves the numbers upright"
    );

    world.resource_mut::<CubePose>().rotation = Quat::from_rotation_x(0.5);
    update(&mut world);
    let tipped = worn(&mut world)
        .iter()
        .find(|number| number.normal.x.abs() > 0.9)
        .expect("the x number")
        .up;
    assert!(
        (standing - tipped).length() > 1e-2,
        "a tipped container rolls its numbers back up"
    );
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

/// Every number in the container is drawn as one mesh: two blocks wear two to six
/// numbers between them, and the container still costs one draw for the lot.
#[test]
fn the_containers_numbers_are_one_mesh() {
    let mut world = world();
    empty(&mut world);
    set(&mut world, (4, 4, 4), 5);
    set(&mut world, (4, 4, 5), 7);
    head_at(&mut world, middle((4, 4, 4)) + Vec3::new(1.0, 1.0, 1.0));
    update(&mut world);

    let worn = worn(&mut world);
    assert!(worn.len() > 3, "two blocks wear more than one number");
    let entity = mesh(&mut world).expect("a mesh");
    let entities = {
        let mut query = QueryState::<Entity, With<Numbers>>::new(&mut world);
        query.iter(&world).count()
    };
    assert_eq!(entities, 1, "and it all comes from one mesh");
    assert!(world.get::<Mesh3D>(entity).is_some());
}
