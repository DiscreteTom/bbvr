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
//! **end-of-run panel** is a thing standing in the world, so a recentre can
//! leave it behind the player too. Both go back in front of them.
//!
//! The engine's other half of recentre support, `recenter_on_head`, is
//! deliberately *not* used. It moves the player rather than the room, and this
//! game reads the raw controller poses to place the cube and the gun, so a
//! reference frame would have to be threaded through those reads too. The room's
//! own recentre - `R` in the desktop stand-in, and this - says the same thing
//! without disturbing how the player's own body maps onto the room.

use draclyn::ecs::prelude::World;
use draclyn::XrRuntime;

use super::{cube, summary};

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
    cube::recentre_room(world);
    summary::replace_in_front(world);
}

#[cfg(test)]
pub(crate) mod test_support {
    use draclyn::{XrError, XrFrame, XrInterface, XrRuntime, XrSessionState};

    /// An [`XrRuntime`] that has just reported a *system* recentre, the way the
    /// headset's long press does.
    pub fn recentred_play_space() -> XrRuntime {
        struct Recentring;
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
                    ..Default::default()
                };
                Ok((XrSessionState::Focused, Some(frame)))
            }
            fn shutdown(&mut self) -> Result<(), XrError> {
                Ok(())
            }
        }
        let mut runtime = XrRuntime::new(Box::new(Recentring));
        runtime.process().expect("the stub runtime");
        runtime
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{Quat, Vec3, XrHand, XrRuntime};

    use crate::game::components::{CubePose, Grab};
    use crate::game::recenter::test_support::recentred_play_space;

    /// A world with a recentred play space and a room in it.
    fn world_with(pose: CubePose) -> World {
        let mut world = World::new();
        world.insert_resource(recentred_play_space());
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
