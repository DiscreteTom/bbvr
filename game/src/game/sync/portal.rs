//! The shot chooses the window immediately. Only its appearance takes time.

use draclyn::ecs::prelude::{Component, World};
use project_components::container::Cage;

use crate::game::components::{Game, RigRefs};
use crate::game::physics;
use crate::sim::Face;

const PORTAL_SECS: f32 = 0.2;

/// Fraction of the distance from the centre to a corner, per glass pane.
#[derive(Component)]
struct Opening(f32);

pub(super) fn sync_faces(world: &mut World, dt: f32) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let window = world.resource::<Game>().0.window;
    physics::set_window(world, &refs.cage, window);
    let style = world
        .get::<Cage>(refs.cube.root)
        .map(|cage| cage.style)
        .unwrap_or_default();
    let step = dt.max(0.0) / PORTAL_SECS;
    for (face, parts) in Face::ALL.into_iter().zip(&refs.cube.faces) {
        let open = face == window;
        let progress = if let Some(mut opening) = world.get_mut::<Opening>(parts.glass) {
            // Reversing aim walks the same circle back from its current radius.
            let next = if open {
                (opening.0 + step).min(1.0)
            } else {
                (opening.0 - step).max(0.0)
            };
            if opening.0 == next {
                continue;
            }
            opening.0 = next;
            next
        } else {
            // Start in the selected pose, independent of the prefab preview.
            let target = if open { 1.0 } else { 0.0 };
            world.entity_mut(parts.glass).insert(Opening(target));
            target
        };
        style.paint_portal(world, parts, progress);
    }
}
