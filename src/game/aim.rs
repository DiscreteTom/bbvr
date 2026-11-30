//! Where the player is looking, where the gun is, and which face of the cube is
//! the window.
//!
//! The line the shot would follow is worked out here as well: it is the gun's
//! own aim, reflected off the faces it meets inside the cube.
//!
//! The gun pose comes from a tracked controller and the head from the tracked
//! camera. The shot is handed to the simulation in the cube's own space,
//! because that is the only space the rules know about.

use draclyn::ecs::prelude::World;
use draclyn::{Quat, Transform, Vec3, XrHand, XrRuntime, XrTracker};

use crate::game::components::{Aim, CubePose, Game, OffHandMarker, PreferredHand, RigRefs};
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
    super::controller_map::fire_just_pressed(world, hand)
}

/// Recompute [`Aim`], place the gun, and tell the simulation where the muzzle
/// is and which face it is in front of.
pub fn update_aim(world: &mut World) {
    update_off_hand(world);
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let placed = aim_from_headset(world, &refs);
    let Some(Placed {
        muzzle,
        dir,
        head,
        rotation,
    }) = placed
    else {
        // A running session with no controller pose yet: hold fire rather than
        // draw a gun with nothing driving it.
        let mut aim = world.resource_mut::<Aim>();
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
        aim.armed = true;
        aim.head = head;
    }
    if let Some(mut transform) = world.get_mut::<Transform>(refs.gun) {
        transform.translation = muzzle;
        transform.rotation = rotation;
        transform.scale = Vec3::ONE;
    }
    place_gun_art(world);
    set_gun_visible(world, true);
}

/// Put the empty hand's marker on its controller's grip pose. It changes hands
/// with the gun and disappears while that controller has no tracked pose.
pub fn update_off_hand(world: &mut World) {
    let Some(OffHandMarker(marker)) = world.get_resource::<OffHandMarker>().copied() else {
        return;
    };
    let free = other_hand(preferred_hand(world));
    let runtime = world.get_resource::<XrRuntime>();
    let hand_tracked = runtime
        .and_then(|runtime| runtime.frame())
        .is_some_and(|frame| frame.hand(free).is_some());
    let pose = runtime
        .and_then(|runtime| runtime.frame())
        .and_then(|frame| frame.controller_poses.get(&XrTracker::Hand(free)).copied());
    let Some(mut transform) = world.get_mut::<Transform>(marker) else {
        return;
    };
    if hand_tracked {
        transform.scale = Vec3::ZERO;
    } else if let Some(pose) = pose {
        transform.translation = pose.translation;
        transform.rotation = pose.rotation;
        transform.scale = Vec3::ONE;
    } else {
        transform.scale = Vec3::ZERO;
    }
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

fn set_gun_visible(world: &mut World, visible: bool) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    if let Some(mut transform) = world.get_mut::<Transform>(refs.gun) {
        transform.scale = if visible { Vec3::ONE } else { Vec3::ZERO };
    }
}

/// Hang the gun's art off the muzzle, so the barrel runs from it back into the
/// hand holding it.
fn place_gun_art(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    if let Some(mut transform) = world.get_mut::<Transform>(refs.barrel) {
        transform.translation = Vec3::new(0.0, 0.0, BARREL_Z);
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
    use crate::game::components::{Grab, OffHandMarker};
    use crate::game::controller_map::XrActions;
    use crate::game::flow::Run;
    use draclyn::{
        XrControllerInput, XrFrame, XrHandJointPose, XrHandPose, XrPose, XrSessionState,
    };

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
        world.insert_resource(XrActions::default());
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
        world.insert_resource(XrActions::default());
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
        world.insert_resource(XrActions::default());
        world.insert_resource(triggering(XrHand::Left));

        assert!(!take_gun(&mut world));
        assert_eq!(
            preferred_hand(&world),
            XrHand::Right,
            "the menu keeps the trigger for itself"
        );
    }

    /// The line is the whole prediction: it is drawn out to the tuning's own
    /// reach, bending off the container's faces on the way.
    #[test]
    fn the_line_runs_out_to_its_own_reach_and_bends_with_the_container() {
        let sim = Sim::new(1);
        let aim = Aim {
            local_muzzle: Vec3::new(0.0, 0.0, -1.5),
            local_dir: Vec3::Z,
            ..Default::default()
        };

        let drawn = path(&sim, &aim);

        assert!(
            drawn.len() > 2,
            "the line bends off the container: {drawn:?}"
        );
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

    #[test]
    fn the_off_hand_marker_tracks_the_hand_without_the_gun() {
        let mut world = World::new();
        let marker = world
            .spawn(Transform {
                scale: Vec3::ZERO,
                ..Default::default()
            })
            .id();
        world.insert_resource(OffHandMarker(marker));
        world.insert_resource(PreferredHand(XrHand::Right));

        let right = XrPose {
            translation: Vec3::new(0.4, 1.1, -0.2),
            rotation: Quat::from_rotation_y(0.3),
        };
        let left = XrPose {
            translation: Vec3::new(-0.4, 1.2, -0.3),
            rotation: Quat::from_rotation_y(-0.6),
        };
        let mut frame = XrFrame::default();
        frame
            .controller_poses
            .insert(XrTracker::Hand(XrHand::Right), right);
        frame
            .controller_poses
            .insert(XrTracker::Hand(XrHand::Left), left);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        world.insert_resource(runtime);

        update_off_hand(&mut world);
        let placed = *world.get::<Transform>(marker).expect("the marker");
        assert_eq!(placed.translation, left.translation);
        assert_eq!(placed.rotation, left.rotation);
        assert_eq!(placed.scale, Vec3::ONE);

        world.resource_mut::<PreferredHand>().0 = XrHand::Left;
        update_off_hand(&mut world);
        let placed = *world.get::<Transform>(marker).expect("the marker");
        assert_eq!(placed.translation, right.translation);
        assert_eq!(
            placed.rotation, right.rotation,
            "the marker moves with the gun to the other hand"
        );

        let mut frame = XrFrame::default();
        frame.hands[1] = Some(XrHandPose::from_joints([XrHandJointPose::default(); 26]));
        world.get_resource_mut::<XrRuntime>().unwrap().frame = Some(frame);
        update_off_hand(&mut world);
        assert_eq!(
            world.get::<Transform>(marker).expect("the marker").scale,
            Vec3::ZERO,
            "a tracked virtual hand replaces the marker cube"
        );

        world
            .get_resource_mut::<XrRuntime>()
            .expect("the runtime")
            .frame = Some(XrFrame::default());
        update_off_hand(&mut world);
        assert_eq!(
            world.get::<Transform>(marker).expect("the marker").scale,
            Vec3::ZERO,
            "an untracked hand hides its position cue"
        );
    }
}
