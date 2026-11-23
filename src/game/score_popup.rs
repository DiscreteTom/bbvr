//! The block-coloured cube each block hit makes on its way to the container score.
//!
//! Every hit point taken off a block is worth one point, whether it leaves the
//! block standing or destroys it. The score is often above the player's view,
//! so a small cube in the block's colour starts on the visible side of the
//! cell, tumbles, grows once, then shrinks while flying to the scoreboard. Its
//! arrival releases the point the scoreboard held back when the hit happened.

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{Color, Mesh3D, Quat, Transform, Vec3};

use crate::game::components::CubePose;
use crate::game::tuning::*;
use crate::sim::grid::cell_center;

struct Popup {
    entity: Entity,
    start: Vec3,
    elapsed: f32,
    color: Color,
    spin: Vec3,
    destroyed: bool,
}

/// The hit-point popups still flying toward the scoreboard.
#[derive(Resource)]
pub struct ScorePopups {
    active: Vec<Popup>,
}

impl ScorePopups {
    pub fn new() -> Self {
        Self { active: Vec::new() }
    }

    /// Whether a block-hit point is still flying to the run panel.
    pub(crate) fn has_pending(&self) -> bool {
        !self.active.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn active_len(&self) -> usize {
        self.active.len()
    }
}

impl Default for ScorePopups {
    fn default() -> Self {
        Self::new()
    }
}

/// Move every popup toward the scoreboard, credit the ones that arrive, and
/// despawn them once they have.
pub fn update(world: &mut World, dt: f32) {
    if !super::flow::playing(world) {
        return;
    }
    let active = world
        .get_resource_mut::<ScorePopups>()
        .map(|mut popups| std::mem::take(&mut popups.active))
        .unwrap_or_default();
    let mut live = Vec::with_capacity(active.len());
    for mut popup in active {
        popup.elapsed = (popup.elapsed + dt).min(CONTAINER_SCORE_POPUP_SECS);
        let progress = (popup.elapsed / CONTAINER_SCORE_POPUP_SECS).clamp(0.0, 1.0);
        if progress >= 1.0 {
            world.despawn(popup.entity);
            super::container_score::credit_score(world, popup.destroyed);
            continue;
        }

        let target = super::container_score::anchor(world).unwrap_or(popup.start);
        let eased = smoothstep(progress);
        let up = world
            .get_resource::<CubePose>()
            .map(|pose| pose.rotation.inverse() * Vec3::Y)
            .unwrap_or(Vec3::Y);
        let arc = (progress * core::f32::consts::PI).sin() * CONTAINER_SCORE_POPUP_LIFT;
        let at = popup.start + (target - popup.start) * eased + up * arc;
        let rotation = Quat::from_rotation_x(popup.spin.x * popup.elapsed)
            * Quat::from_rotation_y(popup.spin.y * popup.elapsed)
            * Quat::from_rotation_z(popup.spin.z * popup.elapsed);
        let scale = scale_at(progress);
        let alpha = if progress > 0.82 {
            (1.0 - progress) / 0.18
        } else {
            1.0
        };
        if let Some(mut transform) = world.get_mut::<Transform>(popup.entity) {
            transform.translation = at;
            transform.rotation = rotation;
            transform.scale = Vec3::splat(scale);
        }
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(popup.entity) {
            mesh.color = Color::rgba(popup.color.r, popup.color.g, popup.color.b, alpha);
        }
        live.push(popup);
    }
    world.resource_mut::<ScorePopups>().active = live;
}

/// Remove every popup and release any held-back score for a new run.
pub(crate) fn clear(world: &mut World) {
    let active = world
        .get_resource_mut::<ScorePopups>()
        .map(|mut popups| std::mem::take(&mut popups.active))
        .unwrap_or_default();
    for popup in active {
        world.despawn(popup.entity);
    }
    super::container_score::reset_pending(world);
}

/// Start the `+1` for one hit point taken off a block.
///
/// This is called by the shared block-hit feedback for every hit, so balls and
/// lasers award the same score flight whether or not the block breaks.
pub(crate) fn spawn_for_block_hit(
    world: &mut World,
    cell: (i32, i32, i32),
    color: Color,
    destroyed: bool,
) {
    if world.get_resource::<ScorePopups>().is_none() {
        world.insert_resource(ScorePopups::new());
    }
    let Some(container) = world
        .get_resource::<super::container_score::ContainerScore>()
        .map(|score| score.container)
    else {
        return;
    };
    let center = cell_center(cell.0, cell.1, cell.2);
    let (offset, _) = super::marker::facing(world)
        .map(|facing| {
            facing.place(
                center,
                block_size() * 0.5
                    + CONTAINER_SCORE_POPUP_CUBE_SIZE * 0.5
                    + CONTAINER_SCORE_POPUP_LIFT,
            )
        })
        .unwrap_or((
            Vec3::Y
                * (block_size() * 0.5
                    + CONTAINER_SCORE_POPUP_CUBE_SIZE * 0.5
                    + CONTAINER_SCORE_POPUP_LIFT),
            Quat::IDENTITY,
        ));
    let start = center + offset;
    let mesh = Mesh3D::cube(CONTAINER_SCORE_POPUP_CUBE_SIZE, color)
        .blended()
        .single_sided();
    let entity = world
        .spawn((
            mesh,
            Transform {
                translation: start,
                ..Default::default()
            },
            ChildOf(container),
        ))
        .id();
    world.resource_mut::<ScorePopups>().active.push(Popup {
        entity,
        start,
        elapsed: 0.0,
        color,
        spin: spin_for(cell),
        destroyed,
    });
    super::container_score::begin_score(world, destroyed);
}

/// A deterministic tumble for a shard from `cell`, so a row of hits does not
/// move as one rigid block.
fn spin_for(cell: (i32, i32, i32)) -> Vec3 {
    let phase = cell.0 as f32 * 0.37 + cell.1 as f32 * 0.61 + cell.2 as f32 * 0.83;
    Vec3::new(4.0 + phase, 5.2 + phase * 0.7, 6.4 + phase * 1.3)
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn scale_at(progress: f32) -> f32 {
    let peak_at = 0.24;
    if progress < peak_at {
        1.0 + (CONTAINER_SCORE_POPUP_PEAK - 1.0) * smoothstep(progress / peak_at)
    } else {
        CONTAINER_SCORE_POPUP_PEAK
            + (CONTAINER_SCORE_POPUP_END - CONTAINER_SCORE_POPUP_PEAK)
                * smoothstep((progress - peak_at) / (1.0 - peak_at))
    }
}

#[cfg(test)]
mod tests;
