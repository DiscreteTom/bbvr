//! Drawing the field: one mesh per cell, and one pass to keep them in step.
//!
//! Every cell mesh is a child of the cube's root, so the whole field moves and
//! turns with the room for free — the simulation never has to know the room was
//! turned at all.

use draclyn::ecs::prelude::{Component, Entity, World};
use draclyn::{
    despawn_recursive, ChildOf, Collider3D, ColliderShape3D, LayerSet, Mesh3D, RigidBody3D,
    RigidBodyType3D, Sphere3D, Transform, Vec3,
};

use crate::game::components::{Game, RigRefs, Views};
use crate::game::physics::{solid_layer, Layer};
use crate::game::tuning::*;
use crate::sim::devices::{AXIS_X, AXIS_Y, AXIS_Z};
use crate::sim::grid::{cell_center, Entry};
use crate::sim::tuning::{CELL, GRID_N};
use crate::sim::Device;

enum Op {
    Despawn(Entity),
    /// A block that took damage: only its colour changes.
    Restyle(Entity, i32),
    Spawn(usize, Entry),
}

/// The grid cell a block stands in.
///
/// The physics world reports a collision as a pair of entities, and this is
/// what turns the block's half of it back into the cell the rules damage.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell(pub (i32, i32, i32));

/// One linear pass over the grid.
///
/// Because the snapshot holds what was drawn last time, this covers damage,
/// destruction, devices being consumed and a whole round of new blocks arriving
/// without any of those needing a case of its own.
pub fn sync(world: &mut World) {
    let len = (GRID_N * GRID_N * GRID_N) as usize;
    {
        let mut views = world.resource_mut::<Views>();
        if !views.initialized {
            views.resize(len);
            views.initialized = true;
        }
    }
    let dirty = {
        let mut game = world.resource_mut::<Game>();
        let was = game.0.field_dirty;
        game.0.field_dirty = false;
        was
    };
    if !dirty {
        return;
    }

    let entries: Vec<Entry> = world.resource::<Game>().0.field.entries().to_vec();
    let mut ops = Vec::new();
    {
        let mut views = world.resource_mut::<Views>();
        for (at, entry) in entries.iter().enumerate() {
            let previous = views.snapshot[at];
            if previous == *entry {
                continue;
            }
            views.snapshot[at] = *entry;
            match (views.cells[at], previous, *entry) {
                (Some(e), _, Entry::Empty) => {
                    views.cells[at] = None;
                    ops.push(Op::Despawn(e));
                }
                (None, _, Entry::Empty) => {}
                (Some(e), Entry::Block(_), Entry::Block(b)) => ops.push(Op::Restyle(e, b.hp)),
                (Some(e), _, new) => {
                    views.cells[at] = None;
                    ops.push(Op::Despawn(e));
                    ops.push(Op::Spawn(at, new));
                }
                (None, _, new) => ops.push(Op::Spawn(at, new)),
            }
        }
    }

    for op in ops {
        match op {
            Op::Despawn(e) => despawn_recursive(world, e),
            Op::Restyle(e, hp) => restyle_block(world, e, hp),
            Op::Spawn(at, entry) => {
                let entity = spawn_cell(world, at, entry);
                world.resource_mut::<Views>().cells[at] = Some(entity);
            }
        }
    }
}

/// Restyle a worn block: its colour tracks the hit points it has left. Its size
/// is its cell's size, always: a block wears by changing colour, not by shrinking.
fn restyle_block(world: &mut World, entity: Entity, hp: i32) {
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.color = block_color(hp);
    }
    // The number the block wears says the same thing, exactly.
    super::hp_text::renumber(world, entity, hp);
}

fn spawn_cell(world: &mut World, at: usize, entry: Entry) -> Entity {
    let n = GRID_N as usize;
    let i = (at % n) as i32;
    let j = ((at / n) % n) as i32;
    let k = (at / (n * n)) as i32;
    let center = cell_center(i, j, k);

    match entry {
        Entry::Block(block) => {
            // A block is its own collision: a static body living in the physics
            // world, placed by the cube's pose. Its mesh is the same entity, so
            // the engine's write-back is what draws it where it stands.
            let entity = world
                .spawn((
                    // A block is a solid cube: only the faces the player can
                    // see are worth drawing.
                    Mesh3D::cube(block_size(), block_color(block.hp)).single_sided(),
                    RigidBody3D {
                        body_type: RigidBodyType3D::Static,
                        ..Default::default()
                    },
                    Collider3D {
                        // A block collides as the cube it is drawn as, so a ball
                        // reflects off the face the player can see rather than
                        // off a cell-sized box reaching past it.
                        shape: ColliderShape3D::Cuboid(Vec3::splat(block_size())),
                        friction: 0.0,
                        restitution: 1.0,
                        sensor: false,
                        layer: LayerSet::of(Layer::Block),
                        mask: solid_layer(),
                    },
                    Cell((i, j, k)),
                    Transform {
                        // Authored in the cube's own space, like the room's
                        // slabs and the balls: the physical world never moves.
                        translation: center,
                        ..Default::default()
                    },
                ))
                .id();
            // Every block wears its hit points on all six of its faces.
            super::hp_text::dress(world, entity, center, block.hp);
            entity
        }
        Entry::Device(device) => {
            // A device has no volume, so it is not in the physics world at all:
            // it is something the rules look for in the cell a ball crosses
            // into. Its mesh is art, and stays a child of the room.
            let entity = spawn_device(world, center, device);
            if let Some(parent) = world.get_resource::<RigRefs>().map(|refs| refs.cube.root) {
                world.entity_mut(entity).insert(ChildOf(parent));
            }
            entity
        }
        Entry::Empty => {
            let entity = world.spawn(Transform::default()).id();
            if let Some(parent) = world.get_resource::<RigRefs>().map(|refs| refs.cube.root) {
                world.entity_mut(entity).insert(ChildOf(parent));
            }
            entity
        }
    }
}

fn spawn_device(world: &mut World, center: Vec3, device: Device) -> Entity {
    let (radius, color) = match device {
        Device::Laser { .. } => (CELL * 0.30, LASER_COLOR),
        Device::BallPickup => (pickup_radius(), PICKUP_COLOR),
        Device::Scrambler { .. } => (scrambler_radius(), SCRAMBLER_COLOR),
    };
    let entity = world
        .spawn((
            Mesh3D::sphere_with(
                Sphere3D {
                    radius,
                    height: radius * 2.0,
                    radial_segments: 12,
                    rings: 8,
                    ..Default::default()
                },
                color,
            )
            .single_sided(),
            Transform {
                translation: center,
                ..Default::default()
            },
        ))
        .id();

    // The pickup says what it gives: a `+1` lying flat over it.
    if matches!(device, Device::BallPickup) {
        super::pickup_text::dress(world, entity, center);
    }

    // The scrambler says what it does: three arrows standing up like a trident.
    if matches!(device, Device::Scrambler { .. }) {
        super::scrambler_text::dress(world, entity, center);
    }

    // A laser wears a bar for each axis it fires along, so the player can read
    // what it will do before spending the round's ball on it.
    if let Device::Laser { axes, .. } = device {
        let bar = CELL * 0.12;
        let length = CELL * 1.9;
        for (bit, size) in [
            (AXIS_X, Vec3::new(length, bar, bar)),
            (AXIS_Y, Vec3::new(bar, length, bar)),
            (AXIS_Z, Vec3::new(bar, bar, length)),
        ] {
            if axes & bit == 0 {
                continue;
            }
            world.spawn((
                Mesh3D::cuboid(size, LASER_COLOR).single_sided(),
                Transform::default(),
                ChildOf(entity),
            ));
        }
    }
    entity
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::effects::test_support::world_with;
    use crate::sim::grid::{idx, Block};

    #[test]
    fn a_worn_block_is_drawn_the_same_size_as_a_fresh_one() {
        let mut world = world_with(1);
        {
            let mut game = world.resource_mut::<Game>();
            game.0.field.clear();
            game.0.field.set(4, 4, 4, Entry::Block(Block { hp: 1 }));
            game.0.field.set(4, 4, 5, Entry::Block(Block { hp: 8 }));
            game.0.field_dirty = true;
        }

        sync(&mut world);

        let (worn, fresh) = {
            let views = world.resource::<Views>();
            (
                views.cells[idx(4, 4, 4)].expect("the worn block is drawn"),
                views.cells[idx(4, 4, 5)].expect("the fresh block is drawn"),
            )
        };
        fn scale(world: &World, entity: Entity) -> Vec3 {
            world
                .get::<Transform>(entity)
                .expect("a drawn block has a transform")
                .scale
        }
        assert_eq!(
            scale(&world, worn),
            scale(&world, fresh),
            "a worn block is not drawn smaller than a fresh one"
        );
        assert_eq!(
            scale(&world, fresh),
            Vec3::ONE,
            "every block is drawn at its own cell's size"
        );

        // Damage recolours the block where it stands, and does nothing else.
        let before = world.get::<Mesh3D>(fresh).expect("drawn").color;
        {
            let mut game = world.resource_mut::<Game>();
            game.0.field.set(4, 4, 5, Entry::Block(Block { hp: 2 }));
            game.0.field_dirty = true;
        }
        sync(&mut world);
        let after = world.get::<Mesh3D>(fresh).expect("the same block").color;
        assert_ne!(
            (before.r, before.g, before.b),
            (after.r, after.g, after.b),
            "a struck block changes colour"
        );
        assert_eq!(
            scale(&world, fresh),
            Vec3::ONE,
            "and it is still the size of its cell"
        );
    }

    /// A block collides as the cube it is drawn as. The collider used to be a
    /// whole cell, a millimetre and a half proud of every drawn face, so the
    /// ball bounced off empty space next to the surface the player could see.
    #[test]
    fn a_block_bounces_a_ball_off_the_face_it_is_drawn_with() {
        let mut world = world_with(1);
        {
            let mut game = world.resource_mut::<Game>();
            game.0.field.clear();
            game.0.field.set(4, 4, 4, Entry::Block(Block { hp: 8 }));
            game.0.field_dirty = true;
        }

        sync(&mut world);

        let block = world.resource::<Views>().cells[idx(4, 4, 4)].expect("the block is drawn");
        let collider = world.get::<Collider3D>(block).expect("a collider");
        assert_eq!(
            collider.shape,
            ColliderShape3D::Cuboid(Vec3::splat(block_size())),
            "the collision wears the mesh's own measurement"
        );
        let mesh = world.get::<Mesh3D>(block).expect("a mesh");
        let drawn = mesh
            .vertices
            .iter()
            .fold(0.0f32, |widest, v| widest.max(v.position[0].abs()))
            * 2.0;
        assert!(
            (drawn - block_size()).abs() < 1e-5,
            "and the mesh is the same cube: {drawn} m against {} m",
            block_size()
        );
    }
}
