//! Where the cube container is, and how the frame places the player's rig around it.
//!
//! The simulation never knows this module exists: it thinks in the cube's own
//! axis-aligned space. Everything here is about where that space is in the play
//! space — the "play with the cube" half of the game's core loop. How the player
//! *works* the container, with a squeeze or a thumbstick, is [`super::hold`]; this
//! module keeps the container's own place, turns and recentres it.

use draclyn::ecs::prelude::World;
use draclyn::{Quat, RenderEnvironment, Transform, Vec3, XrRuntime};

use super::components::{CubePose, RigRefs};
use super::hold;
use super::tuning::*;

/// Where the player's head is, in the play space, and which way it is turned:
/// what a recentre puts the container in front of.
///
/// The runtime's own head pose while it is reporting one, and the place the
/// engine has put the camera when it is not — the camera is the rig's child, so
/// its own transform is the head's pose in the play space, and it is there from
/// the first frame.
pub(crate) fn head_pose(world: &World) -> Option<HeadPose> {
    if let Some(frame) = world
        .get_resource::<XrRuntime>()
        .and_then(|runtime| runtime.frame())
    {
        if frame.head_pose_valid {
            return Some(HeadPose {
                translation: frame.head_pose.translation,
                rotation: frame.head_pose.rotation,
            });
        }
    }
    let camera = world.get_resource::<RigRefs>()?.camera;
    let transform = world.get::<Transform>(camera)?;
    Some(HeadPose {
        translation: transform.translation,
        rotation: transform.rotation,
    })
}

/// Where the player's head is and which way it is turned, in the play space.
pub(crate) struct HeadPose {
    pub(crate) translation: Vec3,
    pub(crate) rotation: Quat,
}

/// How far a rotation has been turned about the vertical, with its pitch and
/// roll dropped, so the container lands the right way up whatever the head is doing.
pub(crate) fn yaw_of(rotation: Quat) -> f32 {
    let forward = rotation * Vec3::NEG_Z;
    f32::atan2(-forward.x, -forward.z)
}

/// Put the container back in front of the player, wherever it had got to.
///
/// The container goes in front of the player's own head, not back to the play
/// space's own origin. A headset recentre — the system button's long press —
/// resets the play space's *base*, and the player is left wherever they happen
/// to be standing in it: a container put back at the origin would be behind them or
/// off to one side. The container is placed in the head's own frame instead — out in
/// front of the eye, below the eye line, and turned to meet the player the way
/// it meets one standing at the origin. With no head to read it lands on its
/// plain home.
///
/// A headset recentre lands here (see [`super::recenter`]): it means "I have
/// lost the container, put it back where I can reach it".
fn recentre(pose: &mut CubePose, head: Option<HeadPose>) {
    let Some(head) = head else {
        pose.translation = pose.home;
        pose.rotation = CubePose::default().rotation;
        return;
    };
    let facing = Quat::from_rotation_y(yaw_of(head.rotation));
    pose.translation = head.translation + facing * CUBE_HOME_OFFSET;
    pose.rotation = facing * CubePose::default().rotation;
}

/// Put the container back in front of the player after the play space moved, unless
/// a hand is holding it: a held container walks with the hand and never moved.
pub(crate) fn recentre_container(world: &mut World) {
    if world.resource::<CubePose>().grab.is_some() {
        return;
    }
    place_back(world);
}

/// Let go of the container without moving its play-space frame.
///
/// Entering a run from the menu clears any stale grab state, but the container's
/// position and rotation are left where the player had them. The play-space rig
/// therefore does not jump when the mode changes.
pub(crate) fn release_container(world: &mut World) {
    if let Some(mut pose) = world.get_resource_mut::<CubePose>() {
        pose.grab = None;
    }
}

/// Put the container back in front of the player for an interface handover,
/// letting go of whatever is holding it.
pub(crate) fn reset_container(world: &mut World) {
    if world.get_resource::<CubePose>().is_none() {
        return;
    }
    release_container(world);
    place_back(world);
}

/// Put the container in front of the player's own head, and leave the rig wearing its
/// new pose.
fn place_back(world: &mut World) {
    let head = head_pose(world);
    let old_rig = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<Transform>(refs.origin).copied());
    recentre(&mut world.resource_mut::<CubePose>(), head);
    // The container jumped, so the rig it wears has to jump with it in the *same*
    // frame. Anything that goes back in front of the player right after this —
    // a recentre replaces the open panel (see [`super::recenter`]) — reads the
    // rig's own `Transform`, and it has to read where the container has just landed,
    // not where it stood when the frame began: a rig left a frame stale puts the
    // panel a whole play space's worth of offset out.
    place_rig(world);
    let new_rig = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<Transform>(refs.origin).copied());
    if let (Some(old), Some(new)) = (old_rig, new_rig) {
        let delta = rig_delta(old, new);
        super::menu::follow_rig(world, delta);
        super::block_ui::follow_rig(world, delta);
    }
    // The container jumped rather than moved: the jump is the play space moving, not
    // the container flying, so a ball on its way home is left with nothing to take
    // out of its flight.
    settle_motion(world);
}

/// The world-space transform that takes a point from the old rig frame to the
/// new one.
fn rig_delta(old: Transform, new: Transform) -> Transform {
    let rotation = new.rotation * old.rotation.inverse();
    let scale = Vec3::new(
        new.scale.x / old.scale.x.max(1e-6),
        new.scale.y / old.scale.y.max(1e-6),
        new.scale.z / old.scale.z.max(1e-6),
    );
    Transform {
        translation: new.translation - rotation * (scale * old.translation),
        rotation,
        scale,
    }
}

/// Put the play-space rig where the container's own pose leaves it.
///
/// The container is kept at its own origin and the rig wears the **inverse** of
/// where the container sits (see [`CubePose::rig`]), so this one `Transform` is what
/// moves the player around the container. Whoever has just moved the container — the
/// frame's own [`update`], or a [`recentre_container`] — leaves the rig wearing the
/// new pose here, so a panel placed against the rig in the same frame lands in
/// front of where the player really is.
fn place_rig(world: &mut World) {
    let Some(refs) = world.get_resource::<RigRefs>().cloned() else {
        return;
    };
    let (translation, rotation) = world.resource::<CubePose>().rig();
    if let Some(mut transform) = world.get_mut::<Transform>(refs.origin) {
        transform.translation = translation;
        transform.rotation = rotation;
    }
    // The XR origin is the player's floor frame. Its heading follows the head
    // around the vertical, while pitch and roll stay out of the container's axes.
    let facing = head_pose(world)
        .map(|head| Quat::from_rotation_y(yaw_of(head.rotation)))
        .unwrap_or(Quat::IDENTITY);
    if let Some(mut light) = world.get_mut::<Transform>(refs.light) {
        light.rotation = facing;
    }
    // The overhead light and the environment are both authored in the player's
    // horizontal view frame. The rig carries that frame in the container's fixed
    // world, so the environment's diffuse and specular lookups turn with the
    // directional light instead of staying container-aligned.
    if let Some(mut environment) = world.get_resource_mut::<RenderEnvironment>() {
        environment.rotation = rotation * facing;
    }
}

/// Read the container's motion as standing still from here on.
fn settle_motion(world: &mut World) {
    let pose = *world.resource::<CubePose>();
    if let Some(mut motion) = world.get_resource_mut::<super::components::ContainerMotion>() {
        motion.settle(pose);
    }
}

/// Place the cube for this frame, from whichever hand or input is driving it.
pub fn update(world: &mut World) {
    if world.get_resource::<RigRefs>().is_none() {
        return;
    }
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);
    // Read every input before the cube is borrowed: what the hands are doing
    // and where the cube is are two different resources' worth of state.
    let hands = hold::grip_poses(world);
    let squeeze = hold::squeezes(world);
    let sticks = hold::thumbsticks(world);
    let head = head_pose(world);
    let dt = world
        .get_resource::<draclyn::Time>()
        .map(|time| time.delta_secs)
        .unwrap_or(0.0);
    // A panel is the interface while the run is not being played, and the container
    // is not something to work under one: the squeeze and the sticks are not
    // read, so the container — and the play space it turns — holds still while the
    // player reads a menu. That is also what keeps a panel standing in the
    // world from swinging away, since it is the rig that would move, not the
    // panel.
    let working = super::flow::playing(world);
    if working && tracked {
        let mut pose = world.resource_mut::<CubePose>();
        hold::update_grab(&hands, &squeeze, &mut pose);
        // The sticks turn the container in the player's own frame (see
        // [`hold::update_sticks`]): the player's level yaw, dropped from the
        // head's pose so a look up or down does not tip the container's axes.
        let facing = head
            .as_ref()
            .map(|head| Quat::from_rotation_y(yaw_of(head.rotation)))
            .unwrap_or(Quat::IDENTITY);
        hold::update_sticks(&sticks, facing, dt, &mut pose);
    }
    // The container stays in its own space, at the origin; what moves is the player
    // The play-space rig wears the *inverse* of where the cube is being held, so
    // the container appears in the hand while every block and every ball keeps its
    // place in the cube's own space. Moving the physical world to the cube
    // instead would make every static body's world pose stale and rewrite them
    // all every frame; this is one `Transform`.
    place_rig(world);
    // Note how the container moved this frame, for the ball on its way home: its
    // flight is measured in the play space, and the container's own motion is taken
    // out of it.
    let pose = *world.resource::<CubePose>();
    world
        .resource_mut::<super::components::ContainerMotion>()
        .record(pose, dt);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::ContainerMotion;
    use crate::game::flow::Run;
    use crate::game::physics::ContainerCage;
    use crate::game::spawn::{CubeParts, FaceParts};
    use crate::sim::tuning::CUBE_HALF;
    use draclyn::{
        Vec2, Vec3, XrControllerButton, XrControllerInput, XrFrame, XrHand, XrSessionState,
        XrTracker,
    };

    /// A world with just enough of the view for `update` to place the container: a
    /// pose, the rig the container is drawn around, and the phase to read it in.
    /// Nothing else exists, so nothing else can move the container.
    fn cube_world(phase: Run) -> World {
        let mut world = World::new();
        let mut time = draclyn::Time::default();
        time.delta_secs = 1.0 / 60.0;
        world.insert_resource(time);
        world.insert_resource(CubePose::default());
        world.insert_resource(RenderEnvironment::default());
        world.insert_resource(ContainerMotion::default());
        world.insert_resource(phase);
        let anchor = world.spawn(Transform::default()).id();
        let camera = world
            .spawn((Transform::default(), draclyn::ChildOf(anchor)))
            .id();
        let light = world
            .spawn((Transform::default(), draclyn::ChildOf(anchor)))
            .id();
        let face = || FaceParts {
            glass: anchor,
            frame: Vec::new(),
            ribs: Vec::new(),
        };
        world.insert_resource(RigRefs {
            origin: anchor,
            camera,
            gun: anchor,
            aim_line: Vec::new(),
            barrel: anchor,
            cube: CubeParts {
                root: anchor,
                faces: [face(), face(), face(), face(), face(), face()],
            },
            cage: ContainerCage { faces: [anchor; 6] },
            light,
            impact_flashes: Vec::new(),
            laser_beams: Vec::new(),
        });
        world
    }

    /// A running session with both thumbsticks pushed to the right.
    fn turning() -> XrRuntime {
        let mut input = XrControllerInput::default();
        input.thumbstick = Vec2::X;
        let mut frame = XrFrame::default();
        frame
            .controller_input
            .insert(XrTracker::Hand(XrHand::Right), input);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        runtime
    }

    #[test]
    fn the_cube_s_own_space_follows_it_around() {
        let pose = CubePose {
            translation: Vec3::new(0.5, 1.2, -0.9),
            rotation: Quat::from_rotation_y(1.1) * Quat::from_rotation_x(0.4),
            ..Default::default()
        };
        for local in [
            Vec3::ZERO,
            Vec3::new(CUBE_HALF, 0.0, 0.0),
            Vec3::new(-0.2, 0.1, 0.3),
        ] {
            let world = pose.to_world(local);
            assert!(
                (pose.to_local(world) - local).length() < 1e-4,
                "{local:?} did not survive the round trip"
            );
        }
    }

    /// The container is worked while a run is being played.
    #[test]
    fn the_container_turns_while_the_run_is_played() {
        let mut world = cube_world(Run::Playing);
        world.insert_resource(turning());
        let before = world.resource::<CubePose>().rotation;

        update(&mut world);

        assert_ne!(
            world.resource::<CubePose>().rotation,
            before,
            "the thumbstick turns the container while the run is being played"
        );
    }

    /// The left hand's `Y` is no longer a container-reset button. Resetting belongs
    /// to the headset's own long press, which arrives through the recenter path
    /// rather than as controller input.
    #[test]
    fn the_left_hands_y_button_does_not_reset_the_container() {
        let mut world = cube_world(Run::Playing);
        let left = CubePose {
            translation: Vec3::new(0.8, 0.6, 0.3),
            rotation: Quat::from_rotation_y(2.0),
            ..Default::default()
        };
        world.insert_resource(left);

        let mut input = XrControllerInput::default();
        input.buttons.insert(XrControllerButton::Y, true);
        let mut frame = XrFrame::default();
        frame
            .controller_input
            .insert(XrTracker::Hand(XrHand::Left), input);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        world.insert_resource(runtime);

        update(&mut world);

        let pose = *world.resource::<CubePose>();
        assert_eq!(
            (pose.translation, pose.rotation),
            (left.translation, left.rotation),
            "Y leaves the container where it is"
        );
    }

    /// A panel is the interface while the run is not being played, and the container
    /// is not worked under one: the thumbsticks are not read, so the container — and
    /// the play space it would turn — holds still.
    #[test]
    fn the_container_holds_still_while_a_panel_is_the_interface() {
        for phase in [Run::Title, Run::Paused, Run::Over] {
            let mut world = cube_world(phase);
            world.insert_resource(turning());
            let before = *world.resource::<CubePose>();

            update(&mut world);

            let after = *world.resource::<CubePose>();
            assert_eq!(
                (after.translation, after.rotation),
                (before.translation, before.rotation),
                "{phase:?}: the container is not worked under a panel"
            );
        }
    }

    /// A recentre moves the container and the rig it wears in the *same* frame, so
    /// anything that reads the rig right after — a panel going back in front —
    /// reads where the container has just landed, not where it stood when the frame
    /// began.
    #[test]
    fn a_recentre_leaves_the_rig_wearing_the_container_s_new_pose_at_once() {
        let mut world = cube_world(Run::Title);
        let origin = world.resource::<RigRefs>().origin;
        let head = draclyn::XrPose {
            translation: Vec3::new(0.6, 1.5, -0.3),
            rotation: Quat::from_rotation_y(0.5),
        };
        world.insert_resource(crate::game::recenter::test_support::recentred_play_space(
            Some(head),
        ));

        recentre_container(&mut world);

        let pose = *world.resource::<CubePose>();
        let placed = *world.get::<Transform>(origin).expect("the rig");
        assert_eq!(
            (placed.translation, placed.rotation),
            pose.rig(),
            "the rig wears the recentred container the same frame"
        );
    }

    /// All lighting uses the player's frame, including the environment's
    /// diffuse and specular lookups. When the container turns, the rig and the
    /// environment therefore turn together while the container stays put.
    #[test]
    fn the_environment_turns_with_the_player_rig() {
        let mut world = cube_world(Run::Playing);
        world.insert_resource(turning());

        update(&mut world);

        let origin = world.resource::<RigRefs>().origin;
        let rig = world
            .get::<Transform>(origin)
            .copied()
            .expect("the player rig");
        let environment = world.resource::<RenderEnvironment>();
        assert!(
            environment.rotation.dot(rig.rotation).abs() > 1.0 - 1e-5,
            "the environment frame differs from the player rig: {:?} vs {:?}",
            environment.rotation,
            rig.rotation
        );
    }
}
