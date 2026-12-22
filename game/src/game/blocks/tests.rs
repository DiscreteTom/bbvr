//! The field's own tests: what one mesh holds, which blocks are left out of it,
//! and what a block's hit points do to the colour it is drawn in.

use super::*;
use crate::game::components::Views;
use crate::sim::grid::Block;
use crate::sim::Sim;

const FACE_VERTICES: usize = 12;
const FACE_INDICES: usize = 30;

/// A world with the field's own mesh in it, and nothing else.
fn world() -> World {
    let mut world = World::new();
    world.insert_resource(Views::default());
    world.insert_resource(Game(Sim::new(1)));
    let container = world.spawn(()).id();
    spawn(&mut world, container);
    world
}

/// Put `hp` hit points in a cell, and put a block there.
fn set(world: &mut World, cell: (i32, i32, i32), hp: i32) {
    world
        .resource_mut::<Game>()
        .0
        .field
        .set(cell.0, cell.1, cell.2, Entry::Block(Block { hp }));
    changed(world);
}

/// Take the block out of a cell.
fn clear(world: &mut World, cell: (i32, i32, i32)) {
    world
        .resource_mut::<Game>()
        .0
        .field
        .set(cell.0, cell.1, cell.2, Entry::Empty);
    changed(world);
}

/// The field has moved on, the way [`crate::game::field::sync`] reports one.
fn changed(world: &mut World) {
    let mut views = world.resource_mut::<Views>();
    views.version = views.version.wrapping_add(1);
}

/// The mesh the field is drawn with.
fn drawn(world: &mut World) -> Mesh3D {
    let entity = mesh(world).expect("the field has a mesh");
    world.get::<Mesh3D>(entity).expect("a mesh").clone()
}

/// The container an empty field starts with, drawn: the seed core is in it.
fn empty_container(world: &mut World) {
    world.resource_mut::<Game>().0.field.clear();
    changed(world);
    sync(world);
}

/// The whole field is one mesh, and two touching blocks omit their shared face.
#[test]
fn the_whole_field_is_one_mesh() {
    let mut world = world();
    empty_container(&mut world);
    set(&mut world, (4, 4, 4), 8);
    set(&mut world, (4, 4, 5), 3);

    sync(&mut world);

    let mesh = drawn(&mut world);
    assert_eq!(
        mesh.vertices.len(),
        10 * FACE_VERTICES,
        "two blocks share one hidden face, and every exposed face has a border"
    );
    assert_eq!(
        mesh.indices.len(),
        10 * FACE_INDICES,
        "the shared face's triangles are omitted"
    );
    assert!(
        mesh.indices
            .iter()
            .all(|index| (*index as usize) < mesh.vertices.len()),
        "every triangle reads a vertex the mesh holds"
    );
}

#[test]
fn clearing_the_last_block_removes_its_faces_and_numbers() {
    use crate::game::{components::CubePose, hp_text};

    let mut world = world();
    empty_container(&mut world);
    world.init_resource::<CubePose>();
    world.init_resource::<hp_text::HpText>();
    let container = world.spawn(()).id();
    let numbers = hp_text::spawn(&mut world, container);
    let field = mesh(&mut world).unwrap();
    let cell = (4, 4, 4);
    set(&mut world, cell, 8);
    sync(&mut world);
    hp_text::update(&mut world);
    let before = [field, numbers].map(|id| world.get::<Mesh3D>(id).unwrap().clone());

    clear(&mut world, cell);
    sync(&mut world);
    hp_text::update(&mut world);
    for (id, previous) in [field, numbers].into_iter().zip(before) {
        let current = world.get::<Mesh3D>(id).unwrap();
        assert!(current.vertices.is_empty() && current.indices.is_empty());
        assert!(!previous.vertices.is_empty() && !previous.indices.is_empty());
    }
}

#[test]
fn the_field_keeps_the_engine_s_default_material() {
    let mut world = world();
    let entity = mesh(&mut world).expect("the field has a mesh");
    let field = world.get::<Mesh3D>(entity).expect("a mesh");
    let default = Mesh3D::new(Vec::new(), Vec::new(), Color::WHITE);

    assert!(
        field.metallic == default.metallic
            && field.roughness == default.roughness
            && field.specular == default.specular
            && field.clearcoat == default.clearcoat
            && field.clearcoat_roughness == default.clearcoat_roughness,
        "the block palette changes colour only, not the original material"
    );
}

/// A block whose six neighbours are blocks is walled in by them: not one of its
/// faces is ever in view, so it is not written into the mesh at all.
#[test]
fn a_block_nothing_can_see_is_left_out() {
    let mut world = world();
    empty_container(&mut world);
    // A solid 3x3x3 lump of blocks: the middle one is walled in on every side.
    for i in 3..=5 {
        for j in 3..=5 {
            for k in 3..=5 {
                set(&mut world, (i, j, k), 8);
            }
        }
    }

    sync(&mut world);

    let mesh = drawn(&mut world);
    assert_eq!(
        mesh.vertices.len(),
        54 * FACE_VERTICES,
        "only the lump's outer faces remain"
    );

    // And a block that is no longer walled in comes back.
    clear(&mut world, (4, 3, 4));
    sync(&mut world);
    let mesh = drawn(&mut world);
    assert!(
        mesh.vertices.len() > 54 * FACE_VERTICES,
        "the newly exposed inner faces appear through the hole"
    );
}

/// A block wears its hit points as its colour, and its size is its cell's size
/// whatever it has left: a block wears by changing colour, not by shrinking.
#[test]
fn a_struck_block_changes_colour_in_the_mesh() {
    let mut world = world();
    empty_container(&mut world);
    set(&mut world, (4, 4, 4), 8);
    sync(&mut world);

    let before = drawn(&mut world);
    let face_vertices: Vec<_> = before
        .vertices
        .iter()
        .filter(|vertex| {
            vertex.color == [block_color(8).r, block_color(8).g, block_color(8).b, 1.0]
        })
        .collect();
    assert_eq!(
        face_vertices.len(),
        6 * 4,
        "every face centre is drawn in the colour of its hit points"
    );
    assert!(
        before.vertices.iter().any(|vertex| {
            vertex.color
                == [
                    block_outline_color(8).r,
                    block_outline_color(8).g,
                    block_outline_color(8).b,
                    block_outline_color(8).a,
                ]
        }),
        "and a dark edge separates it from the next cell"
    );

    set(&mut world, (4, 4, 4), 2);
    sync(&mut world);

    let after = drawn(&mut world);
    assert_eq!(
        after.vertices.len(),
        before.vertices.len(),
        "a struck block is the same cube, so the mesh is the same size"
    );
    assert!(
        after
            .vertices
            .iter()
            .filter(|vertex| vertex.color
                == [block_color(2).r, block_color(2).g, block_color(2).b, 1.0])
            .count()
            == 6 * 4,
        "and every face centre is drawn in the colour of what it has left"
    );
    assert!(
        after
            .vertices
            .iter()
            .zip(&before.vertices)
            .all(|(now, was)| now.position == was.position),
        "a struck block does not move"
    );
}

/// The mesh is rebuilt when the field moves on, and not otherwise: a frame that
/// changed nothing pays nothing.
#[test]
fn nothing_changed_is_nothing_rebuilt() {
    let mut world = world();
    empty_container(&mut world);
    set(&mut world, (4, 4, 4), 8);
    sync(&mut world);
    let built = drawn(&mut world);

    // The field changes without the field's own version moving on — which is
    // what a caller that never brought the view up to date looks like — and the
    // mesh is left alone.
    world
        .resource_mut::<Game>()
        .0
        .field
        .set(4, 4, 5, Entry::Block(Block { hp: 2 }));
    sync(&mut world);
    assert_eq!(
        drawn(&mut world).vertices.len(),
        built.vertices.len(),
        "a field nobody reported is not drawn"
    );

    changed(&mut world);
    sync(&mut world);
    assert!(
        drawn(&mut world).vertices.len() > built.vertices.len(),
        "and the block that arrived is drawn once the field says so"
    );
}

#[test]
fn newly_scattered_blocks_grow_from_small_to_full() {
    let mut world = world();
    empty_container(&mut world);
    let cell = (4, 4, 4);
    set(&mut world, cell, 8);
    crate::game::growth::begin(&mut world, vec![cell]);
    sync(&mut world);
    let width = |mesh: &Mesh3D| {
        let low = mesh
            .vertices
            .iter()
            .fold(f32::MAX, |at, vertex| at.min(vertex.position[0]));
        let high = mesh
            .vertices
            .iter()
            .fold(f32::MIN, |at, vertex| at.max(vertex.position[0]));
        high - low
    };
    let small = width(&drawn(&mut world));
    assert!(
        (small - block_size() * crate::game::tuning::ROUND_GROWTH_START_SCALE).abs() < 1e-5,
        "the new block starts tiny: {small}"
    );

    crate::game::growth::update(&mut world, crate::game::tuning::ROUND_GROWTH_SECS * 0.5);
    sync(&mut world);
    let middle = width(&drawn(&mut world));
    assert!(middle > small, "it grows in place");

    crate::game::growth::update(&mut world, crate::game::tuning::ROUND_GROWTH_SECS);
    sync(&mut world);
    assert!(
        (width(&drawn(&mut world)) - block_size()).abs() < 1e-5,
        "and finishes at its collision size"
    );
}

#[test]
fn a_growing_neighbour_keeps_the_faces_it_has_not_closed_yet() {
    let mut world = world();
    empty_container(&mut world);
    let first = (4, 4, 4);
    let second = (4, 4, 5);
    set(&mut world, first, 8);
    set(&mut world, second, 8);
    sync(&mut world);
    assert_eq!(
        drawn(&mut world).vertices.len(),
        10 * FACE_VERTICES,
        "two settled blocks omit their shared face"
    );

    crate::game::growth::begin(&mut world, vec![second]);
    sync(&mut world);
    assert_eq!(
        drawn(&mut world).vertices.len(),
        12 * FACE_VERTICES,
        "the gap shows both facing faces while the new block grows"
    );

    crate::game::growth::update(&mut world, crate::game::tuning::ROUND_GROWTH_SECS);
    sync(&mut world);
    assert_eq!(
        drawn(&mut world).vertices.len(),
        10 * FACE_VERTICES,
        "the shared face disappears once the blocks touch again"
    );
}

#[test]
fn every_exposed_face_has_a_dark_border_ring() {
    let mut world = world();
    empty_container(&mut world);
    set(&mut world, (4, 4, 4), 8);
    sync(&mut world);

    let mesh = drawn(&mut world);
    assert_eq!(mesh.vertices.len(), 6 * FACE_VERTICES);
    assert_eq!(mesh.indices.len(), 6 * FACE_INDICES);
    let outline = block_outline_color(8);
    let border_vertices = mesh
        .vertices
        .iter()
        .filter(|vertex| vertex.color == [outline.r, outline.g, outline.b, outline.a])
        .count();
    assert_eq!(
        border_vertices,
        6 * 8,
        "each face has an outer and an inner border ring"
    );
}

#[test]
fn the_border_follows_the_face_edges_instead_of_its_diagonals() {
    let mut world = world();
    empty_container(&mut world);
    set(&mut world, (4, 4, 4), 8);
    sync(&mut world);
    let mesh = drawn(&mut world);

    for face in 0..6 {
        let vertex_base = face * FACE_VERTICES;
        let index_base = face * FACE_INDICES;
        let normal = Vec3::from_array(mesh.vertices[vertex_base].normal);
        let tangent = if normal.x.abs() < 0.9 {
            (Vec3::X - normal * normal.x).normalize()
        } else {
            (Vec3::Y - normal * normal.y).normalize()
        };
        let bitangent = normal.cross(tangent);
        let face_center = mesh.vertices[vertex_base..vertex_base + 4]
            .iter()
            .map(|vertex| Vec3::from_array(vertex.position))
            .sum::<Vec3>()
            / 4.0;
        let flat = |position: Vec3| {
            let offset = position - face_center;
            (offset.dot(tangent).abs(), offset.dot(bitangent).abs())
        };

        // The eight border triangles come first. Each is one half of a narrow
        // edge strip, so one of its two in-plane extents stays within the
        // 1.5 mm border width.
        for triangle in 0..8 {
            let start = index_base + triangle * 3;
            let corners = &mesh.indices[start..start + 3];
            let [a, b, c] = [corners[0], corners[1], corners[2]]
                .map(|index| flat(Vec3::from_array(mesh.vertices[index as usize].position)));
            let width = a.0.max(b.0).max(c.0) - a.0.min(b.0).min(c.0);
            let height = a.1.max(b.1).max(c.1) - a.1.min(b.1).min(c.1);
            assert!(
                width.min(height) <= block_size() * 0.1,
                "face {face} border triangle {triangle} cuts across the face: {width} x {height}"
            );
        }
    }
}
