//! Where the player is looking and what the gun is pointing at.
//!
//! One system covers both platforms. With a headset running, the aim pose comes
//! from the right controller and the head position from the tracked camera; with
//! no session, a mouse-and-keyboard stand-in drives the same values, so the
//! whole game is playable in the desktop preview window.

use draclyn::ecs::prelude::World;
use draclyn::{InputState, KeyCode, MouseButton, Quat, Transform, Vec3, XrHand, XrRuntime, XrTracker};

use crate::game::components::{Aim, DesktopRig, RigRefs};
use crate::game::tuning::*;

/// Half-width of the launch zone square, in meters.
const ZONE_HALF: f32 = 0.6;

/// Recompute [`Aim`] and place the gun for this frame.
pub fn update_aim(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.state.is_running())
        .unwrap_or(false);

    if tracked {
        if aim_from_headset(world, refs) {
            return;
        }
        // A running session with no controller pose yet: hold fire rather than
        // falling back to the mouse, which would be a phantom gun.
        let mut aim = world.resource_mut::<Aim>();
        aim.tracked = true;
        aim.in_zone = false;
        set_gun_visible(world, false);
        return;
    }

    aim_from_desktop(world, refs);
}

/// Read the aiming controller's pose. Returns `false` when there is nothing to
/// aim with yet.
///
/// Either hand may aim: a left-handed player who only uses the left controller
/// gets exactly the same game.
fn aim_from_headset(world: &mut World, refs: RigRefs) -> bool {
    let (right, left) = {
        let Some(frame) = world
            .get_resource::<XrRuntime>()
            .and_then(|runtime| runtime.frame())
        else {
            return false;
        };
        (
            frame
                .controller_aim
                .get(&XrTracker::Hand(XrHand::Right))
                .copied(),
            frame
                .controller_aim
                .get(&XrTracker::Hand(XrHand::Left))
                .copied(),
        )
    };
    let pose = match pick_hand(right.is_some(), left.is_some()) {
        Some(XrHand::Left) => left,
        Some(_) => right,
        None => None,
    };

    let origin = world
        .get::<Transform>(refs.origin)
        .copied()
        .unwrap_or_default();
    let head = world
        .get::<Transform>(refs.camera)
        .copied()
        .unwrap_or_default();

    let (gun_pos, gun_rot) = match pose {
        Some(pose) => (
            origin.translation + origin.rotation * pose.translation,
            origin.rotation * pose.rotation,
        ),
        // No hand pose yet: hold fire rather than inventing a gun.
        None => return false,
    };
    let dir = (gun_rot * Vec3::NEG_Z).normalize_or_zero();
    let head_pos = origin.translation + origin.rotation * head.translation;

    {
        let mut aim = world.resource_mut::<Aim>();
        aim.tracked = true;
        aim.dir = dir;
        aim.muzzle = gun_pos + dir * MUZZLE_OFFSET;
        aim.in_zone = in_launch_zone(head_pos);
        aim.head = head_pos;
    }
    if let Some(mut transform) = world.get_mut::<Transform>(refs.gun) {
        transform.translation = gun_pos;
        transform.rotation = gun_rot;
        transform.scale = Vec3::ONE;
    }
    place_gun_art(world, false);
    set_gun_visible(world, true);
    true
}

/// Which controller aims: the right hand by preference, then the left.
///
/// The two are equal in every other way, so this is only about which one the
/// player is holding the gun in.
fn pick_hand(right: bool, left: bool) -> Option<XrHand> {
    if right {
        Some(XrHand::Right)
    } else if left {
        Some(XrHand::Left)
    } else {
        None
    }
}

/// Drive the stand-in head and hand from the mouse and keyboard.
fn aim_from_desktop(world: &mut World, refs: RigRefs) {
    // Read the raw input first: holding an `InputState` borrow blocks the
    // mutable borrow of the rig below.
    let (motion, looking, keys) = match world.get_resource::<InputState>() {
        Some(input) => (
            input.mouse_motion.delta,
            input.mouse_buttons.pressed(MouseButton::Right),
            (
                input.keyboard.pressed(KeyCode::KeyW),
                input.keyboard.pressed(KeyCode::KeyS),
                input.keyboard.pressed(KeyCode::KeyA),
                input.keyboard.pressed(KeyCode::KeyD),
            ),
        ),
        None => (draclyn::Vec2::ZERO, false, (false, false, false, false)),
    };

    let dt = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.delta_secs)
        .unwrap_or(0.0);

    let (yaw, pitch, pos) = {
        let mut rig = world.resource_mut::<DesktopRig>();
        if looking {
            rig.yaw -= motion.x * MOUSE_SENS;
            rig.pitch = (rig.pitch - motion.y * MOUSE_SENS).clamp(-1.35, 1.35);
        }
        if dt > 0.0 {
            let forward = Vec3::new(-rig.yaw.sin(), 0.0, -rig.yaw.cos());
            let right = Vec3::new(rig.yaw.cos(), 0.0, -rig.yaw.sin());
            let mut step = Vec3::ZERO;
            if keys.0 {
                step += forward;
            }
            if keys.1 {
                step -= forward;
            }
            if keys.3 {
                step += right;
            }
            if keys.2 {
                step -= right;
            }
            if step != Vec3::ZERO {
                rig.pos += step.normalize() * WALK_SPEED * dt;
            }
            rig.pos.x = rig.pos.x.clamp(-ZONE_HALF - 1.0, ZONE_HALF + 1.0);
            rig.pos.z = rig.pos.z.clamp(-2.2, 0.9);
            rig.pos.y = EYE_HEIGHT;
        }
        (rig.yaw, rig.pitch, rig.pos)
    };

    let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
    let dir = (rotation * Vec3::NEG_Z).normalize_or_zero();
    let muzzle = pos + dir * MUZZLE_OFFSET;

    if let Some(mut transform) = world.get_mut::<Transform>(refs.camera) {
        transform.translation = pos;
        transform.rotation = rotation;
    }
    if let Some(mut transform) = world.get_mut::<Transform>(refs.gun) {
        transform.translation = muzzle;
        transform.rotation = rotation;
        transform.scale = Vec3::ONE;
    }
    place_gun_art(world, true);
    {
        let mut aim = world.resource_mut::<Aim>();
        aim.tracked = false;
        aim.dir = dir;
        aim.muzzle = muzzle;
        aim.in_zone = in_launch_zone(pos);
        aim.head = pos;
    }
    set_gun_visible(world, true);
}

/// The gun only exists inside the launch zone, so leaving it is the whole
/// firing restriction.
fn in_launch_zone(pos: Vec3) -> bool {
    pos.x.abs() <= ZONE_HALF && (-ZONE_HALF..=ZONE_HALF).contains(&pos.z)
}

fn set_gun_visible(world: &mut World, visible: bool) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    if let Some(mut transform) = world.get_mut::<Transform>(refs.gun) {
        transform.scale = if visible { Vec3::ONE } else { Vec3::ZERO };
    }
}

/// Sit the gun's art under the muzzle. In VR the barrel is at the muzzle, in the
/// desktop stand-in it moves down and to the right so it reads as a held weapon
/// instead of a wall in front of the eye.
fn place_gun_art(world: &mut World, desktop: bool) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let offset = if desktop {
        DESKTOP_GUN_OFFSET
    } else {
        Vec3::ZERO
    };
    if let Some(mut transform) = world.get_mut::<Transform>(refs.barrel) {
        transform.translation = offset + Vec3::new(0.0, 0.0, -BARREL_LEN * 0.5);
    }
}
