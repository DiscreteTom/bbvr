//! The block-coloured cube each block hit makes on its way to the container score.
//!
//! Every hit point taken off a block is worth one point, whether it leaves the
//! block standing or destroys it. The score is often above the player's view,
//! so a small cube in the block's colour starts on the visible side of the
//! cell, tumbles, grows once, then shrinks while flying to the scoreboard. Its
//! arrival releases the point the scoreboard held back when the hit happened.

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{Color, Mesh3D, Quat, Transform, Vec3, Visibility};

use crate::game::components::CubePose;
use crate::game::tuning::*;
use crate::sim::grid::cell_center;

struct Popup {
    start: Vec3,
    at: Vec3,
    rotation: Quat,
    scale: f32,
    alpha: f32,
    elapsed: f32,
    color: Color,
    spin: Vec3,
    destroyed: bool,
}

/// The hit-point popups still flying toward the scoreboard.
#[derive(Resource)]
pub struct ScorePopups {
    active: Vec<Popup>,
    batch: Option<Entity>,
}

impl ScorePopups {
    pub fn new() -> Self {
        Self {
            active: Vec::new(),
            batch: None,
        }
    }

    /// Whether a block-hit point is still flying to the run panel.
    pub(crate) fn has_pending(&self) -> bool {
        !self.active.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn active_len(&self) -> usize {
        self.active.len()
    }

    #[cfg(test)]
    fn batch(&self) -> Option<Entity> {
        self.batch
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
        popup.at = at;
        popup.rotation = rotation;
        popup.scale = scale;
        popup.alpha = alpha;
        live.push(popup);
    }
    world.resource_mut::<ScorePopups>().active = live;
    sync_batch(world);
}

/// Remove every popup and release any held-back score for a new run.
pub(crate) fn clear(world: &mut World) {
    let active = world
        .get_resource_mut::<ScorePopups>()
        .map(|mut popups| std::mem::take(&mut popups.active))
        .unwrap_or_default();
    drop(active);
    sync_batch(world);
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
    ensure_batch(world, container);
    {
        let mut popups = world.resource_mut::<ScorePopups>();
        popups.active.push(Popup {
            start,
            at: start,
            rotation: Quat::IDENTITY,
            scale: 1.0,
            alpha: 1.0,
            elapsed: 0.0,
            color,
            spin: spin_for(cell),
            destroyed,
        });
    }
    super::container_score::begin_score(world, destroyed);
}

fn ensure_batch(world: &mut World, container: Entity) {
    if world
        .get_resource::<ScorePopups>()
        .is_some_and(|popups| popups.batch.is_some())
    {
        return;
    }
    let entity = world
        .spawn((empty_batch(), Transform::default(), ChildOf(container)))
        .id();
    world.resource_mut::<ScorePopups>().batch = Some(entity);
}

/// Rebuild the one mesh every live score shard is drawn from.
fn sync_batch(world: &mut World) {
    let Some(entity) = world
        .get_resource::<ScorePopups>()
        .and_then(|popups| popups.batch)
    else {
        return;
    };
    let mesh = world
        .get_resource::<ScorePopups>()
        .map(|popups| batch_mesh(&popups.active))
        .unwrap_or_else(empty_batch);
    let visible = world
        .get_resource::<ScorePopups>()
        .is_some_and(|popups| !popups.active.is_empty());
    world.entity_mut(entity).insert(mesh);
    if visible {
        world.entity_mut(entity).remove::<Visibility>();
    } else {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
}

fn empty_batch() -> Mesh3D {
    Mesh3D::new(Vec::new(), Vec::new(), Color::WHITE)
        .blended()
        .single_sided()
}

fn batch_mesh(active: &[Popup]) -> Mesh3D {
    if active.is_empty() {
        return empty_batch();
    }
    let base = Mesh3D::cube(CONTAINER_SCORE_POPUP_CUBE_SIZE, Color::WHITE)
        .blended()
        .single_sided();
    let mut vertices = Vec::with_capacity(base.vertices.len() * active.len());
    let mut indices = Vec::with_capacity(base.indices.len() * active.len());
    for popup in active {
        let base_vertex = vertices.len() as u32;
        for source in &base.vertices {
            let mut vertex = *source;
            vertex.position = (popup.at
                + popup.rotation * (Vec3::from_array(source.position) * popup.scale))
                .to_array();
            vertex.normal = (popup.rotation * Vec3::from_array(source.normal)).to_array();
            let tangent = popup.rotation
                * Vec3::from_array([source.tangent[0], source.tangent[1], source.tangent[2]]);
            vertex.tangent = [tangent.x, tangent.y, tangent.z, source.tangent[3]];
            vertex.color = [popup.color.r, popup.color.g, popup.color.b, popup.alpha];
            vertices.push(vertex);
        }
        indices.extend(base.indices.iter().map(|index| index + base_vertex));
    }
    Mesh3D::new(vertices, indices, Color::WHITE)
        .blended()
        .single_sided()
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
