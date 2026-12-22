//! The short play-out of a round's newly scattered blocks.
//!
//! The simulation grows the field at the end of a completed round. The view
//! keeps the new block cells for a brief scale-in, during which the player
//! cannot fire and the aim line is held down. Existing blocks stay full size;
//! only the cells that changed from empty to a block are animated.

use draclyn::ecs::prelude::{Resource, World};

use super::tuning::{ROUND_GROWTH_SECS, ROUND_GROWTH_START_SCALE};

/// The cells from the latest scatter that are still growing in.
#[derive(Resource, Default)]
pub struct Growth {
    cells: Vec<(i32, i32, i32)>,
    elapsed: f32,
    active: bool,
    final_rebuild: bool,
}

/// Begin growing the newly scattered block cells.
pub fn begin(world: &mut World, cells: Vec<(i32, i32, i32)>) {
    if world.get_resource::<Growth>().is_none() {
        world.insert_resource(Growth::default());
    }
    let mut growth = world.resource_mut::<Growth>();
    growth.cells = cells;
    growth.elapsed = 0.0;
    growth.active = true;
    growth.final_rebuild = false;
}

/// Forget any growth that belonged to a previous run.
pub fn clear(world: &mut World) {
    if let Some(mut growth) = world.get_resource_mut::<Growth>() {
        growth.cells.clear();
        growth.elapsed = 0.0;
        growth.active = false;
        growth.final_rebuild = false;
    }
}

/// Advance the scale-in and leave one final full-size rebuild behind when it
/// finishes.
pub fn update(world: &mut World, dt: f32) {
    let Some(mut growth) = world.get_resource_mut::<Growth>() else {
        return;
    };
    if !growth.active {
        return;
    }
    growth.elapsed += dt;
    if growth.elapsed >= ROUND_GROWTH_SECS {
        growth.active = false;
        growth.final_rebuild = true;
    }
}

/// Whether the field is still playing its round-growth animation.
pub fn animating(world: &World) -> bool {
    world
        .get_resource::<Growth>()
        .is_some_and(|growth| growth.active)
}

/// Whether shooting is allowed. A view without the resource is ready.
pub fn ready(world: &World) -> bool {
    !animating(world)
}

/// Whether the field mesh needs another shape this frame.
pub fn needs_rebuild(world: &World) -> bool {
    world
        .get_resource::<Growth>()
        .is_some_and(|growth| growth.active || growth.final_rebuild)
}

/// The scale for one block cell: new cells grow from the start scale, every
/// other cell remains fully grown.
pub fn scale_for(world: &World, cell: (i32, i32, i32)) -> f32 {
    let Some(growth) = world.get_resource::<Growth>() else {
        return 1.0;
    };
    if !growth.active || !growth.cells.contains(&cell) {
        return 1.0;
    }
    let t = (growth.elapsed / ROUND_GROWTH_SECS).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - t).powi(3);
    ROUND_GROWTH_START_SCALE + (1.0 - ROUND_GROWTH_START_SCALE) * eased
}

/// The final rebuild has been made.
pub fn rebuilt(world: &mut World) {
    if let Some(mut growth) = world.get_resource_mut::<Growth>() {
        growth.final_rebuild = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_blocks_grow_quickly_while_the_old_container_stays_put() {
        let mut world = World::new();
        let cell = (4, 4, 4);
        begin(&mut world, vec![cell]);
        assert_eq!(
            scale_for(&world, cell),
            ROUND_GROWTH_START_SCALE,
            "the new block starts tiny"
        );
        update(&mut world, ROUND_GROWTH_SECS * 0.5);
        let half = scale_for(&world, cell);
        assert!(
            half > 0.8,
            "ease-out makes most of the growth happen early: {half}"
        );
        assert_eq!(scale_for(&world, (5, 5, 5)), 1.0);
        update(&mut world, ROUND_GROWTH_SECS);
        assert!(!animating(&world));
        assert!(needs_rebuild(&world), "one final full-size mesh is owed");
        rebuilt(&mut world);
        assert!(!needs_rebuild(&world));
    }

    #[test]
    fn a_run_cannot_fire_until_growth_is_finished() {
        let mut world = World::new();
        begin(&mut world, vec![(4, 4, 4)]);
        assert!(!ready(&world));
        update(&mut world, ROUND_GROWTH_SECS);
        assert!(ready(&world));
    }
}
