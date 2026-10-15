//! The run's numbers and the game's controls, on both of the player's hands.
//!
//! They used to be one line of screen-space text across the top of the view. A
//! label glued to the player's face is the one thing in the game that cannot be
//! put down: it sits the same distance in front of the eye whatever they do, and
//! reading it costs them the field. The same numbers now ride the player's own
//! hands — a panel on each, in the play space, that moves and turns exactly as
//! the hand under it does, standing in the **web between the thumb and the index
//! finger**: the crook a fist closed around the gun's grip leaves open, and the
//! one place on a hand that looks back at the player holding it. So the run is
//! read off the hand that is already holding the gun, with no wrist turned for
//! it — a glance down, and the numbers are there.
//!
//! Both hands carry one, so which hand the answer is read off is the player's to
//! choose rather than the game's, and swapping the gun from one hand to the other
//! leaves both readouts where they are.
//!
//! Which way round a hand is is not the game's to decide: it comes from OpenXR's
//! grip pose, whose `X` is the ray normal to the palm, whose `-Y` is the way the
//! fingers point, and whose `-Z` runs from the little finger to the index finger.
//! A panel in the plane of that hand — out of the palm, like a watch worn
//! face-in, or out of the back of the hand — faces along the grip rather than
//! back at the player: on the hand holding the gun it looks out across the
//! barrel, and its long edge runs down the barrel, so its line of numbers would
//! have to be read edge-on and sideways. This panel covers that plane instead:
//! its face comes back along the hand's own `+Y`, its top edge runs up the hand
//! toward the index finger (`-Z`), and its long edge runs across the hand (`X`),
//! so the line reads the way a line in front of the eye does.
//!
//! It then leans **the way the counter on the gun leans** (see
//! [`MAGAZINE_NUMBER_TILT`]): the same tilt, read off the same hand, so the run's
//! numbers and the balls left in the gun read together rather than at two
//! different angles. It stands clear of the barrel the gun is drawn with (see
//! [`READOUT_WEB_UP`]).
//!
//! Each panel follows the hand it is worn on, for its place *and* its tilt: it
//! stands in that hand's web, and it leans the way a counter on *that* hand's wand
//! would — the tilt the counter on the gun wears ([`MAGAZINE_NUMBER_TILT`]), worn
//! off the hand's own aim pose. So the panel on the hand holding the gun leans
//! exactly like the counter beside it, and the other hand's panel leans the same
//! way about its own wand rather than turning with its neighbour.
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
    UiPresenter, UiTarget, UiText, Vec2, Vec3, Visibility, XrHand, XrRuntime, XrTracker,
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
            // The canvas faces the player from the web, so they turn its back to
            // themselves whenever they turn the hand over. A UI panel is a card
            // rather than a two-sided sheet, and this one's back is a blank
            // slate: the numbers are never shown mirrored.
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
    let aims = aim_poses(world);
    // The readout is the run's own, so it fades with the run: a panel coming in
    // takes the numbers away with the field it stands over (see
    // [`super::fade`]).
    let alpha = super::fade::run_alpha(world);
    for hand in [XrHand::Right, XrHand::Left] {
        let index = hand_index(hand);
        let panel = hands[index];
        if let Some(pose) = poses[index] {
            // Both the place and the tilt are this hand's own: the panel rides the
            // web the hand wears, and leans with that hand's wand (see
            // [`panel_turn`]).
            let mut translation = panel_pose(pose);
            let mut rotation = panel_turn(aims[index].unwrap_or(pose.rotation));
            // Both of those are play-space ones; the room's own frame is what the
            // scene draws in, so the panel wears the rig's pose on top of them.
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
        set_shown(
            world,
            panel.root,
            shown(poses[index].is_some(), alpha),
            alpha,
        );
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

/// Whether the readout is drawn this frame.
///
/// It needs a hand to hang off, and it is part of the *run* rather than of the
/// panel standing over it: it stands aside with the rest of the run, and only
/// once the run is not drawn at all (see [`super::fade`]). A paused run is still
/// drawn — the pause menu stands over it rather than in its place — so the
/// numbers stay readable while the player decides.
fn shown(carried: bool, alpha: f32) -> bool {
    carried && alpha > 0.0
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
/// out to the side its arm is on, **holding the wand the way the gun hand holds
/// it** — the handle pointing the way the player is looking, the palm turned in
/// toward the other hand, the fingers wrapped down the far side of the grip —
/// which is the pose the readout is read in, so the panel it carries faces the
/// eye.
///
/// That pose is the head's own frame, except for the hand's place: the grip pose
/// of a hand on a wand pointing where the player looks has its `-Z` down the way
/// they are looking and its `+Y` up. Both hands wear it, because the two hands'
/// grip poses are mirror images of each other and this turn is the same on
/// either.
fn desktop_hand(rig: &DesktopRig, hand: XrHand) -> HandPose {
    let head = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch);
    let side = match hand {
        XrHand::Left => 1.0,
        XrHand::Right => -1.0,
    };
    HandPose {
        translation: rig.pos + head * (DESKTOP_HAND_OFFSET * Vec3::new(side, 1.0, 1.0)),
        rotation: head,
    }
}

/// Where the panel's centre stands, from the hand that carries it: the hand's own
/// place, in the play space.
///
/// The **place** is the hand's: the web between the thumb and the index finger, a
/// hair off the grip ([`panel_offset`]), so the panel moves with the hand and
/// swings as the wrist does. The **turn** is not the hand's — see [`panel_turn`].
fn panel_pose(hand: HandPose) -> Vec3 {
    hand.translation + hand.rotation * panel_offset()
}

/// The turn the panel wears, from the wand of the hand carrying it: **the turn the
/// counter on the gun wears** ([`MAGAZINE_NUMBER_TILT`]).
///
/// The counter is a child of the gun, so it is turned by the gun's pose and then
/// by that tilt. A panel is worn on a *hand*, so it is turned by that hand's own
/// **aim** pose — the wand down the way that hand points — and then by the same
/// tilt: the panel on the hand holding the gun leans exactly like the counter that
/// is really there, and the other hand's panel leans that way about its own wand.
/// Each panel follows the hand it is worn on and neither follows the other.
///
/// The tilt cannot be written in the *grip* frame instead: a runtime puts a base
/// transform between a hand's grip pose and its aim pose, per controller profile,
/// and a tilt written in the grip frame is leaned off from the counter by that
/// much — which left the panel square to the grip while the counter a few
/// centimetres away looked right. Wearing the aim pose outright settles it: that
/// base transform is the runtime's own and is never written down here.
fn panel_turn(facing: Quat) -> Quat {
    facing * Quat::from_rotation_x(MAGAZINE_NUMBER_TILT)
}

/// Each hand's aim pose as a turn, in the play space: index 0 is the right hand, 1
/// the left. `None` where no session is driving the view — the desktop stand-in —
/// or where that hand's wand has not been reported yet; the hand's own pose stands
/// in for it then.
fn aim_poses(world: &World) -> [Option<Quat>; 2] {
    let Some(frame) = world
        .get_resource::<XrRuntime>()
        .and_then(|runtime| runtime.frame())
    else {
        return [None, None];
    };
    let aim = |hand: XrHand| {
        frame
            .controller_aim
            .get(&XrTracker::Hand(hand))
            .map(|pose| pose.rotation)
    };
    [aim(XrHand::Right), aim(XrHand::Left)]
}

/// Where the panel's centre stands, in the hand's own frame: out past the palm's
/// centre toward the finger bases, and a little way up the hand.
///
/// That is the **web between the thumb and the index finger** — the crook the
/// gun's grip sits in, and the one place on a hand holding the gun that looks
/// back at the player. It is centred across the hand, and it stands clear of the
/// barrel the gun is drawn with: the panel is off the line the wand runs along
/// (`-Z`, out past the palm's centre) by as much as the web is up the hand.
fn panel_offset() -> Vec3 {
    Vec3::new(0.0, READOUT_WEB_UP, -READOUT_WEB_OUT)
}

/// Draw the panel at `alpha` or stand it down, without touching a frame that
/// changes nothing: the flag is propagated down the subtree when it does change.
///
/// Standing down takes the panel's physical size away with its visibility. An
/// invisible panel still answers a controller's ray, and the readout is not
/// something to be read through when a menu is up in front of it — a menu the
/// panel swallowed the pointer for would simply not respond.
fn set_shown(world: &mut World, root: Entity, shown: bool, alpha: f32) {
    if shown {
        super::fade::apply(world, root, alpha);
    }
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
        set_shown(&mut world, root, false, 0.0);
        set_shown(&mut world, root, true, 1.0);
        assert_eq!(
            world.get::<UiPresenter>(root).expect("a panel").back,
            PanelBack::Fill(READOUT_BACK),
            "and it survives being stood down and brought back"
        );
    }

    /// Each panel rides its own hand, for its place and its lean alike.
    #[test]
    fn the_readout_hangs_off_the_hand_that_carries_it() {
        let mut world = world_with_readout();

        update(&mut world, FRAME);

        let rig = DesktopRig::default();
        for hand in [XrHand::Right, XrHand::Left] {
            let panel = panels(&world)[hand_index(hand)];
            let carried = desktop_hand(&rig, hand);
            let translation = panel_pose(carried);
            let transform = *world.get::<Transform>(panel.root).expect("a placed panel");
            assert!(
                (transform.translation - translation).length() < 1e-5,
                "{hand:?}: the panel sits on its own hand: {:?} vs {translation:?}",
                transform.translation
            );
            assert!(
                (transform.rotation * Vec3::Z - panel_turn(carried.rotation) * Vec3::Z).length()
                    < 1e-4,
                "{hand:?}: and leans with the wand that hand is on: {:?}",
                transform.rotation
            );
        }
    }

    /// The panel stands in the web, flipped up out of the hand's own plane with
    /// its face looking back toward the player: the line of numbers is read off
    /// the hand that is holding the gun, with no wrist turned for it, and the line
    /// runs across the hand rather than down it.
    ///
    /// The grip pose's own frame decides those directions: `X` is the ray normal
    /// to the palm, `-Y` is the way the fingers point, and `-Z` runs from the
    /// little finger to the index finger, the axis a hand closed around the grip
    /// wraps. A panel in the plane of the hand — its face out of the palm, or out
    /// of the back of the hand, as a watch worn either way round would be — faces
    /// out across the grip instead: that is the bug this guards.
    #[test]
    fn the_readout_stands_in_the_web_looking_back_at_the_player() {
        let held = HandPose {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
        };

        let at = panel_pose(held);
        // No wand reported for this hand, so the panel leans the counter's tilt on
        // the hand's own pose.
        let turn = panel_turn(held.rotation);

        // The face leans the way the counter on the gun leans
        // ([`MAGAZINE_NUMBER_TILT`]): up and back along the hand, read off the same
        // hand while the gun is being held.
        let face = turn * Vec3::Z;
        let leaning = Quat::from_rotation_x(MAGAZINE_NUMBER_TILT) * Vec3::Z;
        assert!(
            (face - leaning).length() < 1e-4,
            "the panel leans with the counter on the gun: {face:?} vs {leaning:?}"
        );
        assert!(
            face.y > 0.5 && face.z > 0.5,
            "and that lean looks up the hand toward the eye: {face:?}"
        );
        // Its long edge runs across the hand, and its top edge stands up the hand
        // toward the index finger's own side: the line reads like a line in front
        // of the eye.
        let up = turn * Vec3::Y;
        let across = turn * Vec3::X;
        assert!(
            up.y > 0.5 && up.z < -0.2 && across.x > 0.9,
            "its top edge stands up the hand and its line runs across it: {up:?} {across:?}"
        );
        // It stands in the web: out past the palm's centre toward the finger
        // bases, and up the hand clear of the line the wand runs along.
        assert!(
            (at.y - READOUT_WEB_UP).abs() < 1e-5
                && (at.z + READOUT_WEB_OUT).abs() < 1e-5
                && at.x.abs() < 1e-5,
            "the panel is centred in the web: {at:?}"
        );
    }

    /// The two panels stand in mirrored places: one hand held where its twin would
    /// be, mirrored, carries its panel in the mirrored place.
    #[test]
    fn the_two_panels_stand_in_mirrored_places() {
        let mirror = glam::Mat3::from_diagonal(Vec3::new(-1.0, 1.0, 1.0));
        let left = HandPose {
            translation: Vec3::new(-0.30, 1.25, -0.45),
            rotation: Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-0.2),
        };
        let right = HandPose {
            translation: mirror * left.translation,
            rotation: Quat::from_mat3(&(mirror * glam::Mat3::from_quat(left.rotation) * mirror)),
        };

        let at = panel_pose(left);
        let at_mirrored = panel_pose(right);

        assert!(
            (at_mirrored - mirror * at).length() < 1e-4,
            "mirrored hands wear their panels in mirrored places: {at_mirrored:?} vs {:?}",
            mirror * at
        );
    }

    /// The readout is held in the hand, so the wrist swings it about — and the lean
    /// it wears is the counter's tilt, worn off the wand that hand points: the
    /// wand's own turn leans the panel by that much on top.
    #[test]
    fn the_wrist_swings_the_readout_and_its_wand_leans_it() {
        let held = HandPose {
            translation: Vec3::new(-0.30, 1.25, -0.45),
            rotation: Quat::IDENTITY,
        };
        let rolled = HandPose {
            rotation: Quat::from_rotation_x(1.1) * Quat::from_rotation_z(-0.7),
            ..held
        };

        let at = panel_pose(held);
        let swung = panel_pose(rolled);

        assert!(
            (swung - at).length() > 0.02,
            "and swings it about the hand: {swung:?} vs {at:?}"
        );
        assert!(
            (at - held.translation).length() >= READOUT_WEB_OUT - 1e-5,
            "it is held clear of the hand: {:?}",
            at - held.translation
        );
        // The turn takes the hand's own wand, so a wand turned by any amount leans
        // the panel by that much on top of the counter's own tilt.
        let wand = Quat::from_rotation_x(0.3);
        let leaning = Quat::from_axis_angle(Vec3::X, 0.3 + MAGAZINE_NUMBER_TILT) * Vec3::Z;
        assert!(
            (panel_turn(wand) * Vec3::Z - leaning).length() < 1e-4,
            "the panel's tilt is the counter's, worn off that hand's wand: {:?} vs {leaning:?}",
            panel_turn(wand) * Vec3::Z
        );
    }

    /// With a session running the hands are the ones the runtime reports, not the
    /// stand-in: this is the pose the player actually reads the run off. Each
    /// hand's panel follows its own hand — the place off the grip pose it hangs in,
    /// the lean off the aim pose its wand points along — so working one hand never
    /// turns the other hand's panel.
    #[test]
    fn the_readout_follows_the_hand_it_is_worn_on() {
        let mut world = world_with_readout();
        let left = HandPose {
            translation: Vec3::new(-0.35, 1.28, -0.55),
            rotation: Quat::from_rotation_y(-0.5),
        };
        let right = HandPose {
            translation: Vec3::new(0.4, 1.31, -0.48),
            rotation: Quat::from_rotation_y(0.6),
        };
        // Each hand's wand sits off its grip pose by that hand's own base
        // transform — the runtime's, and not the same on the two hands.
        let aims = [
            Quat::from_rotation_y(0.9) * Quat::from_rotation_x(0.35),
            Quat::from_rotation_y(-0.4) * Quat::from_rotation_x(-0.3),
        ];
        let set_frame = |world: &mut World, aims: [Quat; 2]| {
            let mut runtime = XrRuntime::default();
            runtime.state = XrSessionState::Focused;
            let mut frame = XrFrame::default();
            for (hand, pose) in [(XrHand::Left, left), (XrHand::Right, right)] {
                let aim = aims[hand_index(hand)];
                frame.controller_poses.insert(
                    XrTracker::Hand(hand),
                    XrPose {
                        translation: pose.translation,
                        rotation: pose.rotation,
                    },
                );
                frame.controller_aim.insert(
                    XrTracker::Hand(hand),
                    XrPose {
                        translation: pose.translation,
                        rotation: aim,
                    },
                );
            }
            runtime.frame = Some(frame);
            world.insert_resource(runtime);
        };
        let wears = |world: &World, hand: XrHand, pose: HandPose, aim: Quat| {
            let panel = panels(world)[hand_index(hand)];
            let transform = *world.get::<Transform>(panel.root).expect("a placed panel");
            (transform.translation - panel_pose(pose)).length() < 1e-5
                && (transform.rotation * Vec3::Z - panel_turn(aim) * Vec3::Z).length() < 1e-4
        };

        set_frame(&mut world, aims);
        update(&mut world, FRAME);

        assert!(
            wears(&world, XrHand::Left, left, aims[1]),
            "the left hand carries its own readout, leaning with its own wand"
        );
        assert!(
            wears(&world, XrHand::Right, right, aims[0]),
            "and the right hand carries another, leaning with its own"
        );

        // The hand holding the gun swings its wand: only that hand's panel turns.
        // A panel whose lean was read off the gun itself turned the left hand's
        // readout along with the right hand's, which is what this guards.
        let mut turned = aims;
        turned[0] = Quat::from_rotation_y(1.4) * aims[0];
        set_frame(&mut world, turned);
        update(&mut world, FRAME);

        assert!(
            wears(&world, XrHand::Right, right, turned[0]),
            "the gun hand's panel turns with the wand it is on"
        );
        assert!(
            wears(&world, XrHand::Left, left, aims[1]),
            "and the other hand's readout stays where its own hand leaves it"
        );

        // Which hand is holding the gun moves neither panel: both are their own
        // hand's.
        world.insert_resource(PreferredHand(XrHand::Left));
        update(&mut world, FRAME);

        assert!(
            wears(&world, XrHand::Left, left, aims[1])
                && wears(&world, XrHand::Right, right, turned[0]),
            "and swapping the gun's hand moves neither readout"
        );
    }

    /// The desktop stand-in has no hand to track, so it puts one in front of the
    /// player, holding the wand the way the gun hand holds it — and that hand has
    /// to carry the readout where the eye can read it while the gun is up.
    #[test]
    fn the_stand_in_holds_a_hand_on_the_gun_and_the_readout_looks_up_at_the_eye() {
        let rig = DesktopRig {
            yaw: 0.6,
            pitch: -0.2,
            pos: Vec3::new(0.3, EYE_HEIGHT, -0.4),
        };

        let head = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch);
        for (hand, side) in [(XrHand::Left, -1.0), (XrHand::Right, 1.0)] {
            let carried = desktop_hand(&rig, hand);
            let at = panel_pose(carried);
            // The stand-in's gun is held at the eye, pointing where the player
            // looks, so the panels lean that way — exactly as the counter it
            // carries does.
            let rotation = panel_turn(head);

            // The panel leans with the counter on the gun, which is what a player
            // reads while aiming: its face looks up the hand toward the eye, which
            // sits above and behind a hand held on the wand.
            let face = rotation * Vec3::Z;
            let to_eye = (rig.pos - at).normalize();
            assert!(
                face.dot(to_eye) > 0.85 && face.y > 0.5 && face.z > 0.5,
                "{hand:?}: the panel looks up toward the eye: {face:?} against {to_eye:?}"
            );
            // The line of numbers runs level rather than down the hand: the panel
            // is not rolled, only leaned.
            let up = rotation * Vec3::Y;
            let across = rotation * Vec3::X;
            assert!(
                up.y > 0.5 && up.z < -0.2 && across.y.abs() < 1e-4,
                "{hand:?}: and its line runs level across the view: {up:?} {across:?}"
            );
            // The hand itself holds the wand: the handle runs down the way the
            // player is looking, the palm turns in toward the other hand, and the
            // fingers wrap down the far side of it.
            let fingers = carried.rotation * Vec3::NEG_Y;
            let index_side = carried.rotation * Vec3::NEG_Z;
            assert!(
                (fingers - head * Vec3::NEG_Y).length() < 1e-4,
                "{hand:?}: the fingers wrap down the grip: {fingers:?}"
            );
            assert!(
                (index_side - head * Vec3::NEG_Z).length() < 1e-4,
                "{hand:?}: with the handle down the way the player is looking: {index_side:?}"
            );
            let held = head.inverse() * (at - rig.pos);
            assert!(held.z < -0.2, "it is held out in front: {held:?}");
            assert!(
                held.x * side > 0.1,
                "the hand is out on the side it is on: {held:?}"
            );
            // The panel stands up out of the web the hand is wearing: further out
            // than the hand is, and above it, but still below the eye.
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
