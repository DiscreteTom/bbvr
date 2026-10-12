//! The buzz: which hand feels what, that a volley does not chatter, and that
//! the player's switch really is a switch.

use super::*;
use crate::game::components::PreferredHand;
use crate::sim::Sim;
use draclyn::ecs::prelude::World;
use draclyn::{Haptic, XrError, XrFrame, XrInterface, XrRuntime, XrSessionState};

/// A recorder standing in for a pair of controllers: every pulse the engine
/// hands the runtime lands here instead of on a hand.
#[derive(Clone, Default)]
struct Probe(std::sync::Arc<std::sync::Mutex<Vec<(XrHand, Haptic)>>>);

impl Probe {
    fn pulses(&self) -> Vec<(XrHand, Haptic)> {
        self.0.lock().unwrap().clone()
    }

    fn clear(&self) {
        self.0.lock().unwrap().clear();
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
fn world_with_hands(haptics: Haptics) -> (World, Probe) {
    let probe = Probe::default();
    let mut world = World::new();
    world.insert_resource(Settings(crate::sim::Options {
        haptics,
        ..Default::default()
    }));
    world.insert_resource(PreferredHand::default());
    world.insert_resource(Game(Sim::new(1)));
    world.insert_resource(XrRuntime::new(Box::new(Controllers(probe.clone()))));
    (world, probe)
}

/// A frame of one event, buzzed.
fn buzz_event(world: &mut World, probe: &Probe, event: Event) -> Vec<(XrHand, Haptic)> {
    on_events(world, &[event], &[]);
    probe.pulses()
}

#[test]
fn firing_kicks_the_hand_the_gun_is_in() {
    let (mut world, probe) = world_with_hands(Haptics::On);

    fire(&mut world, XrHand::Left);

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Left, FIRE)],
        "the shot is felt in the hand that made it"
    );
}

#[test]
fn the_ball_coming_home_buzzes_the_gun_hand() {
    let (mut world, probe) = world_with_hands(Haptics::On);

    let pulses = buzz_event(&mut world, &probe, Event::Collected);

    assert_eq!(
        pulses,
        vec![(XrHand::Right, HOME)],
        "the catch is felt where the gun is"
    );
}

/// A volley can take a dozen hit points off the field in one frame. That is one
/// frame's worth of one piece of news, so the hand gets one tick.
#[test]
fn a_volley_s_burst_of_hits_is_one_tick_a_frame() {
    let (mut world, probe) = world_with_hands(Haptics::On);
    let hits: Vec<Event> = (0..12)
        .map(|_| Event::Hit {
            cell: (4, 4, 4),
            destroyed: false,
        })
        .collect();

    on_events(&mut world, &hits, &[]);

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Right, HIT)],
        "twelve hits in one frame are one tick, not twelve"
    );
}

#[test]
fn a_broken_block_is_felt_harder_than_a_worn_one() {
    let (mut world, probe) = world_with_hands(Haptics::On);
    let plain = buzz_event(
        &mut world,
        &probe,
        Event::Hit {
            cell: (4, 4, 4),
            destroyed: false,
        },
    )
    .pop()
    .expect("the worn block is felt");
    probe.clear();
    let broken = buzz_event(
        &mut world,
        &probe,
        Event::Hit {
            cell: (4, 4, 4),
            destroyed: true,
        },
    )
    .pop()
    .expect("the break is felt");

    assert_eq!(plain.1, HIT);
    assert_eq!(broken.1, SHATTER, "the break is the louder hit");
}

/// The strongest thing in the frame is what the hand feels: a laser is louder
/// than a hit, and it is one buzz either way.
#[test]
fn the_strongest_pulse_of_the_frame_is_the_one_felt() {
    let (mut world, probe) = world_with_hands(Haptics::On);
    let events = [
        Event::Hit {
            cell: (4, 4, 4),
            destroyed: false,
        },
        Event::Laser {
            at: (4, 4, 4),
            shot: crate::sim::devices::LaserShot::default(),
        },
    ];

    on_events(&mut world, &events, &[]);

    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Right, LASER)],
        "one buzz a frame, and it is the laser's"
    );
}

/// What the room does, rather than what the shot does: the growth and the end
/// of the run are felt by both hands.
#[test]
fn the_run_s_own_moments_reach_both_hands() {
    let (mut world, probe) = world_with_hands(Haptics::On);

    on_events(
        &mut world,
        &[Event::Grown {
            gen: crate::sim::RoundGen::default(),
        }],
        &[],
    );
    assert_eq!(
        probe.pulses(),
        vec![(XrHand::Right, GROWTH), (XrHand::Left, GROWTH)],
        "the beat of the run is felt in both hands"
    );
}

#[test]
fn the_run_ending_is_a_longer_buzz_than_anything_else() {
    let (mut world, probe) = world_with_hands(Haptics::On);
    world.resource_mut::<Game>().0.state = State::Lost;

    on_events(
        &mut world,
        &[Event::RoundEnded {
            round: 9,
            dealt_damage: true,
        }],
        &[],
    );

    let pulses = probe.pulses();
    assert_eq!(pulses.len(), 2, "both hands feel the run end");
    assert_eq!(pulses[0].1, LOSS);
    assert!(
        LOSS.duration > LASER.duration && LOSS.amplitude > LASER.amplitude,
        "the ending is the longest, strongest buzz in the game"
    );
}

#[test]
fn a_wall_bounce_is_lighter_than_a_block_hit() {
    assert!(
        WALL.amplitude < HIT.amplitude && WALL.duration < HIT.duration,
        "a bounce off the cube is a lighter tick than biting into a block"
    );
    let (mut world, probe) = world_with_hands(Haptics::On);

    on_events(&mut world, &[], &[Vec3::new(0.4, 0.0, 0.42)]);

    assert_eq!(probe.pulses(), vec![(XrHand::Right, WALL)]);
}

/// Vibration off is not a second code path: every pulse is scaled to nothing.
#[test]
fn turning_vibration_off_silences_every_pulse() {
    let (mut world, probe) = world_with_hands(Haptics::Off);

    fire(&mut world, XrHand::Right);
    on_events(
        &mut world,
        &[Event::Collected, Event::BallPickup { at: (4, 4, 4) }],
        &[Vec3::new(0.4, 0.0, 0.42)],
    );

    assert!(probe.pulses().is_empty(), "a silent hand stays silent");
}

/// The desktop preview has no controllers: a pulse is dropped rather than
/// panicking, so the same gameplay code runs with and without a headset.
#[test]
fn a_world_with_no_headset_drops_its_pulses() {
    let (mut world, _probe) = world_with_hands(Haptics::On);
    world.remove_resource::<XrRuntime>();

    fire(&mut world, XrHand::Right);
    on_events(&mut world, &[Event::Collected], &[]);
}
