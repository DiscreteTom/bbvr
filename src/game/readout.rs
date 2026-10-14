//! The run's numbers and the game's controls, on both of the player's hands.
//!
//! They used to be one line of screen-space text across the top of the view. A
//! label glued to the player's face is the one thing in the game that cannot be
//! put down: it sits the same distance in front of the eye whatever they do, and
//! reading it costs them the field. The same numbers now ride the player's own
//! hands — a panel on each, in the play space, that moves and turns exactly as
//! the hand under it does, lying along the **inside of the wrist**: a watch worn
//! face-in, so the player turns a palm toward their face to read them and turns
//! it away to be rid of them.
//!
//! Both hands carry one, so which hand the answer is read off is the player's to
//! choose rather than the game's, and swapping the gun from one hand to the other
//! leaves both readouts where they are.
//!
//! Which way round a hand is is not the game's to decide: it comes from OpenXR's
//! grip pose, whose `X` is the ray normal to the palm, whose `-Y` is the way the
//! fingers point, and whose `-Z` runs from the little finger to the index finger.
//! The panel is turned to lie against the palm of that frame — its face
//! out of the palm's own side of the wrist, its top edge toward the fingers, and
//! its long edge along the hand's `Z`: the grip itself, the axis the fist closes
//! around. So a panel starts out parallel to the grip it is worn beside.
//!
//! On top of that it is rolled a little in its own plane (see [`READOUT_TILT`]),
//! so it meets a wrist turned palm-up part of the way rather than asking the arm
//! to turn further. The roll is signed per hand, so the two hands wear mirror
//! images of one panel rather than two copies of it — a pair of anything worn on
//! both wrists has to mirror, or one of them reads as fitted wrong.
//!
//! The panel is a world panel, the same kind of thing the menus are: a UI
//! subtree presented on a quad in the play space, drawn through the camera at
//! its size and distance with the depth test on. The desktop preview and the
//! headset resolve it the same way, so the layout is inspectable in the window.
//!
//! Nothing here decides anything: the numbers come from [`text`], the pose from
//! wherever that hand is, and every word — the controls, and the warning a
//! refused trigger puts up — from the game's [`Key`]s.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    I18nKey, LabelBuilder, PanelBack, PanelBuilder, Quat, TextAlign, Transform, Translated, UiNode,
    UiPresenter, UiTarget, UiText, Vec2, Vec3, Visibility, XrHand, XrRuntime,
};

use crate::game::components::{CubePose, DesktopRig, Game};
use crate::game::hold::{grip_poses, hand_index, HandPose};
use crate::game::i18n::{self, Key};
use crate::game::tuning::*;
use crate::sim::options::Language;
use crate::sim::{Event, Refusal, Sim};

/// The readouts on the player's hands: one panel per hand, and the line of the
/// run's numbers each of them wears.
#[derive(Resource)]
pub struct Readout {
    /// One per hand, indexed by [`hand_index`].
    hands: [HandReadout; 2],
    /// The warning a refused trigger just put up, standing in place of the
    /// run's numbers until it runs out.
    notice: Option<Notice>,
}

/// A warning on the readout, and how long it has left.
#[derive(Clone, Copy, Debug)]
struct Notice {
    key: Key,
    left: f32,
}

/// One hand's readout: the panel, and the run's numbers it wears.
#[derive(Clone, Copy, Debug)]
struct HandReadout {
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

/// Build both readouts, and leave them where the first frame puts them.
pub fn spawn(world: &mut World) -> Readout {
    let mut hands = Vec::with_capacity(2);
    for _ in [XrHand::Right, XrHand::Left] {
        hands.push(spawn_panel(world));
    }
    Readout {
        hands: hands.try_into().expect("one panel per hand"),
        notice: None,
    }
}

/// Take a refused trigger as a warning on both readouts, naming why the room
/// would not take the shot.
///
/// The red aim line already told the player the pull would be refused, before
/// they made it; this tells them what the red line meant. It stands in place of
/// the run's numbers for [`READOUT_NOTICE_SECS`], then they come back.
pub fn refuse(world: &mut World, reason: Refusal) {
    let key = match reason {
        Refusal::Inside => Key::RefusedInside,
        Refusal::Outside => Key::RefusedOutside,
    };
    let Some(mut readout) = world.get_resource_mut::<Readout>() else {
        return;
    };
    readout.notice = Some(Notice {
        key,
        left: READOUT_NOTICE_SECS,
    });
}

/// The frame's events, as the readout answers them: a refused trigger is the
/// one moment it has something to say beyond the run's numbers.
pub fn on_events(world: &mut World, events: &[Event]) {
    // The last refusal of the frame is the one the player just made, and the
    // one worth naming.
    let mut refusal = None;
    for event in events {
        if let Event::Refused { reason } = event {
            refusal = Some(*reason);
        }
    }
    if let Some(reason) = refusal {
        refuse(world, reason);
    }
}

/// One hand's panel: the backdrop, the line of the run's numbers, and the line
/// of the game's controls under them.
fn spawn_panel(world: &mut World) -> HandReadout {
    let root = world
        .spawn((
            // The canvas is worn face-in on the wrist, so the player turns its
            // back to themselves whenever they turn the palm away. A UI panel is
            // a card rather than a two-sided sheet, and this one's back is a
            // blank slate: the numbers are never shown mirrored.
            UiPresenter::panel(READOUT_CANVAS, READOUT_METERS).back(PanelBack::Fill(READOUT_BACK)),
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
    HandReadout { root, numbers }
}

/// Put a panel on each hand, and write this frame's numbers onto both.
pub fn update(world: &mut World, dt: f32) {
    let Some(hands) = world.get_resource::<Readout>().map(|readout| readout.hands) else {
        return;
    };

    // The hands first: a readout exists where a hand does, and nowhere else.
    let poses = hand_poses(world);
    for hand in [XrHand::Right, XrHand::Left] {
        let index = hand_index(hand);
        let panel = hands[index];
        if let Some(pose) = poses[index] {
            let (mut translation, mut rotation) = panel_pose(hand, pose);
            // The hand's pose is a play-space one; the room's own frame is what
            // the scene draws in, so the panel wears the rig's pose on top of it.
            if let Some(pose) = world.get_resource::<CubePose>().copied() {
                let (t, r) = pose.rig();
                translation = t + r * translation;
                rotation = r * rotation;
            }
            if let Some(mut transform) = world.get_mut::<Transform>(panel.root) {
                transform.translation = translation;
                transform.rotation = rotation;
            }
        }
        set_shown(world, panel.root, shown(world, poses[index].is_some()));
    }

    // The run's numbers, or the warning a refused trigger put up in their place.
    // The warning runs out on its own, and the numbers come back.
    let notice = tick_notice(world, dt);
    let language = i18n::language_of(world);
    let content = match notice {
        Some(key) => key.tr(language).into_owned(),
        None => text(&world.resource::<Game>().0, language),
    };
    let colour = if notice.is_some() {
        READOUT_NOTICE_COLOR
    } else {
        READOUT_TEXT_COLOR
    };
    for panel in hands {
        if let Some(mut text) = world.get_mut::<UiText>(panel.numbers) {
            if text.content != content {
                text.content = content.clone();
            }
            if text.color != Some(colour) {
                text.color = Some(colour);
            }
        }
    }
}

/// Count the notice down, and hand back the key it is wearing while it lasts.
fn tick_notice(world: &mut World, dt: f32) -> Option<Key> {
    let mut readout = world.resource_mut::<Readout>();
    let Some(mut notice) = readout.notice else {
        return None;
    };
    notice.left -= dt;
    if notice.left > 0.0 {
        readout.notice = Some(notice);
        return Some(notice.key);
    }
    readout.notice = None;
    None
}

/// Whether the readout is part of the interface this frame.
///
/// It needs a hand to hang off, and it stands aside whenever a panel is the
/// interface — the title screen, the pause menu, the settings or the end of the
/// run — rather than being read through one. Those are exactly the frames a run
/// is not being played.
fn shown(world: &World, carried: bool) -> bool {
    carried && super::flow::playing(world)
}

/// Where each hand is in the play space this frame: index 0 is the right hand,
/// 1 the left. The grip pose when a session is driving the view, the desktop
/// stand-in when one is not.
///
/// A hand reads as `None` while a session is driving the view but has not
/// reported it yet.
fn hand_poses(world: &World) -> [Option<HandPose>; 2] {
    let tracked = world
        .get_resource::<XrRuntime>()
        .map(|runtime| runtime.is_running())
        .unwrap_or(false);
    if tracked {
        return grip_poses(world);
    }
    match world.get_resource::<DesktopRig>() {
        Some(rig) => [XrHand::Right, XrHand::Left].map(|hand| Some(desktop_hand(rig, hand))),
        None => [None, None],
    }
}

/// The hand the desktop stand-in holds up: the player's own, below the eye and
/// out to the side its arm is on, wearing the pose the readout is read in — the
/// palm turned toward the face and the fingers up, as a watch worn face-in is
/// read — which is the panel's own turn on a hand, so the panel it carries faces
/// the eye.
fn desktop_hand(rig: &DesktopRig, hand: XrHand) -> HandPose {
    let head = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch);
    let side = match hand {
        XrHand::Left => 1.0,
        XrHand::Right => -1.0,
    };
    HandPose {
        translation: rig.pos + head * (DESKTOP_HAND_OFFSET * Vec3::new(side, 1.0, 1.0)),
        rotation: head * panel_turn(hand),
    }
}

/// Which way the panel faces in the hand's own frame: out of the **palm**, so the
/// readout rides the inside of the wrist — a watch worn face-in — rather than the
/// back of the hand.
///
/// OpenXR's grip pose puts the ray normal to the palm on the hand's own `X`,
/// pointing away from the left hand's palm and into the right hand's, so the
/// palm's own side is `+X` on the left hand and `-X` on the right. This is the
/// axis the panel's face comes out of, and the side it floats off the skin on.
fn palm_side(hand: XrHand) -> f32 {
    match hand {
        XrHand::Left => 1.0,
        XrHand::Right => -1.0,
    }
}

/// The turn the panel starts from in the hand's own frame: its face out of the
/// palm, so it lies against the inside of the wrist; its top edge toward the
/// fingers; and its long edge along the hand's own `Z`.
///
/// A half turn about the diagonal of the palm's own plane does both at once. The
/// panel would otherwise face the hand's own `+Y` — an axis in the plane of the
/// palm, which stands the panel across the wrist instead of along it — and the
/// turn brings its face out along the palm's own axis ([`palm_side`]) and its top
/// edge round to the way the fingers point, the grip pose's `-Y`. The grip pose's
/// `Z` is the grip itself — the axis the curled fingers close around — so the
/// panel's long edge ends up along the handle it is worn beside, which is the same
/// direction the gun's own grip runs. [`panel_roll`] turns the panel within that
/// plane from there.
fn panel_turn(hand: XrHand) -> Quat {
    let axis = Vec3::new(1.0, 0.0, palm_side(hand)).normalize();
    Quat::from_axis_angle(axis, core::f32::consts::PI)
}

/// How far the panel is rolled in its own plane, in radians, signed so that the
/// pair stay mirror images: counter-clockwise as the player reads the left hand's
/// panel, clockwise the right hand's. Both start from their long edge along the
/// grip ([`panel_turn`]), and the roll turns them the opposite ways from there.
fn panel_roll(hand: XrHand) -> f32 {
    match hand {
        XrHand::Left => READOUT_TILT,
        XrHand::Right => -READOUT_TILT,
    }
}

/// Where the panel's centre floats, in the hand's own frame: a hair off the palm,
/// and a little way **down the hand** toward the wrist, so the panel sits on the
/// inside of the wrist rather than out over the palm.
fn panel_offset(hand: XrHand) -> Vec3 {
    Vec3::new(
        READOUT_SKIN_GAP * palm_side(hand),
        READOUT_DOWN_THE_HAND,
        0.0,
    )
}

/// Where the panel goes, from the hand that carries it.
///
/// Both its place and its turn are read in the hand's own frame, so the panel
/// moves and turns exactly as the hand does: it is a readout held a hair off the
/// palm and lying along the inside of the wrist, not a label that keeps turned to
/// the player.
fn panel_pose(carrier: XrHand, hand: HandPose) -> (Vec3, Quat) {
    (
        hand.translation + hand.rotation * panel_offset(carrier),
        hand.rotation * panel_turn(carrier) * Quat::from_rotation_z(panel_roll(carrier)),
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
        // Only the canvas' size changes: the panel's back has to survive being
        // stood down and brought back.
        presenter.target = UiTarget::panel(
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

    /// One 60 Hz frame, which is what the tests step the readout by.
    const FRAME: f32 = 1.0 / 60.0;

    /// A world with everything the readout reads, and nothing that draws:
    /// enough to place the panels and write their numbers.
    fn world_with_readout() -> World {
        let mut world = World::new();
        let readout = spawn(&mut world);
        world.insert_resource(readout);
        world.insert_resource(Game(Sim::new(1)));
        world.insert_resource(PreferredHand::default());
        world.insert_resource(DesktopRig::default());
        world.insert_resource(SettingsPanel::default());
        world.insert_resource(crate::game::summary::Summary::default());
        // The readout is part of playing a run: the world it is read in has to
        // be one a run is being played in.
        world.insert_resource(crate::game::flow::Run::Playing);
        world
    }

    /// The panels, in hand order: index 0 is the right hand's.
    fn panels(world: &World) -> [HandReadout; 2] {
        world.resource::<Readout>().hands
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

    /// What the panels wear is what the run says, and it says it in one line.
    #[test]
    fn the_run_s_numbers_are_written_onto_the_panel() {
        let mut world = world_with_readout();

        update(&mut world, FRAME);

        let wanted = text(&world.resource::<Game>().0, Language::En);
        for panel in panels(&world) {
            assert_eq!(line_text(&world, panel.numbers), wanted);
        }
        assert!(!wanted.is_empty());
    }

    /// The game's controls are on the panels, so a player who has been told
    /// nothing still knows what the three buttons do — and both hands get a
    /// panel of their own rather than sharing one.
    #[test]
    fn the_panel_carries_the_game_s_controls() {
        let mut world = World::new();
        let readout = spawn(&mut world);

        let worn = panel_text(&mut world);

        assert_eq!(
            worn.iter()
                .filter(|text| *text == &Key::Controls.tr(Language::En))
                .count(),
            2,
            "a panel per hand says what the buttons do: {worn:?}"
        );
        for panel in readout.hands {
            assert!(
                world
                    .get::<UiText>(panel.numbers)
                    .is_some_and(|text| text.font_size == Some(READOUT_FONT)),
                "and the run's numbers are still its biggest text"
            );
        }
        assert_ne!(
            readout.hands[0].root, readout.hands[1].root,
            "the hands wear two panels, not one"
        );
    }

    /// Turning the palm away must not show the numbers mirrored: a readout's
    /// back is a blank panel. A world panel is a card, so its back is the
    /// engine's own `PanelBack::Fill`, not a second mesh hung behind it.
    #[test]
    fn the_readout_s_back_is_a_blank_panel() {
        let mut world = world_with_readout();

        for panel in panels(&world) {
            assert_eq!(
                world.get::<UiPresenter>(panel.root).expect("a panel").back,
                PanelBack::Fill(READOUT_BACK),
                "the back is a blank slate, not the numbers mirrored"
            );
        }

        // Standing a readout down (a menu is up) and bringing it back has to
        // keep the back: `set_shown` rewrites the presenter's target.
        let root = panels(&world)[0].root;
        set_shown(&mut world, root, false);
        set_shown(&mut world, root, true);
        assert_eq!(
            world.get::<UiPresenter>(root).expect("a panel").back,
            PanelBack::Fill(READOUT_BACK),
            "and it survives being stood down and brought back"
        );
    }

    /// Each panel wears its own hand's frame, so the readouts turn with the wrists
    /// and the player reads one by raising that hand rather than by looking up.
    #[test]
    fn the_readout_hangs_off_the_hand_that_carries_it() {
        let mut world = world_with_readout();

        update(&mut world, FRAME);

        let rig = DesktopRig::default();
        for hand in [XrHand::Right, XrHand::Left] {
            let panel = panels(&world)[hand_index(hand)];
            let (translation, rotation) = panel_pose(hand, desktop_hand(&rig, hand));
            let transform = *world.get::<Transform>(panel.root).expect("a placed panel");
            assert!(
                (transform.translation - translation).length() < 1e-5,
                "{hand:?}: the panel sits on its own hand: {:?} vs {translation:?}",
                transform.translation
            );
            assert!(
                (transform.rotation * Vec3::Z - rotation * Vec3::Z).length() < 1e-4,
                "{hand:?}: and wears that hand's turn: {:?}",
                transform.rotation
            );
        }
    }

    /// The panel lies along the inside of the wrist with its long edge along the
    /// grip, so the readout is read by turning the palm up rather than by turning
    /// the hand edge on, and it starts out parallel to the handle the hand is
    /// closed around — the direction the gun's own grip runs.
    ///
    /// The grip pose's own frame decides those directions: `X` is the ray normal
    /// to the palm, `-Y` is the way the fingers point, and `-Z` runs from the
    /// little finger to the index finger. A panel facing the hand's `+Y` lies in
    /// the plane of the palm and so stands across the wrist, which is the bug this
    /// guards. The roll the panel then wears ([`panel_roll`]) turns it within that
    /// plane, so it is taken back out here: the plane is what this test is about.
    #[test]
    fn the_readout_lies_along_the_inside_of_the_wrist() {
        let held = HandPose {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
        };

        for (hand, palm) in [(XrHand::Left, Vec3::X), (XrHand::Right, Vec3::NEG_X)] {
            let (at, rolled) = panel_pose(hand, held);
            let turn = rolled * Quat::from_rotation_z(-panel_roll(hand));

            let face = turn * Vec3::Z;
            let up = turn * Vec3::Y;
            let across = turn * Vec3::X;

            assert!(
                (face - palm).length() < 1e-4,
                "{hand:?}: the panel's face comes out of the palm: {face:?}"
            );
            assert!(
                up.dot(palm).abs() < 1e-4 && across.dot(palm).abs() < 1e-4,
                "{hand:?}: and the rest of it lies in the plane of the wrist: {up:?} {across:?}"
            );
            assert!(
                (up - Vec3::NEG_Y).length() < 1e-4,
                "{hand:?}: its top edge runs toward the fingers: {up:?}"
            );
            assert!(
                across.z.abs() > 1.0 - 1e-4,
                "{hand:?}: and its long edge runs along the grip: {across:?}"
            );
            assert!(
                at.dot(palm) > 0.0 && at.dot(palm) <= READOUT_SKIN_GAP + 1e-5,
                "{hand:?}: kept close to the skin, off the palm: {at:?}"
            );
            assert!(
                (at.y - READOUT_DOWN_THE_HAND).abs() < 1e-5,
                "{hand:?}: and only a little way down the hand toward the wrist: {at:?}"
            );
        }
    }

    /// The two panels are mirror images of each other: one hand held where its
    /// twin would be, mirrored, wears its panel in the mirrored place and at the
    /// mirrored turn. A wrist worn device has to be symmetric this way, or the two
    /// hands read as two different fittings.
    #[test]
    fn the_two_panels_are_mirror_images() {
        let mirror = glam::Mat3::from_diagonal(Vec3::new(-1.0, 1.0, 1.0));
        let left = HandPose {
            translation: Vec3::new(-0.30, 1.25, -0.45),
            rotation: Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-0.2),
        };
        let right = HandPose {
            translation: mirror * left.translation,
            rotation: Quat::from_mat3(&(mirror * glam::Mat3::from_quat(left.rotation) * mirror)),
        };

        let (at, turn) = panel_pose(XrHand::Left, left);
        let (at_mirrored, turn_mirrored) = panel_pose(XrHand::Right, right);

        assert!(
            (at_mirrored - mirror * at).length() < 1e-4,
            "mirrored hands wear their panels in mirrored places: {at_mirrored:?} vs {:?}",
            mirror * at
        );
        let want_turn = Quat::from_mat3(&(mirror * glam::Mat3::from_quat(turn) * mirror));
        assert!(
            (turn_mirrored * Vec3::Z - want_turn * Vec3::Z).length() < 1e-4
                && (turn_mirrored * Vec3::Y - want_turn * Vec3::Y).length() < 1e-4,
            "and in the mirrored turn: {turn_mirrored:?} vs {want_turn:?}"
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

        let (at, turn) = panel_pose(XrHand::Left, held);
        let (swung, turned) = panel_pose(XrHand::Left, rolled);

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
            (at - held.translation).length()
                >= Vec3::new(READOUT_SKIN_GAP, READOUT_DOWN_THE_HAND, 0.0).length() - 1e-5,
            "it is held clear of the hand: {:?}",
            at - held.translation
        );
    }

    /// With a session running the hands are the ones the runtime reports, not the
    /// stand-in: this is the pose the player actually reads the run off. Each
    /// hand carries its own panel, so which of them holds the gun moves neither.
    #[test]
    fn the_readout_rides_both_tracked_hands() {
        let mut world = world_with_readout();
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

        update(&mut world, FRAME);

        let placed = |world: &World, hand: XrHand, pose: HandPose| {
            let panel = panels(world)[hand_index(hand)];
            let (translation, rotation) = panel_pose(hand, pose);
            let transform = *world.get::<Transform>(panel.root).expect("a placed panel");
            (transform.translation - translation).length() < 1e-5
                && (transform.rotation * Vec3::Z - rotation * Vec3::Z).length() < 1e-4
        };
        assert!(
            placed(&world, XrHand::Left, left),
            "the left hand carries its own readout"
        );
        assert!(
            placed(&world, XrHand::Right, right),
            "and the right hand carries another"
        );

        world.insert_resource(PreferredHand(XrHand::Left));
        update(&mut world, FRAME);

        assert!(
            placed(&world, XrHand::Left, left) && placed(&world, XrHand::Right, right),
            "and swapping the gun's hand moves neither readout"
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
            let carried = desktop_hand(&rig, hand);
            let (at, rotation) = panel_pose(hand, carried);

            let face = rotation * Vec3::Z;
            let up = rotation * Vec3::Y;
            assert!(
                (face - head * Vec3::Z).length() < 1e-4,
                "the panel faces the eye: {face:?}"
            );
            // The eye is the one frame that can name the roll's way round: the
            // panel's top edge tips the way that hand wears it, so the left hand's
            // panel rolls counter-clockwise as the player reads it and the right
            // hand's clockwise — a mirrored pair, not two copies.
            let roll = panel_roll(hand);
            let rolled = head * Vec3::new(-roll.sin(), roll.cos(), 0.0);
            assert!(
                (up - rolled).length() < 1e-4,
                "{hand:?}: the panel reads rolled the way the pair mirrors: {up:?} vs {rolled:?}"
            );
            let palm = carried.rotation * (Vec3::X * palm_side(hand));
            assert!(
                (palm - head * Vec3::Z).length() < 1e-4,
                "the hand it hangs off wears the reading pose, palm to the eye: {palm:?}"
            );
            let held = head.inverse() * (at - rig.pos);
            assert!(held.z < -0.2, "it is held out in front: {held:?}");
            assert!(
                held.x * side > 0.1,
                "the hand is out on the side it is on: {held:?}"
            );
            // The panel rides the inside of the wrist, which in the pose the window
            // is read in lies between the eye and the hand it hangs off: it sits a
            // hair in front of the hand — and stays below the eye.
            assert!(held.y < -0.1, "and below the eye line: {held:?}");
        }
    }

    /// Nothing to hang off, nothing to read: a session that has not reported a
    /// hand yet leaves that hand's readout out of the way rather than parked in
    /// mid air.
    #[test]
    fn the_readout_is_hidden_without_a_hand_to_carry_it() {
        let mut world = world_with_readout();
        update(&mut world, FRAME);
        for panel in panels(&world) {
            assert!(visible(&world, panel.root), "a hand carries it");
            assert_eq!(size_meters(&world, panel.root), READOUT_METERS);
        }

        world.remove_resource::<DesktopRig>();
        update(&mut world, FRAME);

        for panel in panels(&world) {
            assert!(
                !visible(&world, panel.root),
                "with no hand at all the panel is not drawn"
            );
            assert_eq!(
                size_meters(&world, panel.root),
                Vec2::ZERO,
                "and a panel nobody can see is not in a controller's way either"
            );
        }

        world.insert_resource(DesktopRig::default());
        update(&mut world, FRAME);
        for panel in panels(&world) {
            assert!(visible(&world, panel.root), "the hands bring them back");
            assert_eq!(size_meters(&world, panel.root), READOUT_METERS);
        }
    }

    /// A refused trigger says why on the panel: the run's numbers give way to
    /// the warning for a moment, then come back. The red aim line is the answer
    /// *before* the pull; this is the answer to the pull itself.
    #[test]
    fn a_refused_trigger_warns_on_the_panel_and_then_the_numbers_come_back() {
        let mut world = world_with_readout();
        update(&mut world, FRAME);
        let numbers = line_text(&world, panels(&world)[0].numbers);

        on_events(
            &mut world,
            &[Event::Refused {
                reason: Refusal::Inside,
            }],
        );
        update(&mut world, FRAME);

        let warning = line_text(&world, panels(&world)[0].numbers);
        assert_eq!(
            warning,
            Key::RefusedInside.tr(Language::En),
            "the warning names why the shot was refused"
        );
        assert_ne!(
            warning, numbers,
            "and it stands in place of the run's numbers"
        );
        for panel in panels(&world) {
            assert_eq!(
                line_text(&world, panel.numbers),
                warning,
                "both hands carry the same warning"
            );
            assert_eq!(
                world
                    .get::<UiText>(panel.numbers)
                    .and_then(|text| text.color),
                Some(READOUT_NOTICE_COLOR),
                "worn in the refused red, the same colour as the aim line"
            );
        }

        // The warning runs out on its own, and the numbers come back.
        let mut elapsed = FRAME;
        while elapsed <= READOUT_NOTICE_SECS + FRAME {
            update(&mut world, FRAME);
            elapsed += FRAME;
        }
        for panel in panels(&world) {
            assert_eq!(
                line_text(&world, panel.numbers),
                numbers,
                "the run's numbers come back when the warning runs out"
            );
            assert_eq!(
                world
                    .get::<UiText>(panel.numbers)
                    .and_then(|text| text.color),
                Some(READOUT_TEXT_COLOR),
                "and the panel goes back to its own colour"
            );
        }
    }

    /// Each way the room refuses a shot gets its own words, so the player reads
    /// what to do rather than only that nothing happened.
    #[test]
    fn the_two_refusals_say_two_different_things() {
        let outside = Key::RefusedOutside.tr(Language::En);
        let inside = Key::RefusedInside.tr(Language::En);
        assert_ne!(outside, inside, "the two refusals are not the same words");

        let mut world = world_with_readout();
        refuse(&mut world, Refusal::Outside);
        update(&mut world, FRAME);
        assert_eq!(line_text(&world, panels(&world)[0].numbers), outside);

        refuse(&mut world, Refusal::Inside);
        update(&mut world, FRAME);
        assert_eq!(line_text(&world, panels(&world)[0].numbers), inside);
    }
}
