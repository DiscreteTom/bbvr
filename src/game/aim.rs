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

use crate::game::components::{Aim, CubePose, DesktopRig, Game, PreferredHand, RigRefs};
use crate::game::tuning::*;
use crate::sim::tuning::AIM_LINE_REFLECTIONS;
use crate::sim::{trace, Face, Sim};

/// The line the shot would follow: through the window, then reflected off the
/// closed faces, up to the tuning value's number of bounces, stopping at the
/// first block.
///
/// A device does not stop the line, exactly as it does not stop a ball: the shot
/// passes through it, so the line does too and carries on to the first thing
/// that will actually turn the ball around.
pub fn path(sim: &Sim, aim: &Aim) -> Vec<Vec3> {
    trace::trace(
        &sim.field,
        sim.window,
        aim.local_muzzle,
        aim.local_dir,
        AIM_LINE_LEN,
        AIM_LINE_REFLECTIONS,
    )
    .points
}

/// The first block the current aim ray reaches, or `None` when it reaches none.
pub fn target(sim: &Sim, aim: &Aim) -> Option<((i32, i32, i32), f32, crate::sim::Entry)> {
    trace::trace(
        &sim.field,
        sim.window,
        aim.local_muzzle,
        aim.local_dir,
        AIM_LINE_LEN,
        AIM_LINE_REFLECTIONS,
    )
    .hit
}

/// The hand the player keeps the gun in, which is the right one until they say
/// otherwise.
///
/// Only the other hand's trigger changes it. Taking hold of the cube with this
/// hand, or with the other one, leaves the gun where it is: a squeeze moves the
/// cube and nothing else.
pub fn preferred_hand(world: &World) -> XrHand {
    world
        .get_resource::<PreferredHand>()
        .map(|hand| hand.0)
        .unwrap_or(XrHand::Right)
}

/// The hand that is not `hand`.
pub fn other_hand(hand: XrHand) -> XrHand {
    match hand {
        XrHand::Left => XrHand::Right,
        XrHand::Right => XrHand::Left,
    }
}

/// Take the gun in the other hand when that hand's trigger goes down.
///
/// Returns whether this frame's pull took the gun. The pull that takes it is
/// only a handover: it does not also fire, so the next pull from the newly
/// holding hand is the shot. A held hand's trigger is left for
/// [`super::input::update_fire`], and a trigger outside a live run belongs to
/// the interface instead.
pub fn take_gun(world: &mut World) -> bool {
    if !super::flow::playing(world) {
        return false;
    }
    let held = preferred_hand(world);
    // If both triggers arrive together, the gun already in hand keeps its shot
    // rather than yielding to the empty hand.
    if hand_trigger_just_pressed(world, held) {
        return false;
    }
    let free = other_hand(held);
    if !hand_trigger_just_pressed(world, free) {
        return false;
    }
    world.insert_resource(PreferredHand(free));
    log::debug!("the gun is taken in the {free:?} hand");
    true
}

/// Whether `hand` crossed the trigger press threshold this frame.
///
/// This is the one place the game reads a controller trigger edge, shared by
/// taking the gun and firing it.
pub(crate) fn hand_trigger_just_pressed(world: &World, hand: XrHand) -> bool {
    world.get_resource::<XrRuntime>().is_some_and(|runtime| {
        runtime.is_running() && runtime.trigger_just_pressed(&XrTracker::Hand(hand))
    })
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
    place_gun_art(world, !tracked, preferred_hand(world));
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
    let hand = preferred_hand(world);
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
/// of a wall in front of the eye, on the side of the hand the gun is in.
fn place_gun_art(world: &mut World, desktop: bool, hand: XrHand) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let offset = gun_art_offset(desktop, hand);
    if let Some(mut transform) = world.get_mut::<Transform>(refs.barrel) {
        transform.translation = offset + Vec3::new(0.0, 0.0, BARREL_Z);
    }
}

/// Where the gun's art sits relative to the muzzle: on the muzzle's own axis
/// when a headset is driving the view, and down and out to the side the gun is
/// held on when the desktop stand-in is.
fn gun_art_offset(desktop: bool, hand: XrHand) -> Vec3 {
    if !desktop {
        return Vec3::ZERO;
    }
    let side = match hand {
        XrHand::Right => 1.0,
        XrHand::Left => -1.0,
    };
    // Only the side of the hand changes: the art still hangs below the muzzle.
    DESKTOP_GUN_OFFSET * Vec3::new(side, 1.0, 1.0)
}

/// Which face of the cube a shot from this muzzle would enter through, in the
/// cube's own space, or `None` when it would miss the cube.
pub fn aimed_face(local_muzzle: Vec3, local_dir: Vec3) -> Option<Face> {
    Face::entered_by(local_muzzle, local_dir).map(|(face, _)| face)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::Grab;
    use crate::game::flow::Run;
    use draclyn::{XrControllerInput, XrFrame, XrSessionState};

    /// A frame in which `hand` pulled its trigger.
    fn triggering(hand: XrHand) -> XrRuntime {
        let mut input = XrControllerInput::default();
        input.trigger = 1.0;
        let mut frame = XrFrame::default();
        frame.controller_input.insert(XrTracker::Hand(hand), input);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        runtime
    }

    /// Taking hold of the cube does not change which hand the gun is in: the
    /// squeeze moves the cube, and only the empty hand's trigger moves the gun.
    #[test]
    fn taking_hold_of_the_cube_leaves_the_gun_in_its_hand() {
        let mut world = World::new();
        world.insert_resource(PreferredHand(XrHand::Left));
        world.insert_resource(CubePose::default());
        let grabbed_by = |hand| Grab {
            hand,
            offset_translation: Vec3::ZERO,
        };

        assert_eq!(preferred_hand(&world), XrHand::Left);

        world.resource_mut::<CubePose>().grab = Some(grabbed_by(XrHand::Left));
        assert_eq!(
            preferred_hand(&world),
            XrHand::Left,
            "the gun's own hand taking the cube does not hand the gun over"
        );

        world.resource_mut::<CubePose>().grab = Some(grabbed_by(XrHand::Right));
        assert_eq!(
            preferred_hand(&world),
            XrHand::Left,
            "and the other hand taking it changes nothing either"
        );
    }

    /// The empty hand's trigger takes the gun. Once it has the gun, that same
    /// trigger is a shot rather than another handover.
    #[test]
    fn the_empty_hands_trigger_takes_the_gun() {
        let mut world = World::new();
        world.insert_resource(Run::Playing);
        world.insert_resource(PreferredHand::default());
        world.insert_resource(triggering(XrHand::Left));

        assert!(take_gun(&mut world), "the empty hand's pull takes the gun");
        assert_eq!(
            preferred_hand(&world),
            XrHand::Left,
            "the left hand is now holding it"
        );
        assert!(
            !take_gun(&mut world),
            "the held hand's trigger is left for firing, not another handover"
        );
    }

    /// A held hand's trigger does not move the gun to its other hand.
    #[test]
    fn the_held_hands_trigger_leaves_the_gun_there() {
        let mut world = World::new();
        world.insert_resource(Run::Playing);
        world.insert_resource(PreferredHand::default());
        world.insert_resource(triggering(XrHand::Right));

        assert!(!take_gun(&mut world));
        assert_eq!(preferred_hand(&world), XrHand::Right);
    }

    /// A trigger over a menu is the menu's click. It does not take the gun while
    /// the run is not being played.
    #[test]
    fn a_menu_trigger_does_not_take_the_gun() {
        let mut world = World::new();
        world.insert_resource(PreferredHand::default());
        world.insert_resource(triggering(XrHand::Left));

        assert!(!take_gun(&mut world));
        assert_eq!(
            preferred_hand(&world),
            XrHand::Right,
            "the menu keeps the trigger for itself"
        );
    }

    /// The desktop stand-in's gun hangs off the hand the gun is in, so the art
    /// follows the swap; in a headset the art is on the muzzle's own axis,
    /// because there the hand is really under it.
    #[test]
    fn the_gun_art_hangs_off_the_hand_the_gun_is_in() {
        let left = gun_art_offset(true, XrHand::Left);
        let right = gun_art_offset(true, XrHand::Right);

        assert!(left.x < 0.0 && right.x > 0.0, "{left:?} {right:?}");
        assert!(left.y < 0.0 && right.y < 0.0, "both hang below the muzzle");
        assert!(
            (gun_art_offset(false, XrHand::Left) - Vec3::ZERO).length() < 1e-6,
            "a headset puts the art on the muzzle, wherever the muzzle is"
        );
    }

    /// The line is the whole prediction: it is drawn out to the tuning's own
    /// reach, bending off the room's faces on the way.
    #[test]
    fn the_line_runs_out_to_its_own_reach_and_bends_with_the_room() {
        let sim = Sim::new(1);
        let aim = Aim {
            local_muzzle: Vec3::new(0.0, 0.0, -1.5),
            local_dir: Vec3::Z,
            ..Default::default()
        };

        let drawn = path(&sim, &aim);

        assert!(drawn.len() > 2, "the line bends off the room: {drawn:?}");
        let travelled: f32 = drawn.windows(2).map(|run| run[0].distance(run[1])).sum();
        assert!(
            (AIM_LINE_LEN * 0.9..=AIM_LINE_LEN * 1.1).contains(&travelled),
            "the line is drawn out to its own reach, not {travelled} of {AIM_LINE_LEN}"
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
