//! What the game does when the play space moves under it.
//!
//! A headset lets the player **recentre** the play space - on Quest and Pico, a
//! long press of the system button. That moves the physical origin, so the
//! player's tracked pose jumps the moment it happens, and everything the game
//! had anchored in the world is suddenly somewhere else relative to them.
//!
//! This game anchors two things. The **room** is placed in the play space where
//! the player left it, so a recentre leaves it behind them - unless they are
//! holding it, in which case it walks with the hand and never moved at all. The
//! **panels** - the main menu, the leaderboard, the settings, the credits and
//! the end-of-run summary - are things standing in the world and holding their
//! place, so a recentre can leave any open one behind the player too. Everything
//! goes back in front of them.
//!
//! The engine's other half of recentre support, `recenter_on_head`, is
//! deliberately *not* used. It moves the player rather than the room, and this
//! game reads the raw controller poses to place the cube and the gun, so a
//! reference frame would have to be threaded through those reads too. The room's
//! own recentre - `R` in the desktop stand-in, and this - says the same thing
//! without disturbing how the player's own body maps onto the room.

use draclyn::ecs::prelude::World;
use draclyn::XrRuntime;

use super::{credits, cube, leaderboard, menu, settings, summary};

/// Put what the game had anchored back in front of the player after the play
/// space moved. Does nothing when it did not.
pub fn follow(world: &mut World) {
    let recentred = world
        .get_resource::<XrRuntime>()
        .is_some_and(|runtime| runtime.just_recentered());
    if !recentred {
        return;
    }
    log::info!("the headset recentred: the room and any open panel go back in front");
    // The room first, and it leaves the rig wearing its new pose as it moves, so
    // the panels are put back against where the player's eye has *actually*
    // ended up rather than against the rig the frame began with.
    cube::recentre_room(world);
    replace_panels(world);
}

/// Put every open panel back in front of the player.
///
/// The panels stand in the world and hold the place they were summoned to, so
/// only something that moves the *player* out from under them needs this: a
/// recentred play space, or the desktop stand-in's own reset key (see
/// [`super::cube`]).
pub(crate) fn replace_panels(world: &mut World) {
    menu::replace_in_front(world);
    leaderboard::replace_in_front(world);
    settings::replace_in_front(world);
    credits::replace_in_front(world);
    summary::replace_in_front(world);
}

#[cfg(test)]
pub(crate) mod test_support {
    use draclyn::{Quat, Vec3, XrError, XrFrame, XrInterface, XrPose, XrRuntime, XrSessionState};

    /// An [`XrRuntime`] that has just reported a *system* recentre, the way the
    /// headset's long press does, with the player's head at `head` — or with no
    /// head pose at all, which is what a runtime hands over before tracking is
    /// established.
    pub fn recentred_play_space(head: Option<XrPose>) -> XrRuntime {
        struct Recentring(Option<XrPose>);
        impl XrInterface for Recentring {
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
                    pose_recentered: true,
                    head_pose: self.0.unwrap_or_default(),
                    head_pose_valid: self.0.is_some(),
                    ..Default::default()
                };
                Ok((XrSessionState::Focused, Some(frame)))
            }
            fn shutdown(&mut self) -> Result<(), XrError> {
                Ok(())
            }
        }
        let mut runtime = XrRuntime::new(Box::new(Recentring(head)));
        runtime.process().expect("the stub runtime");
        runtime
    }

    /// The head pose of a player standing at the play space's origin and facing
    /// forward: the recentre that leaves the room's own home where it was.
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
    use crate::game::recenter::test_support::{recentred_play_space, standing_at_the_origin};
    use crate::game::tuning::{CUBE_HOME, CUBE_HOME_OFFSET, EYE_HEIGHT};

    /// A world with a recentred play space and a room in it.
    fn world_with(pose: CubePose) -> World {
        let mut world = World::new();
        world.insert_resource(recentred_play_space(Some(standing_at_the_origin())));
        world.insert_resource(pose);
        world
    }

    /// A room the player left standing is left behind by a recentre, so it goes
    /// back where they can reach it.
    #[test]
    fn a_recentre_puts_a_room_left_standing_back_in_front_of_the_player() {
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
    /// wherever they are standing in it. The room has to come back in front of
    /// the player's own head, not to the play space's own origin, or a player
    /// standing anywhere but the middle has lost it behind them.
    #[test]
    fn a_recentre_puts_the_room_in_front_of_the_player_not_the_play_space_s_origin() {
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
            "the room is where the head's own frame puts it: {:?} vs {ahead:?}",
            pose.translation
        );
        // Which is not the play space's own origin: the player is not there.
        let origin = Vec3::new(CUBE_HOME.x, CUBE_HOME.y, CUBE_HOME.z);
        assert!(
            (pose.translation - origin).length() > 0.5,
            "a room put back at the origin would be behind them: {:?} vs {origin:?}",
            pose.translation
        );
        // It is in front of the eye, below it, and turned back to face them.
        let forward = head.rotation * Vec3::NEG_Z;
        let to_room = pose.translation - head.translation;
        assert!(
            to_room.dot(forward) > 0.5,
            "the room is in front of the player: {to_room:?} against {forward:?}"
        );
        assert!(to_room.y < -0.2, "and below the eye line: {to_room:?}");
        assert!(
            (pose.rotation * Vec3::Z).dot(forward) < -0.9,
            "and its near face is turned back to the player: {:?}",
            pose.rotation * Vec3::Z
        );
    }

    /// With no head to read, the room falls back to the play space's own home
    /// rather than being left wherever it was: a runtime with no tracking has no
    /// "in front of the player" to place it by.
    #[test]
    fn a_recentre_with_no_head_puts_the_room_back_at_its_own_home() {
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

    /// A room in the player's hand walked with it: recentring is not a way to
    /// have the cube pulled out of a hand.
    #[test]
    fn a_recentre_leaves_the_room_alone_while_a_hand_holds_it() {
        let held = CubePose {
            translation: Vec3::new(0.2, 1.1, -0.5),
            rotation: Quat::from_rotation_y(0.4),
            grab: Some(Grab {
                hand: XrHand::Right,
                offset_translation: Vec3::ZERO,
                offset_rotation: Quat::IDENTITY,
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
}
