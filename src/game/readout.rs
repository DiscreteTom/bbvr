//! The run's numbers, on the left hand.
//!
//! They used to be one line of screen-space text across the top of the view. A
//! label glued to the player's face is the one thing in the game that cannot be
//! put down: it sits the same distance in front of the eye whatever they do, and
//! reading it costs them the field. The same numbers now ride the left hand — a
//! panel in the play space that moves and turns exactly as that hand does, so
//! the player raises the hand to read it and lowers the hand to be rid of it.
//!
//! The panel is a world panel, the same kind of thing the menus are: a UI
//! subtree presented on a quad in the play space. It has stereo depth in a
//! headset, and the desktop preview draws it flat at its canvas coordinates, so
//! the layout is inspectable without a headset.
//!
//! Nothing here decides anything: the numbers come from [`lines`], the pose from
//! wherever the left hand is.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    LabelBuilder, PanelBuilder, Quat, TextAlign, Transform, UiNode, UiPresenter, UiText, Vec2,
    Vec3, Visibility, XrHand, XrRuntime,
};

use crate::game::components::{Aim, DesktopRig, Game};
use crate::game::cube::{grip_poses, hand_index, HandPose};
use crate::game::summary::Summary;
use crate::game::tuning::*;
use crate::sim::{Sim, State};

/// The readout on the left hand: the panel, and the two lines it wears.
#[derive(Resource)]
pub struct Readout {
    /// The panel itself: hidden whenever something else is the interface.
    root: Entity,
    /// One label per line, top to bottom.
    lines: [Entity; 2],
}

/// The two lines the readout wears, from the live state.
///
/// The panel is small enough that the player reads it in one glance, so there is
/// no room for a caption beside every number: each line carries its own.
pub fn lines(sim: &Sim, aim: &Aim) -> [String; 2] {
    let state = match sim.state {
        State::Ready if !aim.armed => "NO GUN",
        State::Ready => "READY",
        State::Resolving => "IN FLIGHT",
        State::Lost => "OVER",
    };
    [
        format!(
            "ROUND {}    LEFT {}    WINDOW {}",
            sim.round,
            sim.rounds_left(),
            sim.window.label()
        ),
        format!("BALLS {}    SCORE {}    {}", sim.magazine, sim.score, state),
    ]
}

/// Build the readout, and leave it where the first frame puts it.
pub fn spawn(world: &mut World) -> Readout {
    let root = world
        .spawn((
            UiPresenter::panel(READOUT_CANVAS, READOUT_METERS),
            Transform::default(),
            Visibility::Visible,
        ))
        .id();
    PanelBuilder::new()
        .fill(READOUT_BACKDROP)
        .corner_radius(READOUT_CORNER)
        .border(READOUT_BORDER)
        .border_width(READOUT_BORDER_WIDTH)
        .spawn(world, UiNode::full_rect(), Some(root));

    let mut lines = Vec::with_capacity(READOUT_LINE_Y.len());
    for y in READOUT_LINE_Y {
        lines.push(
            LabelBuilder::new("")
                .font_size(READOUT_FONT)
                .colored(READOUT_TEXT_COLOR)
                .aligned(TextAlign::Center)
                .spawn(
                    world,
                    UiNode::bar(Vec2::new(READOUT_CANVAS.x, READOUT_ROW_HEIGHT), y),
                    Some(root),
                ),
        );
    }
    Readout {
        root,
        lines: lines.try_into().expect("one label per line"),
    }
}

/// Put the panel on the left hand, and write this frame's numbers onto it.
pub fn update(world: &mut World) {
    let Some((root, labels)) = world
        .get_resource::<Readout>()
        .map(|readout| (readout.root, readout.lines))
    else {
        return;
    };

    // The hand first: the readout exists where a hand does, and nowhere else.
    let hand = left_hand(world);
    if let Some(hand) = hand {
        let (translation, rotation) = panel_pose(hand);
        if let Some(mut transform) = world.get_mut::<Transform>(root) {
            transform.translation = translation;
            transform.rotation = rotation;
        }
    }
    set_shown(world, root, shown(world, hand));

    let text = {
        let game = world.resource::<Game>();
        let aim = world.resource::<Aim>();
        lines(&game.0, aim)
    };
    for (entity, content) in labels.into_iter().zip(text) {
        if let Some(mut text) = world.get_mut::<UiText>(entity) {
            if text.content != content {
                text.content = content;
            }
        }
    }
}

/// Whether the readout is part of the interface this frame.
///
/// It needs a hand to hang off, and it stands aside whenever a panel is the
/// interface — the settings, or the end of the run — rather than being read
/// through one.
fn shown(world: &World, hand: Option<HandPose>) -> bool {
    hand.is_some()
        && !super::settings::is_open(world)
        && !world
            .get_resource::<Summary>()
            .is_some_and(|summary| summary.is_open())
}

/// Where the left hand is in the play space: the tracked grip pose, or the
/// desktop stand-in when no session is driving the view. `None` while a session
/// is running but that hand has not been seen yet.
fn left_hand(world: &World) -> Option<HandPose> {
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);
    if tracked {
        return grip_poses(world)[hand_index(XrHand::Left)];
    }
    world.get_resource::<DesktopRig>().map(desktop_hand)
}

/// The left hand the desktop stand-in holds up: the player's own hand, down and
/// to the left of the eye with the back of it turned toward the face, which is
/// the pose the readout is read in.
fn desktop_hand(rig: &DesktopRig) -> HandPose {
    let head = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch);
    HandPose {
        translation: rig.pos + head * DESKTOP_HAND_OFFSET,
        rotation: head * Quat::from_rotation_x(DESKTOP_HAND_TILT),
    }
}

/// Where the panel goes, from the hand that carries it.
///
/// Both its place and its turn are read in the hand's own frame, so the panel
/// moves and turns exactly as the hand does.
fn panel_pose(hand: HandPose) -> (Vec3, Quat) {
    (
        hand.translation + hand.rotation * READOUT_OFFSET,
        hand.rotation * Quat::from_rotation_x(READOUT_FACE_TILT),
    )
}

/// Draw the panel or stand it down, without touching a frame that changes
/// nothing: the flag is propagated down the subtree when it does change.
///
/// Standing down takes the panel's physical size away with its visibility. An
/// invisible panel still answers a controller's ray, and the readout is not
/// something to be read through when a menu is up in front of it — a menu the
/// panel swallowed the pointer for would simply not respond.
fn set_shown(world: &mut World, root: Entity, shown: bool) {
    let hidden = matches!(world.get::<Visibility>(root), Some(Visibility::Hidden));
    if shown == !hidden {
        return;
    }
    world.entity_mut(root).insert(if shown {
        Visibility::Visible
    } else {
        Visibility::Hidden
    });
    if let Some(mut presenter) = world.get_mut::<UiPresenter>(root) {
        *presenter = UiPresenter::panel(
            READOUT_CANVAS,
            if shown { READOUT_METERS } else { Vec2::ZERO },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::settings::SettingsPanel;
    use draclyn::{XrFrame, XrPose, XrSessionState, XrTracker};

    /// A world with everything the readout reads, and nothing that draws:
    /// enough to place the panel and write its lines.
    fn world_with_readout() -> (World, Entity, [Entity; 2]) {
        let mut world = World::new();
        let readout = spawn(&mut world);
        let (root, lines) = (readout.root, readout.lines);
        world.insert_resource(readout);
        world.insert_resource(Game(Sim::new(1)));
        world.insert_resource(Aim::default());
        world.insert_resource(DesktopRig::default());
        world.insert_resource(SettingsPanel::default());
        world.insert_resource(Summary::default());
        (world, root, lines)
    }

    fn visible(world: &World, root: Entity) -> bool {
        !matches!(world.get::<Visibility>(root), Some(Visibility::Hidden))
    }

    fn size_meters(world: &World, root: Entity) -> Vec2 {
        world
            .get::<UiPresenter>(root)
            .and_then(|presenter| presenter.0.size_meters())
            .unwrap_or(Vec2::ZERO)
    }

    fn line_text(world: &World, entity: Entity) -> String {
        world
            .get::<UiText>(entity)
            .map(|text| text.content.clone())
            .unwrap_or_default()
    }

    #[test]
    fn the_readout_carries_the_run_and_says_nothing_about_aiming() {
        let sim = Sim::new(1);
        let aim = Aim::default();

        let line = lines(&sim, &aim).join("   ");

        for field in ["ROUND 1", "WINDOW", "BALLS", "SCORE"] {
            assert!(line.contains(field), "{line}");
        }
        assert!(
            !line.contains("AIM"),
            "the readout carries the run, not a readout of what the gun points at: {line}"
        );
    }

    /// Both lines are on the panel at once, so the run's round and what is left
    /// to shoot it with are read without either hiding the other.
    #[test]
    fn both_lines_are_written_onto_the_panel() {
        let (mut world, _, lines_entities) = world_with_readout();

        update(&mut world);

        let wanted = {
            let game = world.resource::<Game>();
            let aim = world.resource::<Aim>();
            lines(&game.0, aim)
        };
        for (entity, line) in lines_entities.into_iter().zip(wanted) {
            assert_eq!(line_text(&world, entity), line);
            assert!(!line.is_empty());
        }
    }

    /// The panel wears the hand's own frame, so the readout turns with the wrist
    /// and the player reads it by raising the hand rather than by looking up.
    #[test]
    fn the_readout_hangs_off_the_left_hand() {
        let (mut world, root, _) = world_with_readout();

        update(&mut world);

        let (translation, rotation) = panel_pose(desktop_hand(&DesktopRig::default()));
        let transform = *world.get::<Transform>(root).expect("a placed panel");
        assert!(
            (transform.translation - translation).length() < 1e-5,
            "the panel sits on the hand: {:?} vs {translation:?}",
            transform.translation
        );
        assert!(
            (transform.rotation * Vec3::Z - rotation * Vec3::Z).length() < 1e-4,
            "and wears the hand's turn: {:?}",
            transform.rotation
        );
    }

    /// With a session running the hand is the one the runtime reports, not the
    /// stand-in: this is the pose the player actually reads the run off.
    #[test]
    fn the_readout_rides_the_tracked_left_hand() {
        let (mut world, root, _) = world_with_readout();
        let hand = HandPose {
            translation: Vec3::new(-0.35, 1.28, -0.55),
            rotation: Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(0.25),
        };
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        let mut frame = XrFrame::default();
        frame.controller_poses.insert(
            XrTracker::Hand(XrHand::Left),
            XrPose {
                translation: hand.translation,
                rotation: hand.rotation,
            },
        );
        runtime.frame = Some(frame);
        world.insert_resource(runtime);

        update(&mut world);

        let (translation, rotation) = panel_pose(hand);
        let transform = *world.get::<Transform>(root).expect("a placed panel");
        assert!(
            (transform.translation - translation).length() < 1e-5,
            "the panel is on the hand the runtime reported: {:?}",
            transform.translation
        );
        assert!((transform.rotation * Vec3::Z - rotation * Vec3::Z).length() < 1e-4);
    }

    /// The desktop stand-in has no hand to track, so it puts one in front of the
    /// player — and that hand has to carry the readout where the eye can read it.
    #[test]
    fn the_stand_in_holds_the_readout_up_to_the_eye() {
        let rig = DesktopRig {
            yaw: 0.6,
            pitch: -0.2,
            pos: Vec3::new(0.3, EYE_HEIGHT, -0.4),
        };

        let (at, rotation) = panel_pose(desktop_hand(&rig));

        let head = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch);
        let face = rotation * Vec3::Z;
        let up = rotation * Vec3::Y;
        assert!(
            (face - head * Vec3::Z).length() < 1e-4,
            "the panel faces the eye: {face:?}"
        );
        assert!(
            (up - head * Vec3::Y).length() < 1e-4,
            "and its text is right way up: {up:?}"
        );
        let held = head.inverse() * (at - rig.pos);
        assert!(held.z < -0.2, "it is held out in front: {held:?}");
        assert!(held.x < -0.1, "off to the left of the view: {held:?}");
        assert!(held.y < -0.2, "and below the eye line: {held:?}");
    }

    /// Nothing to hang off, nothing to read: a session that has not reported the
    /// hand yet leaves the readout out of the way rather than parked in mid air.
    #[test]
    fn the_readout_is_hidden_without_a_hand_to_carry_it() {
        let (mut world, root, _) = world_with_readout();
        update(&mut world);
        assert!(visible(&world, root), "a hand carries it");
        assert_eq!(size_meters(&world, root), READOUT_METERS);

        world.remove_resource::<DesktopRig>();
        update(&mut world);

        assert!(
            !visible(&world, root),
            "with no hand at all the panel is not drawn"
        );
        assert_eq!(
            size_meters(&world, root),
            Vec2::ZERO,
            "and a panel nobody can see is not in a controller's way either"
        );

        world.insert_resource(DesktopRig::default());
        update(&mut world);
        assert!(visible(&world, root), "the hand brings it back");
        assert_eq!(size_meters(&world, root), READOUT_METERS);
    }
}
