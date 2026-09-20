//! World panels and the pointer that drives them.
//!
//! The game's menus are panels standing in the room rather than screen
//! overlays, because a panel in the world is something a headset can point at:
//! the XR module turns each controller's aim ray into a UI pointer. The desktop
//! preview has no controllers, so the same aim ray is reported here as a
//! pointer by hand — every panel behaves identically in the preview window and
//! in the headset, and the gun's own aim line is the cursor.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{InputState, MouseButton, Transform, UiPointer, UiPointerId, UiPointers, Vec2, Vec3};

use crate::game::components::Aim;

/// A panel's layout canvas, in logical pixels, and the size it is drawn at.
pub const CANVAS: Vec2 = Vec2::new(1600.0, 900.0);
pub const METERS: Vec2 = Vec2::new(1.6, 0.9);
/// Where a panel is summoned, in meters in front of the player.
pub const DISTANCE: f32 = 1.40;
pub const HEIGHT: f32 = -0.10;
/// The pointer id the desktop preview reports. `MOUSE` is reserved by the
/// engine for the screen-space cursor, which cannot reach a world panel.
const PANEL_POINTER: UiPointerId = UiPointerId(UiPointerId::FIRST_DEVICE);

/// On the desktop, report the gun's aim ray as a pointer into `root`.
///
/// In a headset the engine does this for each controller; doing it by hand here
/// is what makes every panel usable in the preview window, and it keeps one
/// menu working the same way on both.
pub fn report_desktop_pointer(world: &mut World, root: Entity) {
    if world.resource::<Aim>().tracked {
        return;
    }
    let (muzzle, dir) = {
        let aim = world.resource::<Aim>();
        (aim.muzzle, aim.dir)
    };
    let Some(panel) = world.get::<Transform>(root).copied() else {
        return;
    };
    let hit = hit(panel, muzzle, dir);
    let (pressed, just_pressed, just_released) = match world.get_resource::<InputState>() {
        Some(input) => (
            input.mouse_buttons.pressed(MouseButton::Left),
            input.mouse_buttons.just_pressed(MouseButton::Left),
            input.mouse_buttons.just_released(MouseButton::Left),
        ),
        None => (false, false, false),
    };

    let mut pointers = world.resource_mut::<UiPointers>();
    pointers.clear();
    let Some(local) = hit else {
        return;
    };
    let u = (local.x / METERS.x + 0.5).clamp(0.0, 1.0);
    let v = (0.5 - local.y / METERS.y).clamp(0.0, 1.0);
    pointers.report(UiPointer {
        id: PANEL_POINTER,
        space: Some(root),
        position: Vec2::new(u * CANVAS.x, v * CANVAS.y),
        pressed,
        just_pressed,
        just_released,
    });
}

/// Where the ray meets the panel, in the panel's local meters, or `None`.
fn hit(panel: Transform, origin: Vec3, dir: Vec3) -> Option<Vec3> {
    let normal = panel.rotation * Vec3::Z;
    let denom = dir.dot(normal);
    if denom.abs() < 1e-5 {
        return None;
    }
    let t = (panel.translation - origin).dot(normal) / denom;
    if t <= 0.0 {
        return None;
    }
    let local = panel.rotation.inverse() * (origin + dir * t - panel.translation);
    if local.x.abs() <= METERS.x * 0.5 && local.y.abs() <= METERS.y * 0.5 {
        Some(local)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::Quat;

    fn panel_at(translation: Vec3, rotation: Quat) -> Transform {
        Transform {
            translation,
            rotation,
            ..Default::default()
        }
    }

    #[test]
    fn a_ray_straight_at_the_panel_lands_in_the_middle() {
        let panel = panel_at(Vec3::new(0.0, 1.5, -1.4), Quat::IDENTITY);
        assert_eq!(
            hit(panel, Vec3::new(0.0, 1.5, 0.0), Vec3::NEG_Z),
            Some(Vec3::ZERO)
        );
    }

    #[test]
    fn a_ray_past_the_edge_misses() {
        let panel = panel_at(Vec3::new(0.0, 1.5, -1.4), Quat::IDENTITY);
        assert_eq!(
            hit(panel, Vec3::new(2.0, 1.5, 0.0), Vec3::NEG_Z),
            None,
            "the ray passes to the side of the panel"
        );
    }

    #[test]
    fn a_ray_behind_the_panel_does_not_hit_the_back() {
        let panel = panel_at(Vec3::new(0.0, 1.5, -1.4), Quat::IDENTITY);
        assert_eq!(hit(panel, Vec3::new(0.0, 1.5, -2.0), Vec3::NEG_Z), None);
    }
}
