//! The field's own tests: what one mesh holds, which blocks are left out of it,
//! and what a block's hit points do to the colour it is drawn in.

use super::*;
use crate::game::components::Views;
use crate::sim::grid::Block;
use crate::sim::Sim;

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
    let cube = Mesh3D::cube(block_size(), Color::WHITE);
    assert_eq!(
        mesh.vertices.len(),
        2 * cube.vertices.len() - 8,
        "two blocks share one hidden face in the one mesh"
    );
    assert_eq!(
        mesh.indices.len(),
        2 * cube.indices.len() - 12,
        "and the shared face's two triangles are omitted"
    );
    assert!(
        mesh.indices
            .iter()
            .all(|index| (*index as usize) < mesh.vertices.len()),
        "every triangle reads a vertex the mesh holds"
    );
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
        54 * 4,
        "only the lump's outer faces remain"
    );

    // And a block that is no longer walled in comes back.
    clear(&mut world, (4, 3, 4));
    sync(&mut world);
    let mesh = drawn(&mut world);
    assert!(
        mesh.vertices.len() > 54 * 4,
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

    let cube = Mesh3D::cube(block_size(), Color::WHITE);
    let before = drawn(&mut world);
    assert_eq!(
        before.vertices[..cube.vertices.len()]
            .iter()
            .map(|vertex| vertex.color)
            .collect::<Vec<_>>(),
        vec![[block_color(8).r, block_color(8).g, block_color(8).b, 1.0]; cube.vertices.len()],
        "the cube is drawn in the colour of its hit points"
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
        after.vertices[..cube.vertices.len()]
            .iter()
            .all(|vertex| vertex.color
                == [block_color(2).r, block_color(2).g, block_color(2).b, 1.0]),
        "and it is drawn in the colour of what it has left"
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
    let cube = Mesh3D::cube(block_size(), Color::WHITE);
    assert_eq!(
        drawn(&mut world).vertices.len(),
        2 * cube.vertices.len() - 8,
        "two settled blocks omit their shared face"
    );

    crate::game::growth::begin(&mut world, vec![second]);
    sync(&mut world);
    assert_eq!(
        drawn(&mut world).vertices.len(),
        2 * cube.vertices.len(),
        "the gap shows both facing faces while the new block grows"
    );

    crate::game::growth::update(&mut world, crate::game::tuning::ROUND_GROWTH_SECS);
    sync(&mut world);
    assert_eq!(
        drawn(&mut world).vertices.len(),
        2 * cube.vertices.len() - 8,
        "the shared face disappears once the blocks touch again"
    );
}
