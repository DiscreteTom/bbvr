//! Where the cube room is, and how the frame places the player's rig around it.
//!
//! The simulation never knows this module exists: it thinks in the cube's own
//! axis-aligned space. Everything here is about where that space is in the play
//! space — the "play with the cube" half of the game's core loop. How the player
//! *works* the room, with a squeeze or a thumbstick, is [`super::hold`]; this
//! module keeps the room's own place, turns and recentres it, and drives the
//! desktop stand-in's mouse and keyboard.

use draclyn::ecs::prelude::World;
use draclyn::{
    InputState, KeyCode, MouseButton, Quat, RenderEnvironment, Transform, Vec2, Vec3, XrRuntime,
};

use super::components::{CubePose, RigRefs};
use super::hold;
use super::tuning::*;

/// The desktop stand-in's own input: how far the mouse dragged with the middle
/// button down this frame, and whether the recentre key was pressed.
fn desktop_input(world: &World) -> (Vec2, bool) {
    match world.get_resource::<InputState>() {
        Some(input) => (
            if input.mouse_buttons.pressed(MouseButton::Middle) {
                input.mouse_motion.delta
            } else {
                Vec2::ZERO
            },
            input.keyboard.just_pressed(KeyCode::KeyR),
        ),
        None => (Vec2::ZERO, false),
    }
}

/// The desktop stand-in: the middle mouse button turns the cube where it
/// stands, and `R` puts it back in front of the player.
fn desktop_pose(drag: Vec2, reset: bool, head: Option<HeadPose>, pose: &mut CubePose) {
    pose.grab = None;
    if drag != Vec2::ZERO {
        // Turning in the player's own level frame, so the same drag always turns
        // the cube the way the player pushes it, whatever they are looking at
        // and however the cube is already turned. In the play space's fixed axes
        // a drag up rolls the cube sideways as soon as the player looks off the
        // play space's forward — the same bug the thumbsticks had.
        let facing = head
            .as_ref()
            .map(|head| Quat::from_rotation_y(yaw_of(head.rotation)))
            .unwrap_or(Quat::IDENTITY);
        let tip = facing * Quat::from_rotation_x(-drag.y * DESKTOP_SPIN) * facing.inverse();
        pose.rotation = Quat::from_rotation_y(-drag.x * DESKTOP_SPIN) * tip * pose.rotation;
    }
    if reset {
        recentre(pose, head);
    }
}

/// Where the player's head is, in the play space, and which way it is turned:
/// what a recentre puts the room in front of.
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
/// roll dropped, so the room lands the right way up whatever the head is doing.
pub(crate) fn yaw_of(rotation: Quat) -> f32 {
    let forward = rotation * Vec3::NEG_Z;
    f32::atan2(-forward.x, -forward.z)
}

/// Put the room back in front of the player, wherever it had got to.
///
/// The room goes in front of the player's own head, not back to the play
/// space's own origin. A headset recentre — the system button's long press —
/// resets the play space's *base*, and the player is left wherever they happen
/// to be standing in it: a room put back at the origin would be behind them or
/// off to one side. The room is placed in the head's own frame instead — out in
/// front of the eye, below the eye line, and turned to meet the player the way
/// it meets one standing at the origin. With no head to read it lands on its
/// plain home.
///
/// The desktop stand-in's `R` key lands here, and so does a headset recentre
/// (see [`super::recenter`]): both mean "I have lost the room, put it back where
/// I can reach it".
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

/// Put the room back in front of the player after the play space moved, unless
/// a hand is holding it: a held room walks with the hand and never moved.
pub(crate) fn recentre_room(world: &mut World) {
    if world.resource::<CubePose>().grab.is_some() {
        return;
    }
    place_back(world);
}

/// Put the room back in front of the player, letting go of whatever is holding
/// it.
///
/// This is what *start new game* asks for: a fresh run opens with the room in
/// front of the player rather than wherever the last run left it — or in the
/// hand that was still carrying it when that run ended, which a plain recentre
/// would leave alone. The room is set down where the player is looking, so no
/// run ever opens on a room behind them or in their grip.
pub(crate) fn reset_room(world: &mut World) {
    world.resource_mut::<CubePose>().grab = None;
    place_back(world);
}

/// Put the room in front of the player's own head, and leave the rig wearing its
/// new pose.
fn place_back(world: &mut World) {
    let head = head_pose(world);
    let old_rig = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<Transform>(refs.origin).copied());
    recentre(&mut world.resource_mut::<CubePose>(), head);
    // The room jumped, so the rig it wears has to jump with it in the *same*
    // frame. Anything that goes back in front of the player right after this —
    // a recentre replaces the open panel (see [`super::recenter`]) — reads the
    // rig's own `Transform`, and it has to read where the room has just landed,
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
    // The room jumped rather than moved: the jump is the play space moving, not
    // the room flying, so a ball on its way home is left with nothing to take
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

/// Put the play-space rig where the room's own pose leaves it.
///
/// The room is kept at its own origin and the rig wears the **inverse** of
/// where the room sits (see [`CubePose::rig`]), so this one `Transform` is what
/// moves the player around the room. Whoever has just moved the room — the
/// frame's own [`update`], or a [`recentre_room`] — leaves the rig wearing the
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
    // around the vertical, while pitch and roll stay out of the room's axes.
    let facing = head_pose(world)
        .map(|head| Quat::from_rotation_y(yaw_of(head.rotation)))
        .unwrap_or(Quat::IDENTITY);
    if let Some(mut light) = world.get_mut::<Transform>(refs.light) {
        light.rotation = facing;
    }
    // The overhead light and the environment are both authored in the player's
    // horizontal view frame. The rig carries that frame in the room's fixed
    // world, so the environment's diffuse and specular lookups turn with the
    // directional light instead of staying room-aligned.
    if let Some(mut environment) = world.get_resource_mut::<RenderEnvironment>() {
        environment.rotation = rotation * facing;
    }
}

/// Read the room's motion as standing still from here on.
fn settle_motion(world: &mut World) {
    let pose = *world.resource::<CubePose>();
    if let Some(mut motion) = world.get_resource_mut::<super::components::RoomMotion>() {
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
    let (drag, reset) = desktop_input(world);
    // A panel is the interface while the run is not being played, and the room
    // is not something to work under one: the squeeze and the sticks are not
    // read, so the room — and the play space it turns — holds still while the
    // player reads a menu. That is also what keeps a panel standing in the
    // world from swinging away, since it is the rig that would move, not the
    // panel.
    let working = super::flow::playing(world);
    {
        let mut pose = world.resource_mut::<CubePose>();
        if !working {
            // Held still: the room is not worked under a panel.
        } else if tracked {
            hold::update_grab(&hands, &squeeze, &mut pose);
            // The sticks turn the room in the player's own frame (see
            // [`hold::update_sticks`]): the player's level yaw, dropped from the
            // head's pose so a look up or down does not tip the room's axes.
            let facing = head
                .as_ref()
                .map(|head| Quat::from_rotation_y(yaw_of(head.rotation)))
                .unwrap_or(Quat::IDENTITY);
            hold::update_sticks(&sticks, facing, dt, &mut pose);
        } else {
            desktop_pose(drag, reset, head, &mut pose);
        }
    }
    // The room stays in its own space, at the origin; what moves is the player
    // The play-space rig wears the *inverse* of where the cube is being held, so
    // the room appears in the hand while every block and every ball keeps its
    // place in the cube's own space. Moving the physical world to the cube
    // instead would make every static body's world pose stale and rewrite them
    // all every frame; this is one `Transform`.
    place_rig(world);
    // The desktop stand-in's `R` is its own recentre, and it means the same
    // "I have lost it, put it back" wherever the game is: any open panel goes
    // back in front of the player, whether or not the room itself follows — and
    // it goes back against the rig the room has *just* been given, so a reset
    // that also moved the room (the `R` key while playing) does not leave the
    // panel a frame stale either.
    if reset && !tracked {
        super::recenter::replace_panels(world);
    }
    // Note how the room moved this frame, for the ball on its way home: its
    // flight is measured in the play space, and the room's own motion is taken
    // out of it.
    let pose = *world.resource::<CubePose>();
    if reset && !tracked && working {
        // `R` is a recentre: the room jumped, it did not fly.
        settle_motion(world);
    } else {
        world
            .resource_mut::<super::components::RoomMotion>()
            .record(pose, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::RoomMotion;
    use crate::game::flow::Run;
    use crate::game::physics::RoomCage;
    use crate::game::spawn::{CubeParts, FaceParts};
    use crate::sim::tuning::CUBE_HALF;
    use draclyn::{
        InputState, MouseButton, Vec2, Vec3, XrControllerButton, XrControllerInput, XrFrame,
        XrHand, XrSessionState, XrTracker,
    };

    /// A world with just enough of the view for `update` to place the room: a
    /// pose, the rig the room is drawn around, and the phase to read it in.
    /// Nothing else exists, so nothing else can move the room.
    fn cube_world(phase: Run) -> World {
        let mut world = World::new();
        world.insert_resource(draclyn::Time::default());
        world.insert_resource(CubePose::default());
        world.insert_resource(RenderEnvironment::default());
        world.insert_resource(RoomMotion::default());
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
            cage: RoomCage { faces: [anchor; 6] },
            light,
            impact_flashes: Vec::new(),
            laser_beams: Vec::new(),
        });
        world
    }

    /// The desktop stand-in's middle-mouse drag, held this frame.
    fn middle_drag() -> InputState {
        let mut input = InputState::default();
        input.mouse_buttons.press(MouseButton::Middle);
        input.mouse_motion.delta = Vec2::new(24.0, 0.0);
        input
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

    /// The room is worked while a run is being played.
    #[test]
    fn the_room_turns_while_the_run_is_played() {
        let mut world = cube_world(Run::Playing);
        world.insert_resource(middle_drag());
        let before = world.resource::<CubePose>().rotation;

        update(&mut world);

        assert_ne!(
            world.resource::<CubePose>().rotation,
            before,
            "a middle-drag turns the room while the run is being played"
        );
    }

    /// The left hand's `Y` is no longer a room-reset button. Resetting belongs
    /// to the headset's own long press, which arrives through the recenter path
    /// rather than as controller input.
    #[test]
    fn the_left_hands_y_button_does_not_reset_the_room() {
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
            "Y leaves the room where it is"
        );
    }

    /// A panel is the interface while the run is not being played, and the room
    /// is not worked under one: the middle-drag is not read, so the room — and
    /// the play space it would turn — holds still.
    #[test]
    fn the_room_holds_still_while_a_panel_is_the_interface() {
        for phase in [Run::Title, Run::Paused, Run::Over] {
            let mut world = cube_world(phase);
            world.insert_resource(middle_drag());
            let before = *world.resource::<CubePose>();

            update(&mut world);

            let after = *world.resource::<CubePose>();
            assert_eq!(
                (after.translation, after.rotation),
                (before.translation, before.rotation),
                "{phase:?}: the room is not worked under a panel"
            );
        }
    }

    /// The desktop stand-in reads its drag in the player's own frame too: with
    /// the stand-in looking off the play space's forward, a drag up must still
    /// tip the room the way they see it instead of rolling it about the play
    /// space's fixed X.
    #[test]
    fn the_desktop_drag_turns_the_room_in_the_player_s_frame() {
        let mut world = cube_world(Run::Playing);
        // The stand-in looks a quarter turn off the play space's forward: their
        // own right is the play space's +Z.
        let camera = world.resource::<RigRefs>().camera;
        *world.get_mut::<Transform>(camera).expect("the camera") = Transform {
            rotation: Quat::from_rotation_y(-core::f32::consts::FRAC_PI_2),
            ..Default::default()
        };
        let mut input = InputState::default();
        input.mouse_buttons.press(MouseButton::Middle);
        input.mouse_motion.delta = Vec2::new(0.0, 24.0);
        world.insert_resource(input);
        let before = world.resource::<CubePose>().rotation;

        update(&mut world);

        let (axis, _) = (world.resource::<CubePose>().rotation * before.inverse()).to_axis_angle();
        assert!(
            axis.z.abs() > 0.9 && axis.x.abs() < 0.15,
            "a drag up tips about the player's right, not the play space's X: {axis:?}"
        );
    }

    /// A recentre moves the room and the rig it wears in the *same* frame, so
    /// anything that reads the rig right after — a panel going back in front —
    /// reads where the room has just landed, not where it stood when the frame
    /// began.
    #[test]
    fn a_recentre_leaves_the_rig_wearing_the_room_s_new_pose_at_once() {
        let mut world = cube_world(Run::Title);
        let origin = world.resource::<RigRefs>().origin;
        let head = draclyn::XrPose {
            translation: Vec3::new(0.6, 1.5, -0.3),
            rotation: Quat::from_rotation_y(0.5),
        };
        world.insert_resource(crate::game::recenter::test_support::recentred_play_space(
            Some(head),
        ));

        recentre_room(&mut world);

        let pose = *world.resource::<CubePose>();
        let placed = *world.get::<Transform>(origin).expect("the rig");
        assert_eq!(
            (placed.translation, placed.rotation),
            pose.rig(),
            "the rig wears the recentred room the same frame"
        );
    }

    /// All lighting uses the player's frame, including the environment's
    /// diffuse and specular lookups. When the room turns, the rig and the
    /// environment therefore turn together while the room stays put.
    #[test]
    fn the_environment_turns_with_the_player_rig() {
        let mut world = cube_world(Run::Playing);
        world.insert_resource(middle_drag());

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
