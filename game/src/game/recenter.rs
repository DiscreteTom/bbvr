//! What the game does when the player and the play space are out of step.
//!
//! A headset lets the player **recentre** the play space - on Quest and Pico, a
//! long press of the system button. That moves the physical origin, so the
//! player's tracked pose jumps the moment it happens, and everything the game
//! had anchored in the world is suddenly somewhere else relative to them.
//!
//! This game anchors two things. The **container** is placed in the play space where
//! the player left it, so a recentre leaves it behind them - unless they are
//! holding it, in which case it walks with the hand and never moved at all. The
//! **panels** - the main menu, help, the pause menu, the leaderboard, the
//! settings, the credits and the end-of-run summary - are things standing in the
//! world and holding their place, so a recentre can leave any open one behind
//! the player too. Everything goes back in front of them.
//!
//! The game opens on the same problem, and answers it the same way: a session's
//! play space has a base and the player has a body, so an app opened by a player
//! standing off that base - or turned away from it - opens on a container and a menu
//! that are behind them. [`settle_in`] is the game's own recentre, made once the
//! session can see the player: both anchors come to them, exactly as they would
//! after a long press of the system button.
//!
//! The engine's other half of recentre support, `recenter_on_head`, is
//! deliberately *not* used. It moves the player rather than the container, and this
//! game reads the raw controller poses to place the cube and the gun, so a
//! reference frame would have to be threaded through those reads too. The container's
//! own recentre - the game's own opening, and the reaction to the system
//! recentre in [`follow`] - says the same thing without disturbing how the
//! player's own body maps onto the container.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::XrRuntime;

use super::tuning::TRUSTED_EYE_HEIGHT;
use super::{credits, cube, gallery, help, leaderboard, menu, pause, settings, summary};

/// Whether the game has already come to the player since the app opened.
///
/// One flag for one moment: the first frame the session reports a head the game
/// can place something against. Everything after that is the player's own doing
/// - the container is theirs to move, and an open panel goes back in front only when
/// something moves the *player* out from under it (see [`follow`]) - so the game
/// comes to them once, and then stays where they leave it.
#[derive(Resource, Default)]
pub struct Opening(pub bool);

/// The game opens in front of the player.
///
/// The play space has a base and the player has a body, and the two are not the
/// same thing: the session's origin is wherever the last recentre left it, while
/// the player is standing wherever they are in it, looking whichever way they
/// were. The container's own place is the play space's, and the menu is summoned in
/// front of whatever the camera happens to hold on the frame the game opens, so
/// a player off the origin - or turned away from it - opens on a container and a menu
/// that are behind them, and their answer is the headset's own recentre.
///
/// This is the game's own answer, and it is the same one: the first frame the
/// session reports a head worth placing things against, the container comes to the
/// player and the interface comes with it, exactly as they would after a long
/// press of the system button. It happens once, on the first frame it can.
///
/// The wait is for a head that can be trusted (see [`TRUSTED_EYE_HEIGHT`]): a
/// container and a menu placed against the floor-level pose a runtime hands over
/// before tracking settles would be placed for nobody, and the game places them
/// once.
pub fn settle_in(world: &mut World) {
    if opened(world) || !tracked(world) {
        return;
    }
    log::info!("the game opens in front of the player");
    // The container first, and it leaves the rig wearing its new pose as it moves, so
    // the interface is put back against where the player has *actually* ended up
    // rather than against the vantage the session was still reporting (see
    // [`cube::recentre_container`]).
    cube::recentre_container(world);
    replace_panels(world);
    if let Some(mut opening) = world.get_resource_mut::<Opening>() {
        opening.0 = true;
    }
}

/// Whether the game has already come to the player.
fn opened(world: &World) -> bool {
    world
        .get_resource::<Opening>()
        .is_some_and(|opening| opening.0)
}

/// Whether the session is reporting a head the game can place things against:
/// one that is tracked, and high enough to be really the player's eye rather
/// than the floor-level pose a runtime can report while a session starts.
fn tracked(world: &World) -> bool {
    let Some(runtime) = world.get_resource::<XrRuntime>() else {
        return false;
    };
    runtime.is_running()
        && runtime.frame().is_some_and(|frame| {
            frame.head_pose_valid && frame.head_pose.translation.y > TRUSTED_EYE_HEIGHT
        })
}

/// Put what the game had anchored back in front of the player after the play
/// space moved. Does nothing when it did not.
pub fn follow(world: &mut World) {
    let recentred = world
        .get_resource::<XrRuntime>()
        .is_some_and(|runtime| runtime.just_recentered());
    if !recentred {
        return;
    }
    log::info!("the headset recentred: the container and any open panel go back in front");
    // The container first, and it leaves the rig wearing its new pose as it moves, so
    // the panels are put back against where the player's eye has *actually*
    // ended up rather than against the rig the frame began with.
    cube::recentre_container(world);
    replace_panels(world);
}

/// Put every open panel back in front of the player.
///
/// The panels stand in the world and hold the place they were summoned to, so
/// only something that leaves the player somewhere other than where a panel was
/// placed for needs this: a recentred play space, or the game's own opening,
/// which is a recentre the game makes for the player on the first frame it can
/// see them (see [`settle_in`]).
pub(crate) fn replace_panels(world: &mut World) {
    menu::replace_in_front(world);
    pause::replace_in_front(world);
    leaderboard::replace_in_front(world);
    gallery::replace_in_front(world);
    settings::replace_in_front(world);
    help::replace_in_front(world);
    credits::replace_in_front(world);
    summary::replace_in_front(world);
}

#[cfg(test)]
pub(crate) mod test_support {
    use draclyn::{Quat, Vec3, XrError, XrFrame, XrInterface, XrPose, XrRuntime, XrSessionState};

    /// A session reporting `head`, or no head pose at all — which is what a
    /// runtime hands over before tracking is established — and saying whether
    /// this is the frame a *system* recentre landed on.
    fn session(head: Option<XrPose>, recentred: bool) -> XrRuntime {
        struct Stub {
            head: Option<XrPose>,
            recentred: bool,
        }
        impl XrInterface for Stub {
            fn view_count(&self) -> u32 {
                2
            }
            fn render_target_size(&self) -> (u32, u32) {
                (1024, 1024)
            }
            fn is_running(&self) -> bool {
                true
            }
            fn process(&mut self) -> Result<(XrSessionState, Option<XrFrame>), XrError> {
                let frame = XrFrame {
                    pose_recentered: self.recentred,
                    head_pose: self.head.unwrap_or_default(),
                    head_pose_valid: self.head.is_some(),
                    head_rotation_valid: self.head.is_some(),
                    ..Default::default()
                };
                Ok((XrSessionState::Focused, Some(frame)))
            }
            fn shutdown(&mut self) -> Result<(), XrError> {
                Ok(())
            }
        }
        let mut runtime = XrRuntime::new(Box::new(Stub { head, recentred }));
        runtime.process().expect("the stub runtime");
        runtime
    }

    /// An [`XrRuntime`] in a session of its own, with the player's head at
    /// `head` and no recentre behind it: the frames the game opens on.
    pub fn tracking(head: Option<XrPose>) -> XrRuntime {
        session(head, false)
    }

    /// An [`XrRuntime`] that has just reported a *system* recentre, the way the
    /// headset's long press does, with the player's head at `head` — or with no
    /// head pose at all, which is what a runtime hands over before tracking is
    /// established.
    pub fn recentred_play_space(head: Option<XrPose>) -> XrRuntime {
        session(head, true)
    }

    /// The head pose of a player standing at the play space's origin and facing
    /// forward: the recentre that leaves the container's own home where it was.
    pub fn standing_at_the_origin() -> XrPose {
        XrPose {
            translation: Vec3::new(0.0, crate::game::tuning::EYE_HEIGHT, 0.0),
            rotation: Quat::IDENTITY,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{Quat, Vec3, XrHand, XrPose, XrRuntime};

    use crate::game::components::{CubePose, Grab};
    use crate::game::recenter::test_support::{
        recentred_play_space, standing_at_the_origin, tracking,
    };
    use crate::game::tuning::{CUBE_HOME, CUBE_HOME_OFFSET, EYE_HEIGHT};

    /// A world with a recentred play space and a container in it.
    fn world_with(pose: CubePose) -> World {
        let mut world = World::new();
        world.insert_resource(recentred_play_space(Some(standing_at_the_origin())));
        world.insert_resource(pose);
        world
    }

    /// A world that has just opened, with `runtime` behind it and a container the
    /// last session left somewhere.
    fn opening_world(runtime: XrRuntime, pose: CubePose) -> World {
        let mut world = World::new();
        world.insert_resource(Opening::default());
        world.insert_resource(runtime);
        world.insert_resource(pose);
        world
    }

    /// The player's eye at `head`, in the play space.
    fn head_at(translation: Vec3, yaw: f32) -> XrPose {
        XrPose {
            translation,
            rotation: Quat::from_rotation_y(yaw),
        }
    }

    /// A container the player left standing is left behind by a recentre, so it goes
    /// back where they can reach it.
    #[test]
    fn a_recentre_puts_a_container_left_standing_back_in_front_of_the_player() {
        let mut world = world_with(CubePose {
            translation: Vec3::new(0.9, 0.7, 0.4),
            rotation: Quat::from_rotation_y(2.0),
            ..Default::default()
        });

        follow(&mut world);

        let pose = *world.resource::<CubePose>();
        assert_eq!(pose.translation, pose.home);
        assert_eq!(pose.rotation, CubePose::default().rotation);
    }

    /// A recentre resets the play space's *base*, and the player is left
    /// wherever they are standing in it. The container has to come back in front of
    /// the player's own head, not to the play space's own origin, or a player
    /// standing anywhere but the middle has lost it behind them.
    #[test]
    fn a_recentre_puts_the_container_in_front_of_the_player_not_the_play_space_s_origin() {
        // The player is off to one side of the reset base, and turned.
        let head = XrPose {
            translation: Vec3::new(0.8, 1.35, 0.6),
            rotation: Quat::from_rotation_y(-0.9),
        };
        let mut world = World::new();
        world.insert_resource(recentred_play_space(Some(head)));
        world.insert_resource(CubePose {
            translation: Vec3::new(0.9, 0.7, 0.4),
            rotation: Quat::from_rotation_y(2.0),
            ..Default::default()
        });

        follow(&mut world);

        let pose = *world.resource::<CubePose>();
        let ahead = head.translation + Quat::from_rotation_y(-0.9) * CUBE_HOME_OFFSET;
        assert!(
            (pose.translation - ahead).length() < 1e-4,
            "the container is where the head's own frame puts it: {:?} vs {ahead:?}",
            pose.translation
        );
        // Which is not the play space's own origin: the player is not there.
        let origin = Vec3::new(CUBE_HOME.x, CUBE_HOME.y, CUBE_HOME.z);
        assert!(
            (pose.translation - origin).length() > 0.5,
            "a container put back at the origin would be behind them: {:?} vs {origin:?}",
            pose.translation
        );
        // It is in front of the eye, below it, and turned back to face them.
        let forward = head.rotation * Vec3::NEG_Z;
        let to_container = pose.translation - head.translation;
        assert!(
            to_container.dot(forward) > 0.5,
            "the container is in front of the player: {to_container:?} against {forward:?}"
        );
        assert!(
            to_container.y < -0.2,
            "and below the eye line: {to_container:?}"
        );
        assert!(
            (pose.rotation * Vec3::Z).dot(forward) < -0.9,
            "and its near face is turned back to the player: {:?}",
            pose.rotation * Vec3::Z
        );
    }

    /// With no head to read, the container falls back to the play space's own home
    /// rather than being left wherever it was: a runtime with no tracking has no
    /// "in front of the player" to place it by.
    #[test]
    fn a_recentre_with_no_head_puts_the_container_back_at_its_own_home() {
        let mut world = World::new();
        world.insert_resource(recentred_play_space(None));
        world.insert_resource(CubePose {
            translation: Vec3::new(0.9, 0.7, 0.4),
            rotation: Quat::from_rotation_y(2.0),
            ..Default::default()
        });

        follow(&mut world);

        let pose = *world.resource::<CubePose>();
        assert_eq!(pose.translation, pose.home);
        assert_eq!(pose.translation, CUBE_HOME);
        assert_eq!(pose.translation.y, EYE_HEIGHT + CUBE_HOME_OFFSET.y);
    }

    /// A container in the player's hand walked with it: recentring is not a way to
    /// have the cube pulled out of a hand.
    #[test]
    fn a_recentre_leaves_the_container_alone_while_a_hand_holds_it() {
        let held = CubePose {
            translation: Vec3::new(0.2, 1.1, -0.5),
            rotation: Quat::from_rotation_y(0.4),
            grab: Some(Grab {
                hand: XrHand::Right,
                offset_translation: Vec3::ZERO,
            }),
            ..Default::default()
        };
        let mut world = world_with(held);

        follow(&mut world);

        let pose = *world.resource::<CubePose>();
        assert_eq!(pose.translation, held.translation);
        assert_eq!(pose.rotation, held.rotation);
    }

    /// A play space that did not move leaves everything exactly where it was.
    #[test]
    fn nothing_moves_when_the_play_space_did_not_recentre() {
        let mut world = world_with(CubePose {
            translation: Vec3::new(0.9, 0.7, 0.4),
            ..Default::default()
        });
        world.insert_resource(XrRuntime::default());

        follow(&mut world);

        assert_eq!(
            world.resource::<CubePose>().translation,
            Vec3::new(0.9, 0.7, 0.4)
        );
    }

    /// The app opens wherever the play space's own base leaves the player, and
    /// the player is standing in that base however they are standing in it. The
    /// game's own recentre is the one the player does not have to make: the container
    /// comes to them — out past the eye, below it and turned to meet them — the
    /// first frame the session can see them.
    #[test]
    fn the_game_opens_in_front_of_the_player() {
        let head = head_at(Vec3::new(0.9, 1.5, -0.6), -0.7);
        let mut world = opening_world(tracking(Some(head)), CubePose::default());

        settle_in(&mut world);

        let pose = *world.resource::<CubePose>();
        let ahead = head.translation + Quat::from_rotation_y(-0.7) * CUBE_HOME_OFFSET;
        assert!(
            (pose.translation - ahead).length() < 1e-4,
            "the container is in front of the player's own head: {:?} vs {ahead:?}",
            pose.translation
        );
        let forward = head.rotation * Vec3::NEG_Z;
        assert!(
            (pose.rotation * Vec3::Z).dot(forward) < -0.9,
            "and its near face is turned back to them: {:?}",
            pose.rotation * Vec3::Z
        );
        assert!(
            world.resource::<Opening>().0,
            "the game has come to the player"
        );
    }

    /// The first frames of a session can report a *valid* head parked at the
    /// floor, before 6DoF tracking settles. Nothing is placed against a head
    /// like that: the container and the menu would be placed for nobody, and the game
    /// only gets to place them once. The frame the head is really there, the
    /// game comes to the player as it should.
    #[test]
    fn the_game_waits_for_a_head_it_can_place_things_against() {
        let parked = CubePose {
            translation: Vec3::new(0.9, 0.7, 0.4),
            ..Default::default()
        };
        let mut world = opening_world(
            tracking(Some(head_at(Vec3::ZERO, 0.0))),
            CubePose {
                translation: parked.translation,
                ..Default::default()
            },
        );

        settle_in(&mut world);

        assert!(
            !world.resource::<Opening>().0,
            "a head at the floor is not a player to come to"
        );
        assert_eq!(
            world.resource::<CubePose>().translation,
            parked.translation,
            "and nothing is placed against it"
        );

        // The 6DoF pose arrives: the game opens on the player it can see.
        let head = head_at(Vec3::new(0.6, 1.55, -0.4), 0.4);
        world.insert_resource(tracking(Some(head)));

        settle_in(&mut world);

        let pose = *world.resource::<CubePose>();
        let ahead = head.translation + Quat::from_rotation_y(0.4) * CUBE_HOME_OFFSET;
        assert!(
            (pose.translation - ahead).length() < 1e-4,
            "the container came"
        );
        assert!(world.resource::<Opening>().0, "and the game has opened");
    }

    /// A runtime with no session has no head to read, so the game places nothing
    /// yet and waits for the first tracked frame.
    #[test]
    fn the_game_opens_on_the_player_the_first_frame_it_can_see_one() {
        let mut world = opening_world(
            XrRuntime::default(),
            CubePose {
                translation: Vec3::new(0.4, 1.0, 0.2),
                ..Default::default()
            },
        );

        settle_in(&mut world);

        assert!(!world.resource::<Opening>().0, "there is nobody to see yet");
        assert_eq!(
            world.resource::<CubePose>().translation,
            Vec3::new(0.4, 1.0, 0.2),
            "and nothing is placed"
        );

        // A session starts, and the game opens on the player in it.
        let head = head_at(Vec3::new(0.1, 1.4, 0.7), 1.2);
        world.insert_resource(tracking(Some(head)));

        settle_in(&mut world);

        let pose = *world.resource::<CubePose>();
        let ahead = head.translation + Quat::from_rotation_y(1.2) * CUBE_HOME_OFFSET;
        assert!(
            (pose.translation - ahead).length() < 1e-4,
            "the session's own first frames place the container for the player in it"
        );
    }

    /// The opening placement is the game's, and the container is the player's from
    /// the frame after it: a container they have worked since is left exactly where
    /// they worked it.
    #[test]
    fn the_game_opens_once_and_then_the_container_is_the_player_s() {
        let mut world = opening_world(
            tracking(Some(standing_at_the_origin())),
            CubePose::default(),
        );
        settle_in(&mut world);
        let moved = CubePose {
            translation: Vec3::new(0.2, 1.1, -0.5),
            rotation: Quat::from_rotation_y(0.4),
            ..Default::default()
        };
        *world.resource_mut::<CubePose>() = moved;

        settle_in(&mut world);

        let pose = *world.resource::<CubePose>();
        assert_eq!(pose.translation, moved.translation);
        assert_eq!(pose.rotation, moved.rotation);
    }

    /// A container a hand is holding has not gone anywhere: opening the game is not a
    /// way to have the cube pulled out of a hand, exactly as a recentre is not.
    #[test]
    fn a_container_in_a_hand_is_left_alone_when_the_game_opens() {
        let held = CubePose {
            translation: Vec3::new(0.2, 1.1, -0.5),
            rotation: Quat::from_rotation_y(0.4),
            grab: Some(Grab {
                hand: XrHand::Right,
                offset_translation: Vec3::ZERO,
            }),
            ..Default::default()
        };
        let mut world = opening_world(
            tracking(Some(head_at(Vec3::new(0.9, 1.5, -0.6), -0.7))),
            held,
        );

        settle_in(&mut world);

        let pose = *world.resource::<CubePose>();
        assert_eq!(pose.translation, held.translation);
        assert_eq!(pose.rotation, held.rotation);
        assert!(
            world.resource::<Opening>().0,
            "the player has the container already, so the game is open"
        );
    }
}
