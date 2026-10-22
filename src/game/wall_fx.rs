//! The visual read of a ball striking one of the room's closed faces.
//!
//! A wall takes no damage, so the field's mesh cannot show its hit. The face
//! itself carries the flash instead: its glass shifts toward a brighter, cool
//! tint close to its own colour, and its frame and ribs glow softly. There is no
//! separate impact-point marker on a wall. The window never receives a hit
//! through physics; the identity check also keeps a stale contact from lighting
//! the one face that is open.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{Color, Mesh3D};

use crate::game::components::{Game, RigRefs};
use crate::game::touches::WallHit;
use crate::game::tuning::{
    CAGE_GLASS_ALPHA, CAGE_GLASS_COLOR, IMPACT_FLASH_SECS, WALL_IMPACT_COLOR,
    WALL_IMPACT_FRAME_GLOW, WALL_IMPACT_GLASS_ALPHA, WALL_IMPACT_RIB_GLOW,
};
use crate::sim::Face;

/// How much flash each face has left, indexed in [`Face::ALL`] order.
#[derive(Resource, Default)]
pub struct WallFlashes {
    left: [f32; Face::ALL.len()],
}

/// Start the wall read for every contact this frame. One hit per face refreshes
/// that face rather than stacking a second timer on it.
pub fn on_hits(world: &mut World, hits: &[WallHit]) {
    let window = world.get_resource::<Game>().map(|game| game.0.window);
    if let Some(mut flashes) = world.get_resource_mut::<WallFlashes>() {
        for hit in hits {
            if Some(hit.face) == window {
                continue;
            }
            let Some(slot) = Face::ALL.iter().position(|face| *face == hit.face) else {
                continue;
            };
            flashes.left[slot] = IMPACT_FLASH_SECS;
        }
    }
}

/// Run every wall flash down.
pub fn update(world: &mut World, dt: f32) {
    let Some(mut flashes) = world.get_resource_mut::<WallFlashes>() else {
        return;
    };
    for left in &mut flashes.left {
        *left = (*left - dt).max(0.0);
    }
}

/// Let the face drawing carry the wall flash. The caller has just written each
/// face's normal look, so this overlays the impact and also clears the glow from
/// a flash that ended this frame.
pub fn paint(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let Some(left) = world
        .get_resource::<WallFlashes>()
        .map(|flashes| flashes.left)
    else {
        return;
    };
    let window = world.get_resource::<Game>().map(|game| game.0.window);
    for (index, face) in Face::ALL.into_iter().enumerate() {
        if Some(face) == window {
            continue;
        }
        let strength = (left[index] / IMPACT_FLASH_SECS).clamp(0.0, 1.0);
        let parts = &refs.cube.faces[index];
        if let Some(mut glass) = world.get_mut::<Mesh3D>(parts.glass) {
            glass.color = glass_colour(strength);
        }
        let glow = super::effects::scaled(WALL_IMPACT_COLOR, strength * WALL_IMPACT_FRAME_GLOW);
        for entity in &parts.frame {
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
                mesh.emissive = glow;
            }
        }
        let rib_glow = super::effects::scaled(WALL_IMPACT_COLOR, strength * WALL_IMPACT_RIB_GLOW);
        for entity in &parts.ribs {
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
                mesh.emissive = rib_glow;
            }
        }
    }
}

/// The struck glass shifts toward the wall's cool highlight, then the normal
/// dark glass returns with the same linear fade the block impact uses.
fn glass_colour(strength: f32) -> Color {
    let at = |from: f32, to: f32| from + (to - from) * strength;
    Color::rgba(
        at(CAGE_GLASS_COLOR.r, WALL_IMPACT_COLOR.r),
        at(CAGE_GLASS_COLOR.g, WALL_IMPACT_COLOR.g),
        at(CAGE_GLASS_COLOR.b, WALL_IMPACT_COLOR.b),
        at(CAGE_GLASS_ALPHA, WALL_IMPACT_GLASS_ALPHA),
    )
}

#[cfg(test)]
mod tests;
