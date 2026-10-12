//! The run's numbers and the game's controls, on the hand the gun is not in.
//!
//! They used to be one line of screen-space text across the top of the view. A
//! label glued to the player's face is the one thing in the game that cannot be
//! put down: it sits the same distance in front of the eye whatever they do, and
//! reading it costs them the field. The same numbers now ride the hand the gun
//! is not in — a panel in the play space that moves and turns exactly as that
//! hand does, held out in front of it, so the player raises the hand to read it
//! and lowers the hand to be rid of it.
//!
//! The panel is a world panel, the same kind of thing the menus are: a UI
//! subtree presented on a quad in the play space, drawn through the camera at
//! its size and distance with the depth test on. The desktop preview and the
//! headset resolve it the same way, so the layout is inspectable in the window.
//!
//! Nothing here decides anything: the numbers come from [`text`], the pose from
//! wherever that hand is, and the words from the game's [`Key`]s.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    I18nKey, LabelBuilder, PanelBuilder, Quat, TextAlign, Transform, Translated, UiNode,
    UiPresenter, UiText, Vec2, Vec3, Visibility, XrHand, XrRuntime,
};

use crate::game::aim::{other_hand, preferred_hand};
use crate::game::components::{CubePose, DesktopRig, Game};
use crate::game::hold::{grip_poses, hand_index, HandPose};
use crate::game::i18n::{self, Key};
use crate::game::tuning::*;
use crate::sim::options::Language;
use crate::sim::Sim;

/// The readout on the hand the gun is not in: the panel, and the line of the
/// run's numbers it wears.
#[derive(Resource)]
pub struct Readout {
    /// The panel itself: hidden whenever something else is the interface.
    root: Entity,
    /// The run's numbers: the round, the score and the run's own timer.
    numbers: Entity,
}

/// The run's numbers, as the panel puts them.
///
/// The panel is small enough that the player reads it in one glance, so there is
/// no room for a caption beside every number: each one carries its own. What is
/// not here is the point: no countdown to the end of the run, no name for the
/// window, no magazine and no state — the run lasts as long as the cube has
/// room, a volley is visible in the cube while it flies, and the gun is in the
/// player's own hand.
///
/// The timer counts *up*, from the moment the run starts, and it is the one
/// number on the panel that goes on rising while the player thinks: it is the
/// run's own clock (see [`Sim::run_secs`]), not a budget to spend.
pub fn text(sim: &Sim, language: Language) -> String {
    Key::Readout {
        round: sim.round,
        score: sim.score,
        secs: sim.run_secs.max(0.0) as u32,
    }
    .tr(language)
    .into_owned()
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

    let numbers = LabelBuilder::new("")
        .font_size(READOUT_FONT)
        .colored(READOUT_TEXT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                Vec2::new(READOUT_CANVAS.x, READOUT_ROW_HEIGHT),
                READOUT_LINE_Y,
            ),
            Some(root),
        );
    // The controls are static text, so the label wears its key and the engine's
    // i18n system keeps it in the player's language — including when they change
    // it while the game is running.
    let controls = LabelBuilder::new(i18n::tr(world, Key::Controls))
        .font_size(READOUT_HINT_FONT)
        .colored(READOUT_HINT_COLOR)
        .aligned(TextAlign::Center)
        .spawn(
            world,
            UiNode::bar(
                Vec2::new(READOUT_CANVAS.x, READOUT_HINT_HEIGHT),
                READOUT_HINT_Y,
            ),
            Some(root),
        );
    world.entity_mut(controls).insert(Translated(Key::Controls));
    Readout { root, numbers }
}

/// Put the panel on the hand carrying it, and write this frame's numbers onto it.
pub fn update(world: &mut World) {
    let Some((root, numbers)) = world
        .get_resource::<Readout>()
        .map(|readout| (readout.root, readout.numbers))
    else {
        return;
    };

    // The hand first: the readout exists where a hand does, and nowhere else.
    let hand = free_hand(world);
    if let Some(hand) = hand {
        let (mut translation, mut rotation) = panel_pose(hand);
        // The hand's pose is a play-space one; the room's own frame is what the
        // scene draws in, so the panel wears the rig's pose on top of it.
        if let Some(pose) = world.get_resource::<CubePose>().copied() {
            let (t, r) = pose.rig();
            translation = t + r * translation;
            rotation = r * rotation;
        }
        if let Some(mut transform) = world.get_mut::<Transform>(root) {
            transform.translation = translation;
            transform.rotation = rotation;
        }
    }
    set_shown(world, root, shown(world, hand));

    let content = text(&world.resource::<Game>().0, i18n::language_of(world));
    if let Some(mut text) = world.get_mut::<UiText>(numbers) {
        if text.content != content {
            text.content = content;
        }
    }
}

/// Whether the readout is part of the interface this frame.
///
/// It needs a hand to hang off, and it stands aside whenever a panel is the
/// interface — the title screen, the pause menu, the settings or the end of the
/// run — rather than being read through one. Those are exactly the frames a run
/// is not being played.
fn shown(world: &World, hand: Option<HandPose>) -> bool {
    hand.is_some() && super::flow::playing(world)
}

/// Where the hand that carries the readout is: the one the gun is not in, in the
/// play space. The grip pose when a session is driving the view, the desktop
/// stand-in when one is not.
///
/// `None` while a session is running but that hand has not been seen yet.
fn free_hand(world: &World) -> Option<HandPose> {
    let hand = other_hand(preferred_hand(world));
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);
    if tracked {
        return grip_poses(world)[hand_index(hand)];
    }
    world
        .get_resource::<DesktopRig>()
        .map(|rig| desktop_hand(rig, hand))
}

/// The hand the desktop stand-in holds up: the player's own, below the eye and
/// out to the side its arm is on, with the back of it turned toward the face,
/// which is the pose the readout is read in.
fn desktop_hand(rig: &DesktopRig, hand: XrHand) -> HandPose {
    let head = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch);
    let side = match hand {
        XrHand::Left => 1.0,
        XrHand::Right => -1.0,
    };
    HandPose {
        translation: rig.pos + head * (DESKTOP_HAND_OFFSET * Vec3::new(side, 1.0, 1.0)),
        rotation: head * Quat::from_rotation_x(DESKTOP_HAND_TILT),
    }
}

/// Where the panel goes, from the hand that carries it.
///
/// Both its place and its turn are read in the hand's own frame, so the panel
/// moves and turns exactly as the hand does: it is a readout held clear of the
/// hand, not a label that keeps turned to the player.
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
    use crate::game::components::PreferredHand;
    use crate::game::settings::SettingsPanel;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::{XrFrame, XrPose, XrSessionState, XrTracker};

    /// A world with everything the readout reads, and nothing that draws:
    /// enough to place the panel and write its numbers.
    fn world_with_readout() -> (World, Entity, Entity) {
        let mut world = World::new();
        let readout = spawn(&mut world);
        let (root, numbers) = (readout.root, readout.numbers);
        world.insert_resource(readout);
        world.insert_resource(Game(Sim::new(1)));
        world.insert_resource(PreferredHand::default());
        world.insert_resource(DesktopRig::default());
        world.insert_resource(SettingsPanel::default());
        world.insert_resource(crate::game::summary::Summary::default());
        // The readout is part of playing a run: the world it is read in has to
        // be one a run is being played in.
        world.insert_resource(crate::game::flow::Run::Playing);
        (world, root, numbers)
    }

    fn visible(world: &World, root: Entity) -> bool {
        !matches!(world.get::<Visibility>(root), Some(Visibility::Hidden))
    }

    fn size_meters(world: &World, root: Entity) -> Vec2 {
        world
            .get::<UiPresenter>(root)
            .and_then(|presenter| presenter.target.size_meters())
            .unwrap_or(Vec2::ZERO)
    }

    fn line_text(world: &World, entity: Entity) -> String {
        world
            .get::<UiText>(entity)
            .map(|text| text.content.clone())
            .unwrap_or_default()
    }

    /// Every line the panel is wearing, whatever entity is carrying it.
    fn panel_text(world: &mut World) -> Vec<String> {
        let mut query = QueryState::<&UiText>::new(world);
        query
            .iter(world)
            .map(|text| text.content.clone())
            .filter(|text| !text.is_empty())
            .collect()
    }

    #[test]
    fn the_readout_carries_the_run_and_nothing_else() {
        let sim = Sim::new(1);

        let line = text(&sim, Language::En);

        assert_eq!(
            line, "ROUND 1    SCORE 0    TIME 0:00",
            "the run's numbers, and no more"
        );
        assert!(
            !line.contains("AIM"),
            "the readout carries the run, not a readout of what the gun points at: {line}"
        );
        for gone in [
            "LEFT",
            "WINDOW",
            "BALLS",
            "READY",
            "IN FLIGHT",
            "NO GUN",
            "OVER",
        ] {
            assert!(
                !line.contains(gone),
                "the run has no countdown, no window, no magazine and no state to report: {line}"
            );
        }
    }

    /// The panel speaks whatever language the game is speaking.
    #[test]
    fn the_readout_is_written_in_the_language_the_player_picked() {
        let sim = Sim::new(1);

        assert_eq!(text(&sim, Language::Zh), "回合 1    得分 0    时间 0:00");
    }

    /// The timer is the run's own clock, counting up in `m:ss` from the moment
    /// the run started — a real duration, not a fraction of a round.
    #[test]
    fn the_readout_counts_the_run_up_as_a_clock() {
        let mut sim = Sim::new(1);
        sim.run_secs = 754.0;

        let line = text(&sim, Language::En);

        assert!(
            line.ends_with("TIME 12:34"),
            "twelve minutes thirty-four seconds reads as 12:34: {line}"
        );
    }

    /// What the panel wears is what the run says, and it says it in one line.
    #[test]
    fn the_run_s_numbers_are_written_onto_the_panel() {
        let (mut world, _, numbers) = world_with_readout();

        update(&mut world);

        let wanted = text(&world.resource::<Game>().0, Language::En);
        assert_eq!(line_text(&world, numbers), wanted);
        assert!(!wanted.is_empty());
    }

    /// The game's controls are on the panel, so a player who has been told
    /// nothing still knows what the three buttons do.
    #[test]
    fn the_panel_carries_the_game_s_controls() {
        let mut world = World::new();
        let readout = spawn(&mut world);

        let worn = panel_text(&mut world);

        assert!(
            worn.iter()
                .any(|text| text == &Key::Controls.tr(Language::En)),
            "the panel says what the buttons do: {worn:?}"
        );
        assert!(
            world
                .get::<UiText>(readout.numbers)
                .is_some_and(|text| text.font_size == Some(READOUT_FONT)),
            "and the run's numbers are still its biggest text"
        );
    }

    /// The panel wears the hand's own frame, so the readout turns with the wrist
    /// and the player reads it by raising the hand rather than by looking up.
    #[test]
    fn the_readout_hangs_off_the_hand_that_carries_it() {
        let (mut world, root, _) = world_with_readout();

        update(&mut world);

        let carried = desktop_hand(&DesktopRig::default(), XrHand::Left);
        let (translation, rotation) = panel_pose(carried);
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

    /// The readout is held in the hand, so the wrist turns it and swings it: it
    /// is not a label that keeps turned to the player.
    #[test]
    fn the_readout_turns_with_the_wrist() {
        let held = HandPose {
            translation: Vec3::new(-0.30, 1.25, -0.45),
            rotation: Quat::IDENTITY,
        };
        let rolled = HandPose {
            rotation: Quat::from_rotation_x(1.1) * Quat::from_rotation_z(-0.7),
            ..held
        };

        let (at, turn) = panel_pose(held);
        let (swung, turned) = panel_pose(rolled);

        assert!(
            (turned * Vec3::Z - turn * Vec3::Z).length() > 0.5,
            "the wrist turns the panel: {:?} vs {:?}",
            turn * Vec3::Z,
            turned * Vec3::Z
        );
        assert!(
            (swung - at).length() > 0.02,
            "and swings it about the hand: {swung:?} vs {at:?}"
        );
        assert!(
            (at - held.translation).length() >= READOUT_OFFSET.length() - 1e-5,
            "it is held clear of the hand: {:?}",
            at - held.translation
        );
    }

    /// With a session running the hand is the one the runtime reports, not the
    /// stand-in: this is the pose the player actually reads the run off.
    #[test]
    fn the_readout_rides_the_tracked_hand_the_gun_is_not_in() {
        let (mut world, root, _) = world_with_readout();
        let left = HandPose {
            translation: Vec3::new(-0.35, 1.28, -0.55),
            rotation: Quat::from_rotation_y(-0.5),
        };
        let right = HandPose {
            translation: Vec3::new(0.4, 1.31, -0.48),
            rotation: Quat::from_rotation_y(0.6),
        };
        let mut runtime = XrRuntime::default();
        runtime.state = XrSessionState::Focused;
        let mut frame = XrFrame::default();
        for (hand, pose) in [(XrHand::Left, left), (XrHand::Right, right)] {
            frame.controller_poses.insert(
                XrTracker::Hand(hand),
                XrPose {
                    translation: pose.translation,
                    rotation: pose.rotation,
                },
            );
        }
        runtime.frame = Some(frame);
        world.insert_resource(runtime);

        update(&mut world);

        let placed = |world: &World, hand: HandPose| {
            let (translation, rotation) = panel_pose(hand);
            let transform = *world.get::<Transform>(root).expect("a placed panel");
            (transform.translation - translation).length() < 1e-5
                && (transform.rotation * Vec3::Z - rotation * Vec3::Z).length() < 1e-4
        };
        assert!(
            placed(&world, left),
            "with the gun in the right hand the readout is on the left one"
        );

        world.insert_resource(PreferredHand(XrHand::Left));
        update(&mut world);

        assert!(
            placed(&world, right),
            "and swapping hands carries the readout with it"
        );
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

        let head = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch);
        for (hand, side) in [(XrHand::Left, -1.0), (XrHand::Right, 1.0)] {
            let (at, rotation) = panel_pose(desktop_hand(&rig, hand));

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
            assert!(
                held.x * side > 0.1,
                "the hand is out on the side it is on: {held:?}"
            );
            // The panel floats out past the stand-in's fingers, which point up
            // in the pose the window is read in, so it rides higher than the
            // hand it hangs off — but it stays below the eye.
            assert!(held.y < -0.1, "and below the eye line: {held:?}");
        }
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
