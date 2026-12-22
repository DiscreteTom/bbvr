//! The desktop preview's framing.
//!
//! PC VR renders the headset through OpenXR's per-eye views while the auxiliary
//! window is drawn by the host renderer through the ordinary scene camera. That
//! camera follows the active runtime's left-eye pose through a fixed PC-preview
//! FOV.

use draclyn::ecs::prelude::{QueryState, With, World};
#[cfg(test)]
use draclyn::XrFrame;
use draclyn::{Camera, Projection, Transform, Vec3, XrOrigin, XrPose, XrRuntime};

use super::components::PreviewCamera;
use super::tuning::{PC_PREVIEW_FOV_Y, TRUSTED_EYE_HEIGHT};

/// Keep the desktop preview camera on the headset's left eye.
///
/// The pose comes from the runtime's first view, which is the left eye in a
/// stereo session. The tracked head remains a separate entity because XR
/// composes both eye offsets from it; moving that anchor to an eye would apply
/// the offset twice in the headset. The preview uses its own fixed 60° FOV
/// instead of copying the headset's wider lens.
pub fn sync(world: &mut World) {
    let preview = world.get_resource::<XrRuntime>().and_then(|runtime| {
        let frame = runtime.frame()?;
        let view = frame.views.first()?;
        Some(PreviewEye {
            pose: runtime.adjusted_pose(frame.head_pose.compose(view.pose)),
            rotation_valid: frame.head_rotation_valid,
            position_valid: frame.head_pose_valid
                && frame.head_pose.translation.y > TRUSTED_EYE_HEIGHT,
        })
    });
    let world_scale = current_world_scale(world);

    let mut cameras = QueryState::<&mut Camera, With<PreviewCamera>>::new(world);
    let mut transforms = QueryState::<&mut Transform, With<PreviewCamera>>::new(world);

    for mut camera in cameras.iter_mut(world) {
        let Projection::Perspective { fov_y: current, .. } = &mut camera.projection else {
            continue;
        };
        if (*current - PC_PREVIEW_FOV_Y).abs() > 1e-5 {
            *current = PC_PREVIEW_FOV_Y;
        }
    }

    let Some(eye) = preview else {
        return;
    };
    if !eye.rotation_valid {
        return;
    }
    for mut transform in transforms.iter_mut(world) {
        transform.rotation = eye.pose.rotation;
        if eye.position_valid {
            transform.translation = eye.pose.translation * world_scale;
        }
        transform.scale = Vec3::ONE;
    }
}

struct PreviewEye {
    pose: XrPose,
    rotation_valid: bool,
    position_valid: bool,
}

fn current_world_scale(world: &mut World) -> f32 {
    let mut origins = QueryState::<&XrOrigin>::new(world);
    origins
        .iter(world)
        .find(|origin| origin.current)
        .map(|origin| origin.world_scale)
        .unwrap_or(1.0)
}

/// The pose of the eye previewed in the window: the runtime's first view
/// (the left eye in stereo) composed onto the tracked head and engine recenter.
#[cfg(test)]
fn preview_eye_pose(frame: &XrFrame, reference: XrPose, world_scale: f32) -> Option<XrPose> {
    let view = frame.views.first()?;
    let eye = reference.compose(frame.head_pose.compose(view.pose));
    Some(XrPose {
        translation: eye.translation * world_scale,
        rotation: eye.rotation,
    })
}

#[cfg(test)]
mod tests;
