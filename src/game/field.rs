//! Drawing the grid: one mesh per cell, and one pass to keep them in step.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{despawn_recursive, ChildOf, Mesh3D, Sphere3D, Transform, Vec3};

use crate::game::components::{BaseScale, Game, Views};
use crate::game::tuning::*;
use crate::sim::devices::{AXIS_X, AXIS_Y, AXIS_Z};
use crate::sim::grid::{cell_center, Entry};
use crate::sim::tuning::{CELL, GRID_H, GRID_W};
use crate::sim::Device;

enum Op {
    Despawn(Entity),
    /// A block that took damage: only its colour and size change.
    Restyle(Entity, i32, i32, bool),
    Spawn(usize, Entry),
}

/// One linear pass over the grid.
///
/// Because the snapshot holds what was drawn last time, this covers damage,
/// destruction, devices being consumed and the whole field advancing one cell,
/// without any of those needing a case of its own.
pub fn sync(world: &mut World) {
    let len = (GRID_W * GRID_H * crate::sim::tuning::GRID_D) as usize;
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
                (Some(e), Entry::Block(_), Entry::Block(b)) => {
                    ops.push(Op::Restyle(e, b.hp, b.max_hp, b.spike))
                }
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
            Op::Restyle(e, hp, max_hp, spike) => restyle_block(world, e, hp, max_hp, spike),
            Op::Spawn(at, entry) => {
                let entity = spawn_cell(world, at, entry);
                world.resource_mut::<Views>().cells[at] = Some(entity);
            }
        }
    }
}

/// Restyle a worn block: the colour tracks how expensive it is, the size how
/// worn it is.
fn restyle_block(world: &mut World, entity: Entity, hp: i32, max_hp: i32, spike: bool) {
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.color = block_color(hp, spike);
    }
    let size = block_scale(hp, max_hp);
    if let Some(mut base) = world.get_mut::<BaseScale>(entity) {
        base.0 = size;
    }
    if let Some(mut transform) = world.get_mut::<Transform>(entity) {
        transform.scale = Vec3::splat(size);
    }
}

fn spawn_cell(world: &mut World, at: usize, entry: Entry) -> Entity {
    let i = (at % GRID_W as usize) as i32;
    let j = ((at / GRID_W as usize) % GRID_H as usize) as i32;
    let k = (at / (GRID_W * GRID_H) as usize) as i32;
    let center = cell_center(i, j, k);

    match entry {
        Entry::Block(block) => world
            .spawn((
                // The shape is the block's own: a full cube mirrors a shot, a
                // sliced one deflects it, and the player reads that from the
                // silhouette before anything else.
                super::shape::block_mesh(
                    block_size(),
                    block_color(block.hp, block.spike),
                    block.shape,
                ),
                BaseScale(block_scale(block.hp, block.max_hp)),
                Transform {
                    translation: center,
                    scale: Vec3::splat(block_scale(block.hp, block.max_hp)),
                    ..Default::default()
                },
            ))
            .id(),
        Entry::Device(device) => spawn_device(world, center, device),
        Entry::Empty => world.spawn(Transform::default()).id(),
    }
}

fn spawn_device(world: &mut World, center: Vec3, device: Device) -> Entity {
    let (radius, color) = match device {
        Device::Laser { .. } => (0.115, LASER_COLOR),
        Device::BallPickup => (0.105, PICKUP_COLOR),
        Device::Coin => (0.070, COIN_COLOR),
        Device::Scrambler => (0.100, SCRAMBLER_COLOR),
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
            ),
            Transform {
                translation: center,
                ..Default::default()
            },
            BaseScale(1.0),
        ))
        .id();

    // A laser wears a bar for each axis it fires along, so the player can read
    // what it will do before spending a ball on it.
    if let Device::Laser { axes, .. } = device {
        let bar = 0.05;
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
                Mesh3D::cuboid(size, LASER_COLOR),
                Transform::default(),
                ChildOf(entity),
            ));
        }
    }
    entity
}
