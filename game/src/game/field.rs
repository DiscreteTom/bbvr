//! Drawing the field: one mesh per cell, and one pass to keep them in step.
//!
//! Every cell mesh is a child of the cube's root, so the whole field moves and
//! turns with the container for free — the simulation never has to know the container was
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
use crate::sim::grid::{cell_center, cell_of, Entry};
use crate::sim::tuning::{CELL, GRID_N};
use crate::sim::Device;

enum Op {
    Despawn(Entity),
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
    if dirty {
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
                    // A block standing where a block stood is the same block:
                    // only what it is worth has changed, and the field's own
                    // mesh and numbers are drawn from the field rather than
                    // restyled in place, so there is nothing to do here.
                    //
                    // It is where the block *was* that says the entity is the
                    // block's own, not what the cell holds now: a device brings
                    // a drawing of its own, and the round's sweep and the
                    // round's scatter run in the same call, so a cell can go
                    // straight from a laser to a block with no empty frame in
                    // between. That cell is rebuilt rather than kept.
                    (Some(_), Entry::Block(_), Entry::Block(_)) => {}
                    // Triggering a device only changes when it leaves the
                    // field. Its model, labels and continuous sparkle stay the
                    // same, so preserving its entity avoids restarting them.
                    (Some(_), Entry::Device(before), Entry::Device(after))
                        if before.is_trigger_transition(after) => {}
                    (Some(e), _, new) => {
                        views.cells[at] = None;
                        ops.push(Op::Despawn(e));
                        ops.push(Op::Spawn(at, new));
                    }
                    (None, _, new) => ops.push(Op::Spawn(at, new)),
                }
            }
            // The field has moved on: anything drawn from it is now stale.
            views.version = views.version.wrapping_add(1);
        }

        for op in ops {
            match op {
                Op::Despawn(e) => despawn_recursive(world, e),
                Op::Spawn(at, entry) => {
                    let entity = spawn_cell(world, at, entry);
                    world.resource_mut::<Views>().cells[at] = Some(entity);
                }
            }
        }
    }
    // The blocks are one mesh drawn from the field, so it is brought up to date
    // with whatever the field now says: a round arriving, a block breaking, a
    // hit landing on one.
    super::blocks::sync(world);
}

fn spawn_cell(world: &mut World, at: usize, entry: Entry) -> Entity {
    let (i, j, k) = cell_of(at);
    let center = cell_center(i, j, k);

    match entry {
        Entry::Block(_) => {
            // A block is its own collision: a static body living in the physics
            // world, placed by the cube's pose. It carries no mesh of its own:
            // the whole field is drawn as one (see [`super::blocks`]), so what
            // stands here is the collision and the cell the rules hit.
            world
                .spawn((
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
                        // Authored in the cube's own space, like the container's
                        // slabs and the balls: the physical world never moves.
                        translation: center,
                        ..Default::default()
                    },
                ))
                .id()
        }
        Entry::Device(device) => {
            // A device has no volume, so it is not in the physics world at all:
            // it is something the rules look for in the cell a ball crosses
            // into. Its mesh is art, and stays a child of the container.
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
    let (radius, color, glow) = match device {
        Device::Laser { .. } => (CELL * 0.30, LASER_COLOR, Some(LASER_COLOR)),
        Device::BallPickup => (
            pickup_radius(),
            PICKUP_COLOR,
            Some(crate::game::tuning::BREAK_BURST_COLOR),
        ),
        Device::Scrambler { .. } => (scrambler_radius(), SCRAMBLER_COLOR, Some(SCRAMBLER_COLOR)),
        Device::Golden { .. } => (scrambler_radius(), GOLDEN_DEVICE_COLOR, None),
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

    if let Some(color) = glow {
        super::device_fx::spawn(world, entity, color);
    }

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
    use draclyn::ecs::prelude::QueryState;
    use draclyn::Particles3D;

    use crate::game::effects::test_support::world_with;
    use crate::sim::devices;
    use crate::sim::grid::{idx, Block};
    use crate::sim::{Device, Rng};

    #[test]
    fn a_block_is_its_collision_and_its_cell() {
        let mut world = world_with(1);
        {
            let mut game = world.resource_mut::<Game>();
            game.0.field.clear();
            game.0.field.set(4, 4, 4, Entry::Block(Block { hp: 8 }));
            game.0.field_dirty = true;
        }

        sync(&mut world);

        let block = world.resource::<Views>().cells[idx(4, 4, 4)].expect("the block is tracked");
        assert!(
            world.get::<Mesh3D>(block).is_none(),
            "a block carries no mesh of its own: the whole field is one mesh"
        );
        assert_eq!(
            world.get::<Cell>(block).map(|cell| cell.0),
            Some((4, 4, 4)),
            "it is the cell the rules hit"
        );
        assert!(
            world.get::<Collider3D>(block).is_some(),
            "and it is its own collision"
        );
    }

    #[test]
    fn the_ball_pickup_is_drawn_in_the_standard_balls_white() {
        assert_eq!(PICKUP_COLOR, ball_color(crate::sim::BallType::Standard));

        let mut world = world_with(1);
        let pickup = spawn_device(&mut world, Vec3::ZERO, Device::BallPickup);
        assert_eq!(world.get::<Mesh3D>(pickup).unwrap().color, PICKUP_COLOR);
    }

    #[test]
    fn readable_devices_wear_a_sparkle_in_their_own_colour() {
        let mut world = world_with(1);
        for (device, expected) in [
            (
                Device::laser(&mut Rng::new(2)),
                crate::game::tuning::LASER_COLOR,
            ),
            (Device::BallPickup, crate::game::tuning::BREAK_BURST_COLOR),
            (Device::scrambler(), crate::game::tuning::SCRAMBLER_COLOR),
        ] {
            let parent = spawn_device(&mut world, Vec3::ZERO, device);
            let mut glows = QueryState::<(&Particles3D, &ChildOf)>::new(&mut world);
            let glow = glows
                .iter(&world)
                .find_map(|(particles, child)| {
                    (child.0 == parent).then_some(particles.material.color)
                })
                .expect("the readable device has a sparkle");
            assert_eq!(glow, expected, "{device:?} uses its own colour");
        }
    }

    #[test]
    fn a_triggered_laser_keeps_its_sparkle_until_the_round_is_cleared() {
        let mut world = world_with(1);
        let at = (4, 4, 4);
        put_cell(
            &mut world,
            at,
            Entry::Device(Device::laser(&mut Rng::new(2))),
        );
        sync(&mut world);

        let device = world.resource::<Views>().cells[idx(at.0, at.1, at.2)]
            .expect("the laser stands in the container");
        let sparkle = {
            let mut emitters = QueryState::<(Entity, &Particles3D, &ChildOf)>::new(&mut world);
            emitters
                .iter(&world)
                .find_map(|(entity, _, child)| (child.0 == device).then_some(entity))
                .expect("the laser has a continuous sparkle")
        };

        {
            let mut game = world.resource_mut::<Game>();
            devices::trigger_laser(&mut game.0.field, at).expect("the laser fires");
            game.0.field_dirty = true;
        }
        sync(&mut world);

        assert_eq!(
            world.resource::<Views>().cells[idx(at.0, at.1, at.2)],
            Some(device),
            "recording the trigger does not rebuild the device"
        );
        assert!(
            world.get_entity(sparkle).is_ok(),
            "the continuous sparkle keeps running instead of restarting"
        );

        {
            let mut game = world.resource_mut::<Game>();
            assert_eq!(devices::sweep_triggered(&mut game.0.field), 1);
            game.0.field_dirty = true;
        }
        sync(&mut world);

        assert!(world.get_entity(device).is_err(), "the spent laser leaves");
        assert!(
            world.get_entity(sparkle).is_err(),
            "its sparkle leaves with it at the round boundary"
        );
    }

    /// A block collides as the cube it is drawn as. The collider used to be a
    /// whole cell, a millimetre and a half proud of every drawn face, so the
    /// ball bounced off empty space next to the surface the player could see.
    #[test]
    fn a_block_bounces_a_ball_off_the_face_it_is_drawn_with() {
        let mut world = world_with(1);
        // The field is drawn by one mesh, which has to be in the world for the
        // block to have anything to be drawn with.
        let container = world.spawn(()).id();
        crate::game::blocks::spawn(&mut world, container);
        {
            let mut game = world.resource_mut::<Game>();
            game.0.field.clear();
            game.0.field.set(4, 4, 4, Entry::Block(Block { hp: 8 }));
            game.0.field_dirty = true;
        }

        sync(&mut world);

        let block = world.resource::<Views>().cells[idx(4, 4, 4)].expect("the block is tracked");
        let collider = world.get::<Collider3D>(block).expect("a collider");
        assert_eq!(
            collider.shape,
            ColliderShape3D::Cuboid(Vec3::splat(block_size())),
            "the collision wears the block's own measurement"
        );
        // And the field's own mesh draws that same cube: what a ball bounces
        // off is what the player sees.
        let drawn = {
            let entity = crate::game::blocks::mesh(&mut world).expect("the field's mesh");
            let mesh = world.get::<Mesh3D>(entity).expect("a mesh");
            let widest = mesh
                .vertices
                .iter()
                .fold(f32::MIN, |widest, v| widest.max(v.position[0]));
            let narrowest = mesh
                .vertices
                .iter()
                .fold(f32::MAX, |narrowest, v| narrowest.min(v.position[0]));
            widest - narrowest
        };
        assert!(
            (drawn - block_size()).abs() < 1e-5,
            "and the mesh is the same cube: {drawn} m against {} m",
            block_size()
        );
    }

    /// Set one cell of the field, and say the view has to re-read it.
    fn put_cell(world: &mut World, at: (i32, i32, i32), entry: Entry) {
        let mut game = world.resource_mut::<Game>();
        game.0.field.set(at.0, at.1, at.2, entry);
        game.0.field_dirty = true;
    }

    /// A block scattered into the cell a device has just left takes the cell:
    /// the device's own drawing goes with the device.
    ///
    /// Both halves of this happen in the one frame a round ends on. The sweep
    /// that takes out a device the round reached and the scatter that grows the
    /// field run in the same call — `Sim::end_round` — so the field a frame
    /// reports can go from a laser to a block in the same cell, with no empty
    /// frame in between.
    ///
    /// What stood there last time is what says whether the entity is a block's.
    /// Reading only the new entry — a block where anything stood is a block
    /// that is being hit, and is left in place — left the device standing in the
    /// cell the block took: the container drew the laser's sphere and bars inside
    /// that block, and the block was never given the collision that is the whole
    /// of the entity a block is.
    #[test]
    fn a_block_grown_over_a_device_takes_the_cell_from_it() {
        let mut world = world_with(1);
        let at = (4, 4, 4);
        put_cell(
            &mut world,
            at,
            Entry::Device(Device::laser(&mut Rng::new(2))),
        );

        sync(&mut world);

        let device = world.resource::<Views>().cells[idx(4, 4, 4)]
            .expect("the laser stands in the container");
        assert!(
            world.get::<Mesh3D>(device).is_some(),
            "a device is drawn with a mesh of its own"
        );

        put_cell(&mut world, at, Entry::Block(Block { hp: 5 }));

        sync(&mut world);

        assert!(
            world.get_entity(device).is_err(),
            "the laser the block grew over is gone, drawing and all"
        );
        let block = world.resource::<Views>().cells[idx(4, 4, 4)]
            .expect("the block stands in the container");
        assert!(
            world.get::<Mesh3D>(block).is_none(),
            "and what stands there is the block, not the device: the field \
             draws a block, and the cell is its collision"
        );
        assert_eq!(
            world.get::<Cell>(block).map(|cell| cell.0),
            Some(at),
            "the new entity is the cell the rules hit"
        );
    }
}
