use super::*;
use draclyn::ecs::prelude::{QueryState, World};
use draclyn::{App, Quat, Vec3, XrFov, XrFrame, XrPose, XrView};

use crate::game::spawn::spawn_xr_rig;

#[test]
fn the_preview_camera_starts_at_sixty_degrees() {
    let mut app = App::new_frame_loop();
    let (_, head) = spawn_xr_rig(&mut app);
    let mut cameras = QueryState::<&Camera, With<PreviewCamera>>::new(&mut app.world);
    let camera = cameras
        .single(&app.world)
        .expect("the desktop preview camera");

    assert!(
        app.world.get::<Camera>(head).is_none(),
        "the XR head anchor must not also render the host window"
    );
    assert_eq!(
        camera.projection.fov_y(),
        Some(PC_PREVIEW_FOV_Y),
        "the host camera uses the PC-preview FOV rather than the headset's wide lens"
    );
    assert!(
        (camera.projection.fov_y().unwrap_or_default().to_degrees() - 60.0).abs() < 1e-4,
        "the preview FOV is 60 degrees"
    );
}

#[test]
fn the_preview_sync_replaces_the_old_desktop_field_of_view() {
    let mut world = World::new();
    let camera = world.spawn((Camera::default_3d(), PreviewCamera)).id();

    sync(&mut world);

    assert_eq!(
        world
            .get::<Camera>(camera)
            .expect("the preview camera")
            .projection
            .fov_y(),
        Some(PC_PREVIEW_FOV_Y)
    );
}

#[test]
fn the_window_follows_the_left_eye_pose() {
    let head = XrPose {
        translation: Vec3::new(1.0, 1.7, -0.2),
        rotation: Quat::from_rotation_y(0.4),
    };
    let eye_offset = XrPose {
        translation: Vec3::new(0.032, 0.0, 0.0),
        rotation: Quat::IDENTITY,
    };
    let frame = XrFrame {
        views: vec![XrView {
            pose: eye_offset,
            fov: XrFov::default(),
        }],
        head_pose: head,
        head_pose_valid: true,
        head_rotation_valid: true,
        ..XrFrame::default()
    };

    let eye = preview_eye_pose(&frame, XrPose::IDENTITY, 1.0).expect("the preview eye");

    assert!(
        eye.rotation.dot(head.rotation).abs() > 1.0 - 1e-6,
        "the eye keeps the head's orientation"
    );
    assert!(
        (eye.translation - (head.translation + head.rotation * eye_offset.translation)).length()
            < 1e-6,
        "the preview eye is the head pose with the runtime's eye offset: {:?}",
        eye.translation
    );
}

#[test]
fn the_window_eye_pose_uses_the_origin_world_scale() {
    let frame = XrFrame {
        views: vec![XrView {
            pose: XrPose {
                translation: Vec3::new(0.032, 0.0, 0.0),
                rotation: Quat::IDENTITY,
            },
            fov: XrFov::default(),
        }],
        head_pose: XrPose {
            translation: Vec3::new(0.0, 1.7, 0.0),
            rotation: Quat::IDENTITY,
        },
        head_pose_valid: true,
        head_rotation_valid: true,
        ..XrFrame::default()
    };

    let eye = preview_eye_pose(&frame, XrPose::IDENTITY, 2.0).expect("the preview eye");
    assert_eq!(eye.translation, Vec3::new(0.064, 3.4, 0.0));
}
