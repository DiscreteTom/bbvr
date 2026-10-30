//! The `+1` each block damage makes on its way to the room score.
//!
//! A hit already flashes its block, but the score is often above the player's
//! view. The popup starts on the visible side of the struck cell, grows once,
//! then shrinks while flying to the scoreboard. Its arrival releases the one
//! damage point the scoreboard held back when the hit happened.

use draclyn::ecs::prelude::{ChildOf, Entity, Resource, World};
use draclyn::{Color, Mesh3D, Quat, Transform, Vec2, Vec3};

use crate::game::components::{Aim, CubePose};
use crate::game::digits::NumberPage;
use crate::game::hp_text::face_rotation;
use crate::game::tuning::*;
use crate::sim::grid::cell_center;

struct Popup {
    entity: Entity,
    start: Vec3,
    elapsed: f32,
}

/// The damage popups still flying toward the scoreboard.
#[derive(Resource)]
pub struct ScorePopups {
    page: NumberPage,
    active: Vec<Popup>,
}

impl ScorePopups {
    pub fn new() -> Self {
        Self {
            page: NumberPage::build(),
            active: Vec::new(),
        }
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
        popup.elapsed = (popup.elapsed + dt).min(ROOM_SCORE_POPUP_SECS);
        let progress = (popup.elapsed / ROOM_SCORE_POPUP_SECS).clamp(0.0, 1.0);
        if progress >= 1.0 {
            world.despawn(popup.entity);
            super::room_score::credit_damage(world);
            continue;
        }

        let target = super::room_score::anchor(world).unwrap_or(popup.start);
        let eased = smoothstep(progress);
        let up = world
            .get_resource::<CubePose>()
            .map(|pose| pose.rotation.inverse() * Vec3::Y)
            .unwrap_or(Vec3::Y);
        let arc = (progress * core::f32::consts::PI).sin() * ROOM_SCORE_POPUP_LIFT;
        let at = popup.start + (target - popup.start) * eased + up * arc;
        let rotation = face_eye(world, at);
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
            mesh.color = Color::rgba(
                ROOM_SCORE_TEXT_COLOR.r,
                ROOM_SCORE_TEXT_COLOR.g,
                ROOM_SCORE_TEXT_COLOR.b,
                alpha,
            );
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
    super::room_score::reset_pending(world);
}

/// Start the `+1` for one hit point taken off a block.
///
/// This is called by the shared block-hit feedback, so every source of block
/// damage gets the same flight and score credit.
pub(crate) fn spawn_for_damage(world: &mut World, cell: (i32, i32, i32)) {
    if world.get_resource::<ScorePopups>().is_none() {
        world.insert_resource(ScorePopups::new());
    }
    let Some(room) = world
        .get_resource::<super::room_score::RoomScore>()
        .and_then(|score| world.get::<ChildOf>(score.root))
        .map(|parent| parent.0)
    else {
        return;
    };
    let center = cell_center(cell.0, cell.1, cell.2);
    let (offset, rotation) = super::marker::facing(world)
        .map(|facing| facing.place(center, block_size() * 0.5 + ROOM_SCORE_POPUP_LIFT))
        .unwrap_or((
            Vec3::Y * (block_size() * 0.5 + ROOM_SCORE_POPUP_LIFT),
            Quat::IDENTITY,
        ));
    let start = center + offset;
    let (size, tile) = {
        let popups = world.resource::<ScorePopups>();
        (
            Vec2::new(
                ROOM_SCORE_POPUP_HEIGHT * popups.page.aspect(),
                ROOM_SCORE_POPUP_HEIGHT,
            ),
            popups.page.plus_one(),
        )
    };
    let mut mesh = Mesh3D::quad(size, ROOM_SCORE_TEXT_COLOR)
        .textured(tile)
        .blended()
        .single_sided();
    mesh.unlit = true;
    let entity = world
        .spawn((
            mesh,
            Transform {
                translation: start,
                rotation,
                ..Default::default()
            },
            ChildOf(room),
        ))
        .id();
    world.resource_mut::<ScorePopups>().active.push(Popup {
        entity,
        start,
        elapsed: 0.0,
    });
    super::room_score::begin_damage(world);
}

fn face_eye(world: &World, at: Vec3) -> Quat {
    let Some(pose) = world.get_resource::<CubePose>() else {
        return Quat::IDENTITY;
    };
    let eye = world
        .get_resource::<Aim>()
        .map(|aim| aim.head)
        .unwrap_or(pose.to_world(at) + Vec3::Z);
    let out = (eye - pose.to_world(at)).normalize_or(Vec3::NEG_Z);
    pose.rotation.inverse() * face_rotation(Vec3::Y, out)
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn scale_at(progress: f32) -> f32 {
    let peak_at = 0.24;
    if progress < peak_at {
        1.0 + (ROOM_SCORE_POPUP_PEAK - 1.0) * smoothstep(progress / peak_at)
    } else {
        ROOM_SCORE_POPUP_PEAK
            + (ROOM_SCORE_POPUP_END - ROOM_SCORE_POPUP_PEAK)
                * smoothstep((progress - peak_at) / (1.0 - peak_at))
    }
}

#[cfg(test)]
mod tests;
