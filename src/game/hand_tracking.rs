//! Hand-tracked virtual hands and the pinch-to-turn-the-container gesture.
//!
//! OpenXR hand tracking coexists with the controllers the rest of the game
//! uses. Each active hand is drawn as a small articulated block rig. Touching
//! the thumb and index fingertips captures that wrist's orientation; while the
//! pinch stays closed, rotating the wrist turns the container in the same way
//! the thumbstick does.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    App, ChildOf, Mesh3D, Quat, Transform, Vec3, XrHand, XrHandJoint, XrHandPose, XrRuntime,
};
use glam::EulerRot;

use super::components::CubePose;
use super::tuning::*;

#[derive(Clone, Copy)]
struct Bone {
    start: XrHandJoint,
    end: XrHandJoint,
    width: f32,
}

const BONES: [Bone; 16] = [
    Bone {
        start: XrHandJoint::Wrist,
        end: XrHandJoint::MiddleProximal,
        width: HAND_PALM_WIDTH,
    },
    Bone {
        start: XrHandJoint::ThumbMetacarpal,
        end: XrHandJoint::ThumbProximal,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::ThumbProximal,
        end: XrHandJoint::ThumbDistal,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::ThumbDistal,
        end: XrHandJoint::ThumbTip,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::IndexProximal,
        end: XrHandJoint::IndexIntermediate,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::IndexIntermediate,
        end: XrHandJoint::IndexDistal,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::IndexDistal,
        end: XrHandJoint::IndexTip,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::MiddleProximal,
        end: XrHandJoint::MiddleIntermediate,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::MiddleIntermediate,
        end: XrHandJoint::MiddleDistal,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::MiddleDistal,
        end: XrHandJoint::MiddleTip,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::RingProximal,
        end: XrHandJoint::RingIntermediate,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::RingIntermediate,
        end: XrHandJoint::RingDistal,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::RingDistal,
        end: XrHandJoint::RingTip,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::LittleProximal,
        end: XrHandJoint::LittleIntermediate,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::LittleIntermediate,
        end: XrHandJoint::LittleDistal,
        width: HAND_FINGER_WIDTH,
    },
    Bone {
        start: XrHandJoint::LittleDistal,
        end: XrHandJoint::LittleTip,
        width: HAND_FINGER_WIDTH,
    },
];

#[derive(Clone, Copy)]
struct HandRig {
    root: Entity,
    bones: [Entity; BONES.len()],
}

#[derive(Clone, Copy)]
struct PinchTurn {
    hand: XrHand,
    wrist: Quat,
}

/// The two block hands and the one pinch currently turning the container.
#[derive(Resource)]
pub struct VirtualHands {
    hands: [HandRig; 2],
    turn: Option<PinchTurn>,
}

/// Build one virtual hand per side under the tracked play-space origin.
pub fn spawn(app: &mut App, origin: Entity) -> VirtualHands {
    let hands = [XrHand::Left, XrHand::Right].map(|_| {
        let root = app
            .world
            .spawn((Transform::default(), ChildOf(origin)))
            .id();
        let bones = BONES.map(|bone| {
            app.world
                .spawn((
                    Mesh3D::cuboid(
                        Vec3::ONE,
                        if bone.width >= HAND_PALM_WIDTH {
                            HAND_PALM_COLOR
                        } else {
                            HAND_FINGER_COLOR
                        },
                    )
                    .single_sided()
                    .unlit(),
                    Transform {
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                    ChildOf(root),
                ))
                .id()
        });
        HandRig { root, bones }
    });
    VirtualHands { hands, turn: None }
}

/// Pose both virtual hands and turn the container while a pinch's wrist rotates.
pub fn update(world: &mut World) {
    let Some(frame) = world
        .get_resource::<XrRuntime>()
        .and_then(|runtime| runtime.frame())
        .cloned()
    else {
        clear_hands(world);
        if let Some(mut hands) = world.get_resource_mut::<VirtualHands>() {
            hands.turn = None;
        }
        return;
    };

    pose_hands(world, &frame);
    update_container_turn(world, &frame);
}

fn pose_hands(world: &mut World, frame: &draclyn::XrFrame) {
    let Some(rigs) = world
        .get_resource::<VirtualHands>()
        .map(|hands| [hands.hands[0], hands.hands[1]])
    else {
        return;
    };
    for (index, hand) in [XrHand::Left, XrHand::Right].into_iter().enumerate() {
        let rig = rigs[index];
        let Some(pose) = frame.hand(hand) else {
            hide_rig(world, &rig);
            continue;
        };
        let pinch = pinch_recognized(pose);
        if let Some(mut root) = world.get_mut::<Transform>(rig.root) {
            root.scale = Vec3::ONE;
        }
        for (bone, entity) in BONES.iter().zip(rig.bones) {
            place_bone(world, entity, pose, *bone, pinch);
        }
    }
}

fn place_bone(world: &mut World, entity: Entity, hand: &XrHandPose, bone: Bone, pinch: bool) {
    let color = if pinch {
        HAND_PINCH_COLOR
    } else if bone.width >= HAND_PALM_WIDTH {
        HAND_PALM_COLOR
    } else {
        HAND_FINGER_COLOR
    };
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
        mesh.color = color;
    }
    let start = hand.joint(bone.start);
    let end = hand.joint(bone.end);
    let Some(mut transform) = world.get_mut::<Transform>(entity) else {
        return;
    };
    if !start.position_valid || !end.position_valid {
        transform.scale = Vec3::ZERO;
        return;
    }
    let delta = end.pose.translation - start.pose.translation;
    let length = delta.length();
    if length <= 1e-5 {
        transform.scale = Vec3::ZERO;
        return;
    }
    transform.translation = start.pose.translation + delta * 0.5;
    transform.rotation = Quat::from_rotation_arc(Vec3::Y, delta / length);
    transform.scale = Vec3::new(bone.width, length, bone.width);
}

fn hide_rig(world: &mut World, rig: &HandRig) {
    if let Some(mut root) = world.get_mut::<Transform>(rig.root) {
        root.scale = Vec3::ZERO;
    }
}

fn clear_hands(world: &mut World) {
    let Some(rigs) = world
        .get_resource::<VirtualHands>()
        .map(|hands| [hands.hands[0], hands.hands[1]])
    else {
        return;
    };
    for rig in rigs {
        hide_rig(world, &rig);
    }
}

fn update_container_turn(world: &mut World, frame: &draclyn::XrFrame) {
    if !super::flow::playing(world) {
        clear_turn(world);
        return;
    }
    let pinch = [XrHand::Left, XrHand::Right]
        .into_iter()
        .find(|hand| frame.hand(*hand).is_some_and(pinch_recognized));
    let current = world
        .get_resource::<VirtualHands>()
        .and_then(|hands| hands.turn);

    let Some(hand) = pinch else {
        clear_turn(world);
        return;
    };
    let Some(pose) = frame.hand(hand) else {
        clear_turn(world);
        return;
    };
    let wrist = pose.wrist();
    if !wrist.orientation_valid {
        clear_turn(world);
        return;
    }
    let Some(turn) = current.filter(|turn| turn.hand == hand) else {
        if let Some(mut hands) = world.get_resource_mut::<VirtualHands>() {
            hands.turn = Some(PinchTurn {
                hand,
                wrist: wrist.pose.rotation,
            });
        }
        return;
    };
    let (yaw, pitch) = wrist_turn(turn.wrist, wrist.pose.rotation);
    if yaw.hypot(pitch) >= HAND_TURN_DEADZONE {
        let facing = super::cube::head_pose(world)
            .map(|head| Quat::from_rotation_y(super::cube::yaw_of(head.rotation)))
            .unwrap_or(Quat::IDENTITY);
        let tip = facing * Quat::from_rotation_x(-pitch) * facing.inverse();
        if let Some(mut pose) = world.get_resource_mut::<CubePose>() {
            pose.rotation = Quat::from_rotation_y(yaw) * tip * pose.rotation;
        }
    }
    if let Some(mut hands) = world.get_resource_mut::<VirtualHands>() {
        if let Some(turn) = hands.turn.as_mut().filter(|turn| turn.hand == hand) {
            turn.wrist = wrist.pose.rotation;
        }
    }
}

fn clear_turn(world: &mut World) {
    if let Some(mut hands) = world.get_resource_mut::<VirtualHands>() {
        hands.turn = None;
    }
}

fn wrist_turn(previous: Quat, current: Quat) -> (f32, f32) {
    let delta = current * previous.inverse();
    let (yaw, pitch, _) = delta.to_euler(EulerRot::YXZ);
    (shortest_angle(yaw), shortest_angle(pitch))
}

fn pinch_recognized(hand: &XrHandPose) -> bool {
    let thumb = hand.joint(XrHandJoint::ThumbTip);
    let index = hand.joint(XrHandJoint::IndexTip);
    let palm = hand.palm();
    let middle_knuckle = hand.joint(XrHandJoint::MiddleProximal);
    if ![thumb, index, palm, middle_knuckle]
        .into_iter()
        .all(|joint| joint.position_valid)
    {
        return false;
    }
    let distance = thumb.pose.translation.distance(index.pose.translation);
    let hand_span = palm
        .pose
        .translation
        .distance(middle_knuckle.pose.translation);
    let tip_radii = (thumb.radius + index.radius).max(0.0);
    let threshold = (hand_span * HAND_PINCH_DISTANCE_RATIO)
        .max(tip_radii * 1.15)
        .max(HAND_PINCH_MIN_DISTANCE);
    distance <= threshold
}

fn shortest_angle(angle: f32) -> f32 {
    (angle + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{XrFrame, XrHandJointPose, XrPose, XrSessionState};

    fn joint(position: Vec3, rotation: Quat) -> XrHandJointPose {
        XrHandJointPose {
            pose: XrPose {
                translation: position,
                rotation,
            },
            radius: 0.01,
            position_valid: true,
            orientation_valid: true,
        }
    }

    fn hand_with_thumb_x(
        wrist_rotation: Quat,
        thumb_x: f32,
        other_fingers_curled: bool,
    ) -> XrHandPose {
        let mut joints = [XrHandJointPose::default(); 26];
        joints[XrHandJoint::Palm.index()] = joint(Vec3::ZERO, Quat::IDENTITY);
        joints[XrHandJoint::Wrist.index()] = joint(Vec3::new(0.0, 0.06, 0.0), wrist_rotation);
        joints[XrHandJoint::ThumbTip.index()] =
            joint(Vec3::new(thumb_x, 0.06, 0.0), Quat::IDENTITY);
        for (proximal, tip, x) in [
            (XrHandJoint::IndexProximal, XrHandJoint::IndexTip, -0.03),
            (XrHandJoint::MiddleProximal, XrHandJoint::MiddleTip, -0.01),
            (XrHandJoint::RingProximal, XrHandJoint::RingTip, 0.01),
            (XrHandJoint::LittleProximal, XrHandJoint::LittleTip, 0.03),
        ] {
            joints[proximal.index()] = joint(Vec3::new(x, 0.06, 0.0), Quat::IDENTITY);
            joints[tip.index()] = joint(
                Vec3::new(x, if other_fingers_curled { 0.03 } else { 0.18 }, 0.0),
                Quat::IDENTITY,
            );
        }
        joints[XrHandJoint::IndexTip.index()] = joint(Vec3::new(0.03, 0.06, 0.0), Quat::IDENTITY);
        XrHandPose::from_joints(joints)
    }

    fn hand_with_gesture(
        wrist_rotation: Quat,
        pinched: bool,
        other_fingers_curled: bool,
    ) -> XrHandPose {
        hand_with_thumb_x(
            wrist_rotation,
            if pinched { 0.02 } else { 0.12 },
            other_fingers_curled,
        )
    }

    fn hand_with_rotation(pinched: bool, wrist_rotation: Quat) -> XrHandPose {
        hand_with_gesture(wrist_rotation, pinched, false)
    }

    fn hand(pinched: bool, wrist_yaw: f32) -> XrHandPose {
        hand_with_rotation(pinched, Quat::from_rotation_y(wrist_yaw))
    }

    fn world_with_container() -> World {
        let mut world = World::new();
        world.insert_resource(CubePose::default());
        world.insert_resource(crate::game::flow::Run::Playing);
        let origin = world.spawn(Transform::default()).id();
        let mut app = App::new_frame_loop();
        app.world = world;
        let hands = spawn(&mut app, origin);
        app.world.insert_resource(hands);
        app.world
    }

    fn set_hand(world: &mut World, tracked: XrHandPose) {
        let mut frame = XrFrame {
            should_render: true,
            ..Default::default()
        };
        frame.hands[0] = Some(tracked);
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        runtime.frame = Some(frame);
        world.insert_resource(runtime);
    }

    #[test]
    fn each_virtual_hand_has_a_palm_and_fifteen_finger_blocks() {
        let world = world_with_container();
        let hands = world.resource::<VirtualHands>();
        assert_eq!(hands.hands[0].bones.len(), 16);
        assert_eq!(hands.hands[1].bones.len(), 16);
    }

    #[test]
    fn an_open_hand_does_not_turn_the_container() {
        let mut world = world_with_container();
        set_hand(&mut world, hand(false, 0.0));
        update(&mut world);
        set_hand(&mut world, hand(false, 1.0));
        update(&mut world);
        assert_eq!(
            world.resource::<CubePose>().rotation,
            CubePose::default().rotation
        );
    }

    #[test]
    fn a_pinch_turns_the_container_with_the_wrist() {
        let mut world = world_with_container();
        set_hand(&mut world, hand(true, 0.0));
        update(&mut world);
        let start = world.resource::<CubePose>().rotation;
        set_hand(&mut world, hand(true, 0.7));
        update(&mut world);
        let turned = world.resource::<CubePose>().rotation;
        assert!((start.angle_between(turned) - 0.7).abs() < 1e-4);
    }

    #[test]
    fn a_pinch_can_turn_past_half_a_turn() {
        let mut world = world_with_container();
        set_hand(&mut world, hand(true, 0.0));
        update(&mut world);
        for yaw in 1..=4 {
            set_hand(&mut world, hand(true, yaw as f32));
            update(&mut world);
        }
        let expected = Quat::from_rotation_y(4.0) * CubePose::default().rotation;
        let turned = world.resource::<CubePose>().rotation;
        assert!(
            (expected.inverse() * turned).angle_between(Quat::IDENTITY) < 1e-4,
            "four one-radian wrist steps must keep accumulating past pi"
        );
    }

    #[test]
    fn a_pinch_tips_the_container_vertically() {
        let mut world = world_with_container();
        set_hand(&mut world, hand(true, 0.0));
        update(&mut world);
        let start = world.resource::<CubePose>().rotation;
        set_hand(
            &mut world,
            hand_with_rotation(true, Quat::from_rotation_x(0.4)),
        );
        update(&mut world);
        let expected = Quat::from_rotation_x(-0.4) * start;
        let turned = world.resource::<CubePose>().rotation;
        assert!(
            (expected.inverse() * turned).angle_between(Quat::IDENTITY) < 1e-4,
            "an upward wrist turn must tip the container like an upward stick push"
        );
    }

    #[test]
    fn a_recognised_pinch_turns_the_virtual_hand_red() {
        let mut world = world_with_container();
        let bone = world.resource::<VirtualHands>().hands[0].bones[0];
        set_hand(&mut world, hand(true, 0.0));
        update(&mut world);
        assert_eq!(world.get::<Mesh3D>(bone).unwrap().color, HAND_PINCH_COLOR);

        set_hand(&mut world, hand(false, 0.0));
        update(&mut world);
        assert_eq!(world.get::<Mesh3D>(bone).unwrap().color, HAND_PALM_COLOR);
    }

    #[test]
    fn only_the_thumb_and_index_tips_decide_whether_the_pinch_is_active() {
        let pinched_with_open_fingers = hand_with_gesture(Quat::IDENTITY, true, false);
        let open_with_curled_fingers = hand_with_gesture(Quat::IDENTITY, false, true);
        assert!(pinch_recognized(&pinched_with_open_fingers));
        assert!(!pinch_recognized(&open_with_curled_fingers));
    }

    #[test]
    fn fingertips_that_are_close_but_not_touching_do_not_trigger() {
        let close_but_open = hand_with_thumb_x(Quat::IDENTITY, 0.07, false);
        assert!(!pinch_recognized(&close_but_open));
    }

    #[test]
    fn releasing_the_pinch_keeps_the_turned_container_and_ends_the_turn() {
        let mut world = world_with_container();
        set_hand(&mut world, hand(true, 0.0));
        update(&mut world);
        set_hand(&mut world, hand(true, 0.5));
        update(&mut world);
        let turned = world.resource::<CubePose>().rotation;
        set_hand(&mut world, hand(false, 0.9));
        update(&mut world);
        assert_eq!(world.resource::<CubePose>().rotation, turned);
        assert!(world.resource::<VirtualHands>().turn.is_none());
    }

    #[test]
    fn wrist_turning_adds_to_a_rotation_made_by_the_stick() {
        let mut world = world_with_container();
        set_hand(&mut world, hand(true, 0.0));
        update(&mut world);
        let stick_turned = Quat::from_rotation_y(0.3) * world.resource::<CubePose>().rotation;
        world.resource_mut::<CubePose>().rotation = stick_turned;
        let before_wrist = world.resource::<CubePose>().rotation;
        set_hand(&mut world, hand(true, 0.4));
        update(&mut world);
        let expected = Quat::from_rotation_y(0.4) * before_wrist;
        assert!(
            expected.angle_between(world.resource::<CubePose>().rotation) < 1e-4,
            "the pinch adds its wrist delta instead of restoring a captured container angle"
        );
    }

    #[test]
    fn a_panel_holds_the_container_still_under_a_pinch() {
        let mut world = world_with_container();
        world.insert_resource(crate::game::flow::Run::Over);
        let still = world.resource::<CubePose>().rotation;
        set_hand(&mut world, hand(true, 0.0));
        update(&mut world);
        set_hand(&mut world, hand(true, 1.0));
        update(&mut world);
        assert_eq!(world.resource::<CubePose>().rotation, still);
        assert!(world.resource::<VirtualHands>().turn.is_none());
    }
}
