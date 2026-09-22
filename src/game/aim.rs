//! Where the player is looking, where the gun is, and which face of the cube is
//! the window.
//!
//! The line the shot would follow is worked out here as well: it is the gun's
//! own aim, reflected off the faces it meets inside the cube.
//!
//! One system covers both platforms. With a headset running, the gun pose comes
//! from a controller and the head from the tracked camera; with no session, a
//! mouse-and-keyboard stand-in drives the same values. Either way the shot is
//! handed to the simulation in the cube's own space, because that is the only
//! space the rules know about.

use draclyn::ecs::prelude::World;
use draclyn::{
    InputState, KeyCode, MouseButton, Quat, Transform, Vec3, XrHand, XrRuntime, XrTracker,
};

use crate::game::components::{Aim, CubePose, DesktopRig, Game, RigRefs};
use crate::game::tuning::*;
use crate::sim::tuning::AIM_LINE_REFLECTIONS;
use crate::sim::{trace, Face, Options, Sim};

/// The line the shot would follow: through the window, then reflected off the
/// closed faces, up to the tuning value's number of bounces, stopping at the
/// first block.
///
/// A device does not stop the line, exactly as it does not stop a ball: the shot
/// passes through it, so the line does too and carries on to the first thing
/// that will actually turn the ball around.
///
/// The player's own settings decide how much of that is shown: the default is
/// the whole reflected line, and the short ray stops at a fixed distance with no
/// reflections at all.
pub fn path(sim: &Sim, aim: &Aim, options: &Options) -> Vec<Vec3> {
    let (reach, reflections) =
        options
            .aim_line
            .reach(AIM_LINE_LEN, SHORT_RAY_LEN, AIM_LINE_REFLECTIONS);
    trace::trace(
        &sim.field,
        sim.window,
        aim.local_muzzle,
        aim.local_dir,
        reach,
        reflections,
    )
    .points
}

/// Which hand is holding the gun: the right one, unless it is busy holding the
/// cube.
pub fn gun_hand(world: &World) -> XrHand {
    let held = world
        .get_resource::<CubePose>()
        .and_then(|pose| pose.grab)
        .map(|grab| grab.hand);
    match held {
        Some(XrHand::Right) => XrHand::Left,
        _ => XrHand::Right,
    }
}

/// Recompute [`Aim`], place the gun, and tell the simulation where the muzzle
/// is and which face it is in front of.
pub fn update_aim(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);

    let placed = if tracked {
        aim_from_headset(world, &refs)
    } else {
        aim_from_desktop(world, &refs)
    };
    let Some(Placed {
        muzzle,
        dir,
        head,
        rotation,
    }) = placed
    else {
        // A running session with no controller pose yet: hold fire rather than
        // falling back to the mouse, which would be a phantom gun.
        let mut aim = world.resource_mut::<Aim>();
        aim.tracked = tracked;
        aim.armed = false;
        set_gun_visible(world, false);
        return;
    };

    // The simulation only ever thinks in the cube's own space, so the shot is
    // turned into that space here — once, at the boundary.
    let (local_muzzle, local_dir) = {
        let pose = world.resource::<CubePose>();
        (pose.to_local(muzzle), pose.rotation.inverse() * dir)
    };
    {
        let mut game = world.resource_mut::<Game>();
        game.0.track(local_muzzle, local_dir);
    }
    {
        let mut aim = world.resource_mut::<Aim>();
        aim.muzzle = muzzle;
        aim.dir = dir;
        aim.local_muzzle = local_muzzle;
        aim.local_dir = local_dir;
        aim.tracked = tracked;
        aim.armed = true;
        aim.head = head;
    }
    if let Some(mut transform) = world.get_mut::<Transform>(refs.gun) {
        transform.translation = muzzle;
        transform.rotation = rotation;
        transform.scale = Vec3::ONE;
    }
    place_gun_art(world, !tracked);
    set_gun_visible(world, true);
}

/// Where a shot comes from, once the aiming hand has been read.
struct Placed {
    /// The point the ball leaves from.
    muzzle: Vec3,
    /// The direction it goes, which is the gun's own -Z.
    dir: Vec3,
    /// Where the player's head is.
    head: Vec3,
    /// The rotation the gun's art wears.
    rotation: Quat,
}

/// The muzzle, direction and gun rotation an aiming hand at `rotation` gives.
///
/// The gun wears the hand's **whole** rotation, not one rebuilt from the aim
/// direction: a rotation built from a direction alone has no roll in it, so the
/// gun would stay upright however far the player turned their wrist.
fn gun_from_hand(pos: Vec3, rotation: Quat) -> (Vec3, Vec3, Quat) {
    let dir = (rotation * Vec3::NEG_Z).normalize_or_zero();
    (pos + dir * MUZZLE_OFFSET, dir, rotation)
}

/// Read the aiming controller's pose. `None` when there is nothing to aim with
/// yet.
fn aim_from_headset(world: &World, refs: &RigRefs) -> Option<Placed> {
    let hand = gun_hand(world);
    let frame = world
        .get_resource::<XrRuntime>()
        .and_then(|runtime| runtime.frame())?;
    let pose = *frame.controller_aim.get(&XrTracker::Hand(hand))?;
    let (muzzle, dir, rotation) = gun_from_hand(pose.translation, pose.rotation);
    let head = if frame.head_pose_valid {
        frame.head_pose.translation
    } else {
        world
            .get::<Transform>(refs.camera)
            .map(|transform| transform.translation)
            .unwrap_or(Vec3::new(0.0, EYE_HEIGHT, 0.0))
    };
    Some(Placed {
        muzzle,
        dir,
        head,
        rotation,
    })
}

/// Drive the stand-in head and hand from the mouse and keyboard.
fn aim_from_desktop(world: &mut World, refs: &RigRefs) -> Option<Placed> {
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
            rig.pos.x = rig.pos.x.clamp(-DESKTOP_REACH, DESKTOP_REACH);
            rig.pos.z = rig.pos.z.clamp(-DESKTOP_REACH, DESKTOP_REACH);
            rig.pos.y = EYE_HEIGHT;
        }
        (rig.yaw, rig.pitch, rig.pos)
    };

    let rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
    let (muzzle, dir, rotation) = gun_from_hand(pos, rotation);

    if let Some(mut transform) = world.get_mut::<Transform>(refs.camera) {
        transform.translation = pos;
        transform.rotation = rotation;
    }
    Some(Placed {
        muzzle,
        dir,
        head: pos,
        rotation,
    })
}

fn set_gun_visible(world: &mut World, visible: bool) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    if let Some(mut transform) = world.get_mut::<Transform>(refs.gun) {
        transform.scale = if visible { Vec3::ONE } else { Vec3::ZERO };
    }
}

/// Hang the gun's art off the muzzle, so the barrel runs from it back into the
/// hand holding it. In VR the art sits on the muzzle's own axis; in the desktop
/// stand-in it moves down and to the right so it reads as a held weapon instead
/// of a wall in front of the eye.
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
        transform.translation = offset + Vec3::new(0.0, 0.0, BARREL_Z);
    }
}

/// Which face of the cube a shot from this muzzle would enter through, in the
/// cube's own space, or `None` when it would miss the cube.
pub fn aimed_face(local_muzzle: Vec3, local_dir: Vec3) -> Option<Face> {
    Face::entered_by(local_muzzle, local_dir).map(|(face, _)| face)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_short_ray_stops_at_its_own_length_and_never_reflects() {
        let sim = Sim::new(1);
        let aim = Aim {
            local_muzzle: Vec3::new(0.0, 0.0, -1.5),
            local_dir: Vec3::Z,
            ..Default::default()
        };
        let options = Options {
            aim_line: crate::sim::options::AimLine::Short,
            ..Default::default()
        };

        let drawn = path(&sim, &aim, &options);

        assert_eq!(drawn.len(), 2, "a straight run, with no bends: {drawn:?}");
        let travelled = drawn[0].distance(drawn[1]);
        assert!(
            (travelled - SHORT_RAY_LEN).abs() < 1e-3,
            "and it stops at the short ray's own length, not at {travelled}"
        );
    }

    #[test]
    fn the_gun_rolls_with_the_hand_that_holds_it() {
        // A hand that is aimed and turned over on its own axis.
        let hand = Quat::from_rotation_z(0.9) * Quat::from_rotation_y(0.4);

        let (muzzle, dir, rotation) = gun_from_hand(Vec3::ZERO, hand);

        assert!(
            (muzzle - dir * MUZZLE_OFFSET).length() < 1e-4,
            "the muzzle is MUZZLE_OFFSET along the way the gun points"
        );
        assert!(
            (rotation * Vec3::NEG_Z - dir).length() < 1e-4,
            "the gun points where the hand points"
        );

        // The roll is what a rotation built from the direction alone loses: it
        // would hold the gun upright however far the wrist was turned.
        let from_direction = Quat::from_rotation_arc(Vec3::NEG_Z, dir);
        let up = (rotation * Vec3::Y).dot(from_direction * Vec3::Y);
        assert!(
            up < 0.99,
            "the gun carries the hand's roll, not only its direction: up dot {up}"
        );
    }
}
