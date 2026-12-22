//! The gun hand's moments: the barrel that kicks and the buzz that goes with
//! it, the hand that feels them, that nothing else is felt, and that the
//! player's level really is a level.

use super::*;
use crate::game::components::{Game, PreferredHand, Recoil};
use crate::sim::Sim;
use draclyn::ecs::prelude::World;
use draclyn::{Haptic, Vec3, XrError, XrFrame, XrInterface, XrRuntime, XrSessionState};

/// A recorder standing in for a pair of controllers: every pulse the engine
/// hands the runtime lands here instead of on a hand.
#[derive(Clone, Default)]
struct Probe(std::sync::Arc<std::sync::Mutex<Vec<(XrHand, Haptic)>>>);

impl Probe {
    fn pulses(&self) -> Vec<(XrHand, Haptic)> {
        self.0.lock().unwrap().clone()
    }
}

struct Controllers(Probe);

impl XrInterface for Controllers {
    fn view_count(&self) -> u32 {
        2
    }

    fn render_target_size(&self) -> (u32, u32) {
        (1, 1)
    }

    fn is_running(&self) -> bool {
        true
    }

    fn process(&mut self) -> Result<(XrSessionState, Option<XrFrame>), XrError> {
        Ok((XrSessionState::Focused, None))
    }

    fn apply_haptic(&mut self, hand: XrHand, haptic: Haptic) -> Result<(), XrError> {
        self.0 .0.lock().unwrap().push((hand, haptic));
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), XrError> {
        Ok(())
    }
}

/// A world with a run, a pair of hands and a headset that records what it is
/// told to feel.
fn world_with_hands(vibration: f32) -> (World, Probe) {
    let probe = Probe::default();
    let mut world = World::new();
    world.insert_resource(Settings(crate::sim::Options {
        haptics: vibration,
        ..Default::default()
    }));
    world.insert_resource(PreferredHand::default());
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(XrRuntime::new(Box::new(Controllers(probe.clone()))));
    (world, probe)
}

#[test]
fn every_fired_ball_buzzes_the_gun_hand_once() {
    let (mut world, probe) = world_with_hands(1.0);

    on_events(
        &mut world,
        &[
            Event::BallFired {
                at: Vec3::ZERO,
                dir: Vec3::Z,
            },
            Event::BallFired {
                at: Vec3::ZERO,
                dir: Vec3::Z,
            },
        ],
    );

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Right, SHOT.pulse), (XrHand::Right, SHOT.pulse)],
        "a stream is felt once for each ball, not once for the trigger"
    );
}

/// The title and a run share the shot entry point, and the shot uses the same
/// short pulse as a ball landing back in the gun.
#[test]
fn menu_and_run_shots_use_the_same_pulse_as_a_ball_coming_home() {
    let (mut run, run_probe) = world_with_hands(1.0);
    on_events(
        &mut run,
        &[Event::BallFired {
            at: Vec3::ZERO,
            dir: Vec3::Z,
        }],
    );

    let (mut menu, menu_probe) = world_with_hands(1.0);
    shot(&mut menu);

    assert_eq!(
        run_probe.pulses(),
        menu_probe.pulses(),
        "the title and the run give the same feedback"
    );
    assert_eq!(
        shot_pulse(),
        HOME.pulse,
        "a shot and its return are the same brief tick"
    );
}

#[test]
fn menu_and_run_homes_use_the_same_pulse() {
    let (mut run, run_probe) = world_with_hands(1.0);
    on_events(&mut run, &[Event::Collected { at: Vec3::ZERO }]);

    let (mut menu, menu_probe) = world_with_hands(1.0);
    home(&mut menu);

    assert_eq!(
        run_probe.pulses(),
        menu_probe.pulses(),
        "the title and the run catch a ball with the same feedback"
    );
    assert_eq!(home_pulse(), HOME.pulse);
}

#[test]
fn the_ball_coming_home_buzzes_the_gun_hand() {
    let (mut world, probe) = world_with_hands(1.0);

    on_events(&mut world, &[Event::Collected { at: Vec3::ZERO }]);

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Right, HOME.pulse)],
        "the catch is felt where the gun is"
    );
}

#[test]
fn a_heavier_ball_buzzes_harder_and_a_lighter_ball_softer() {
    let pulse_for = |ball| {
        let (mut world, probe) = world_with_hands(1.0);
        world.resource_mut::<Game>().0.ball_type = ball;
        on_events(
            &mut world,
            &[Event::BallFired {
                at: Vec3::ZERO,
                dir: Vec3::Z,
            }],
        );
        probe.pulses()[0].1.amplitude
    };

    let dart = pulse_for(crate::sim::BallType::Dart);
    let standard = pulse_for(crate::sim::BallType::Standard);
    let bb = pulse_for(crate::sim::BallType::Bb);

    assert!(dart < standard, "the light dart is felt least");
    assert!(bb > standard, "the heavy BB ball is felt most");
}

#[test]
fn the_ball_coming_home_follows_the_gun_to_the_other_hand() {
    let (mut world, probe) = world_with_hands(1.0);
    world.resource_mut::<PreferredHand>().0 = XrHand::Left;

    on_events(&mut world, &[Event::Collected { at: Vec3::ZERO }]);

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Left, HOME.pulse)],
        "the gun hand is the one that feels it, whichever hand that is"
    );
}

/// The pickup collected for the next round is the round's other good news, and
/// it is felt as it is seen, in the hand holding the gun.
#[test]
fn a_collected_pickup_buzzes_the_gun_hand() {
    let (mut world, probe) = world_with_hands(1.0);

    on_events(&mut world, &[Event::BallPickup { at: (4, 4, 4) }]);

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Right, REWARD.pulse)],
        "the +1 is felt where the gun is"
    );
}

/// Only the three moments of the gun hand are felt: everything else the game
/// does is left to the sound and the light.
#[test]
fn nothing_but_the_gun_hand_s_moments_is_felt() {
    let (mut world, probe) = world_with_hands(1.0);
    let events = [
        Event::Hit {
            cell: (4, 4, 4),
            destroyed: true,
        },
        Event::Laser {
            at: (4, 4, 4),
            shot: crate::sim::devices::LaserShot::default(),
        },
        Event::Scrambled {
            pos: Vec3::ZERO,
            spawned_at: None,
        },
        Event::Grown {
            gen: crate::sim::RoundGen::default(),
            new_blocks: Vec::new(),
        },
        Event::Refused {
            reason: crate::sim::Refusal::Inside,
        },
        Event::RoundEnded {
            round: 9,
            dealt_damage: true,
        },
    ];

    on_events(&mut world, &events);

    assert!(
        probe.pulses().is_empty(),
        "the run's other moments are not felt in the hands"
    );
}

/// The barrel and the hand are one moment: whatever the player feels, the gun
/// shows, and a moment nobody feels leaves the gun still.
#[test]
fn the_barrel_kicks_with_the_hand_that_feels_it() {
    let (mut world, _probe) = world_with_hands(1.0);
    world.insert_resource(Recoil::default());

    on_events(
        &mut world,
        &[
            Event::Collected { at: Vec3::ZERO },
            Event::BallPickup { at: (4, 4, 4) },
        ],
    );
    assert!(
        world.resource::<Recoil>().0 > 0.0,
        "the barrel kicks when the hand feels it"
    );

    world.resource_mut::<Recoil>().0 = 0.0;
    on_events(
        &mut world,
        &[Event::Hit {
            cell: (4, 4, 4),
            destroyed: false,
        }],
    );
    assert_eq!(
        world.resource::<Recoil>().0,
        0.0,
        "and it is still when the hand feels nothing"
    );
}

/// Vibration off is the player's own choice about their hands, not about the
/// gun: the barrel still moves when the gun is struck.
#[test]
fn the_barrel_kicks_even_with_vibration_off() {
    let (mut world, probe) = world_with_hands(0.0);
    world.insert_resource(Recoil::default());

    on_events(&mut world, &[Event::Collected { at: Vec3::ZERO }]);

    assert!(probe.pulses().is_empty(), "a silent hand stays silent");
    assert!(
        world.resource::<Recoil>().0 > 0.0,
        "but the gun still shows the moment"
    );
}

/// Vibration off is not a second code path: every pulse is scaled to nothing.
#[test]
fn turning_vibration_off_silences_every_pulse() {
    let (mut world, probe) = world_with_hands(0.0);

    on_events(
        &mut world,
        &[Event::BallFired {
            at: Vec3::ZERO,
            dir: Vec3::Z,
        }],
    );
    on_events(
        &mut world,
        &[
            Event::Collected { at: Vec3::ZERO },
            Event::BallPickup { at: (4, 4, 4) },
        ],
    );

    assert!(probe.pulses().is_empty(), "a silent hand stays silent");
}

/// A level between the two ends is a scaled pulse rather than a switch: half
/// way up, the hand is buzzed half as hard.
#[test]
fn a_vibration_level_scales_every_pulse() {
    let (mut world, probe) = world_with_hands(0.5);

    on_events(
        &mut world,
        &[Event::BallFired {
            at: Vec3::ZERO,
            dir: Vec3::Z,
        }],
    );

    let pulses = probe.pulses();
    assert_eq!(pulses.len(), 1, "the shot still reaches the hand");
    assert_eq!(pulses[0].0, XrHand::Right);
    assert!(
        (pulses[0].1.amplitude - SHOT.pulse.amplitude * 0.5).abs() < 1e-5,
        "half the level is half the buzz: {:?}",
        pulses[0].1
    );
}

/// A pulse is dropped rather than panicking when there is no XR runtime.
#[test]
fn a_world_with_no_headset_drops_its_pulses() {
    let (mut world, _probe) = world_with_hands(1.0);
    world.remove_resource::<XrRuntime>();

    shot(&mut world);
    on_events(&mut world, &[Event::Collected { at: Vec3::ZERO }]);
}
