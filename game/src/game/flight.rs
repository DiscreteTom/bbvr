//! The ball pickup, on its way home to the gun.
//!
//! A pickup that simply disappears and increments a number is a counter. A
//! pickup that flies home to the gun is a thing the player earned, and it is
//! visible from wherever they happened to be looking. Its flight wears the
//! player's current ball model in the dim colour of a recalled shot.
//!
//! The reward comes home the way a shot ball does: it heads for the muzzle, and
//! its flight is measured in the play space rather than the container's own, so a
//! container the player is still working cannot drag it off its line. Both flights
//! end at the one point [`super::rules::home_target`] names, so the extra ball
//! and the reward that won it arrive at the same place. What the reward keeps
//! for itself is its look: a small green sphere that shrinks away as it lands,
//! not a ball that has to weather a flight around the cube.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{despawn_recursive, Transform, Vec3};

use crate::game::components::{CubePose, Game};
use crate::game::tuning::*;
use crate::sim::grid::cell_center;
use crate::sim::Event;

/// One collected ball pickup, on its way home to the gun.
struct Flight {
    entity: Entity,
    /// Where the reward set out from, in the play space: the pickup's own
    /// place, wherever the container was held when it was collected.
    from: Vec3,
    elapsed: f32,
    secs: f32,
}

/// Every pickup currently in flight.
#[derive(Resource, Default)]
pub struct Flights {
    list: Vec<Flight>,
}

impl Flights {
    /// Every reward still in the air, so the player's own things can be taken
    /// out of the way together when a panel is the interface.
    pub fn entities(&self) -> Vec<Entity> {
        self.list.iter().map(|flight| flight.entity).collect()
    }
}

/// Send a collected pickup home to the gun.
pub fn start(world: &mut World, at: (i32, i32, i32)) {
    // The reward is drawn in the container's own space, like everything the
    // simulation owns, but its flight is measured in the player's: the pickup's
    // place is read out into the play space here, and turned back into the
    // container's on every frame it is drawn.
    let pose = *world.resource::<CubePose>();
    let from = pose.to_world(cell_center(at.0, at.1, at.2));
    let ball = world.resource::<Game>().0.ball_type;
    let entity = super::balls::spawn_recalled(world, ball, pose.to_local(from));
    let secs = ((super::rules::home_target(world) - from).length() / COLLECT_FLIGHT_SPEED)
        .max(COLLECT_FLIGHT_MIN);
    world.resource_mut::<Flights>().list.push(Flight {
        entity,
        from,
        elapsed: 0.0,
        secs,
    });
}

/// Move every pickup on, and land the ones that have reached the gun.
pub fn update(world: &mut World, dt: f32) {
    if world.resource::<Flights>().list.is_empty() {
        return;
    }
    let target = super::rules::home_target(world);
    let pose = *world.resource::<CubePose>();
    // Pickup particles and sounds live in the scene's own space, exactly like
    // the container and the gun. The flight is authored in the play space, so its
    // landing point has to be brought back here before it is drawn.
    let target_in_scene = pose.to_local(target);
    let mut list = std::mem::take(&mut world.resource_mut::<Flights>().list);
    for flight in list.iter_mut() {
        flight.elapsed += dt;
        let t = (flight.elapsed / flight.secs).clamp(0.0, 1.0);
        // Ease out, so the reward decelerates into the gun.
        let k = 1.0 - (1.0 - t) * (1.0 - t);
        // The leg is flown in the play space and ends on the muzzle, so the
        // reward lands at the gun however the container is being worked.
        let at = flight.from.lerp(target, k);
        if let Some(mut transform) = world.get_mut::<Transform>(flight.entity) {
            transform.translation = pose.to_local(at);
            // And it shrinks away as it closes, so a pickup on its way in is
            // never a blob filling the container.
            let close = ((t - COLLECT_SHRINK_FROM) / (1.0 - COLLECT_SHRINK_FROM)).clamp(0.0, 1.0);
            transform.scale = Vec3::splat(1.0 - COLLECT_SHRINK * close);
        }
    }
    list.retain(|flight| {
        if flight.elapsed < flight.secs {
            return true;
        }
        // The reward has reached the gun. It lands with the same burst, catch
        // sound and controller tick as a ball returning from the container.
        super::feedback::home(world, target_in_scene, None);
        super::magazine::landed_pickup(world);
        despawn_recursive(world, flight.entity);
        false
    });
    world.resource_mut::<Flights>().list = list;
}

/// How many pickups are still in the air, for the tests and the readout.
pub fn in_flight(world: &World) -> usize {
    world.resource::<Flights>().list.len()
}

/// The event that starts a flight, kept here so the mapping stays in one place.
pub fn on_event(world: &mut World, event: &Event) -> bool {
    match event {
        Event::BallPickup { at } => {
            start(world, *at);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::{Aim, Game};
    use crate::game::effects::test_support::world_with;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::{
        AudioStreamPlayer2D, Color, Haptic, Mesh3D, Particles3D, Quat, XrError, XrFrame, XrHand,
        XrInterface, XrRuntime, XrSessionState,
    };

    /// A world with the container turned as asked and its simulation told the muzzle
    /// the view is aiming with, as the game does every frame. The reward's home
    /// target is then the gun the player sees: [`muzzle`].
    fn aiming_world(seed: u64, turn: Quat) -> World {
        let mut world = world_with(seed);
        world.resource_mut::<CubePose>().rotation = turn;
        let (local_muzzle, local_dir) = {
            let pose = *world.resource::<CubePose>();
            let aim = world.resource::<Aim>();
            (pose.to_local(aim.muzzle), aim.local_dir)
        };
        world
            .resource_mut::<Game>()
            .0
            .track(local_muzzle, local_dir);
        world
    }

    /// The player's eye, in the play space, so a test can tell how close a
    /// reward came to flying through it.
    fn eye(world: &World) -> Vec3 {
        world.resource::<Aim>().head
    }

    /// The gun the reward is aimed at, in the play space: the same point the
    /// last leg of a ball's flight ends on.
    fn muzzle(world: &World) -> Vec3 {
        crate::game::rules::home_target(world)
    }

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

    fn install_headset(world: &mut World) -> Probe {
        let probe = Probe::default();
        world.insert_resource(XrRuntime::new(Box::new(Controllers(probe.clone()))));
        probe
    }

    /// Where a flying pickup is, in the play space: the flight itself is drawn
    /// in the container's own space, so what the player sees is the container's own turn
    /// laid on top of it.
    fn seen(world: &World, entity: Entity) -> Vec3 {
        let pose = *world.resource::<CubePose>();
        pose.to_world(
            world
                .get::<Transform>(entity)
                .expect("a flying pickup")
                .translation,
        )
    }

    /// Fly one reward from `cell` to the end and report where it was last seen,
    /// in the play space.
    fn fly_to_the_end(world: &mut World, cell: (i32, i32, i32)) -> Vec3 {
        start(world, cell);
        let entity = world.resource::<Flights>().list[0].entity;
        let mut landed = seen(world, entity);
        let mut elapsed = 0.0;
        while in_flight(world) > 0 && elapsed < 5.0 {
            update(world, 1.0 / 60.0);
            elapsed += 1.0 / 60.0;
            if world.get::<Transform>(entity).is_some() {
                landed = seen(world, entity);
            }
        }
        landed
    }

    #[test]
    fn a_flight_ends_at_the_gun_and_leaves_nothing_behind() {
        let mut world = aiming_world(1, Quat::IDENTITY);
        start(&mut world, (4, 4, 4));
        let entity = world.resource::<Flights>().list[0].entity;
        assert!(world.resource::<Flights>().list[0].secs >= COLLECT_FLIGHT_MIN);

        let mut elapsed = 0.0;
        let mut biggest: f32 = 0.0;
        let mut last_scale = 1.0;
        let mut distance = f32::MAX;
        let mut landed = seen(&world, entity);
        while in_flight(&world) > 0 && elapsed < 5.0 {
            update(&mut world, 1.0 / 60.0);
            elapsed += 1.0 / 60.0;
            if let Some(transform) = world.get::<Transform>(entity) {
                biggest = biggest.max(transform.scale.x);
                last_scale = transform.scale.x;
                landed = seen(&world, entity);
                distance = distance.min(landed.distance(eye(&world)));
            }
        }

        assert_eq!(in_flight(&world), 0);
        assert!(
            world.get_entity(entity).is_err(),
            "the pickup is gone once it reaches the gun"
        );
        assert!(
            distance > 0.2,
            "a reward must not fly through the player's eye: it came within {distance} m"
        );
        assert!(biggest > 0.99, "a reward arrives at full size ({biggest})");
        assert!(
            last_scale < 0.5,
            "and shrinks away as it lands, so it never fills the view: {last_scale}"
        );
        assert!(
            landed.distance(muzzle(&world)) < 0.05,
            "and lands on the muzzle: {:.3} m off",
            landed.distance(muzzle(&world))
        );
    }

    #[test]
    fn a_collected_pickup_wears_the_current_balls_model_and_recall_colour() {
        let mut world = aiming_world(2, Quat::IDENTITY);
        world.resource_mut::<Game>().0.ball_type = crate::sim::BallType::Dart;
        start(&mut world, (4, 4, 4));
        let entity = world.resource::<Flights>().list[0].entity;
        let mesh = world.get::<Mesh3D>(entity).expect("the reward mesh");

        assert_eq!(mesh.color, recalled_ball_color(crate::sim::BallType::Dart));
        assert!(
            mesh.emissive != ball_glow_color(crate::sim::BallType::Dart),
            "the reward wears the dim glow of a recalled shot"
        );
        let mut children = QueryState::<&draclyn::ChildOf>::new(&mut world);
        assert!(
            !children.iter(&world).any(|child| child.0 == entity),
            "the selected ball's pickup return is only its sphere"
        );
    }

    /// A reward landing is a home moment: it gets the same blue burst, catch
    /// sound and controller tick as a ball returning from the container.
    #[test]
    fn a_reward_landing_uses_the_ball_home_feedback() {
        let mut world = aiming_world(11, Quat::IDENTITY);
        world.insert_resource(crate::game::audio::Sfx::new());
        let probe = install_headset(&mut world);

        fly_to_the_end(&mut world, (4, 4, 4));

        assert_eq!(
            probe.pulses(),
            vec![(XrHand::Right, crate::game::haptics::home_pulse())],
            "the reward ticks the gun hand when it lands"
        );
        let mut sounds = QueryState::<(&AudioStreamPlayer2D, &Transform)>::new(&mut world);
        let places: Vec<Vec3> = sounds
            .iter(&world)
            .map(|(_, transform)| transform.translation)
            .collect();
        let gun = world
            .resource::<CubePose>()
            .to_local(crate::game::rules::home_target(&world));
        assert_eq!(places.len(), 1, "the reward plays one catch");
        assert!(
            places[0].distance(gun) < 1e-3,
            "the catch is heard at the muzzle: {:?} vs {:?}",
            places[0],
            gun
        );
        let mut bursts = QueryState::<(&Particles3D, &Transform)>::new(&mut world);
        let effects: Vec<(Color, Vec3)> = bursts
            .iter(&world)
            .map(|(particles, transform)| (particles.material.color, transform.translation))
            .collect();
        assert_eq!(effects.len(), 1, "the reward plays one home burst");
        assert_eq!(effects[0].0, HOME_BURST_COLOR);
        assert!(
            effects[0].1.distance(gun) < 1e-3,
            "the blue burst marks the muzzle: {:?} vs {:?}",
            effects[0].1,
            gun
        );
    }

    #[test]
    fn the_ammo_ui_adds_the_bonus_only_when_the_pickup_lands() {
        let mut world = aiming_world(12, Quat::IDENTITY);
        let gun = world.spawn(Transform::default()).id();
        let magazine = crate::game::magazine::spawn(&mut world, gun).unwrap();
        world.insert_resource(magazine);
        world.resource_mut::<Game>().0.bonus = 1;
        crate::game::magazine::update(&mut world, 0.0);
        assert_eq!(
            world.resource::<crate::game::magazine::Magazine>().shown(),
            Some((1, 1)),
            "the contact alone does not change the UI"
        );

        start(&mut world, (4, 4, 4));
        let mut guard = 0;
        while in_flight(&world) > 0 {
            guard += 1;
            assert!(guard < 600, "the pickup never reached the gun");
            update(&mut world, 1.0 / 60.0);
            crate::game::magazine::update(&mut world, 0.0);
            if in_flight(&world) > 0 {
                assert_eq!(
                    world.resource::<crate::game::magazine::Magazine>().shown(),
                    Some((1, 1)),
                    "the reward is not counted while it is still flying"
                );
            }
        }
        assert_eq!(
            world.resource::<crate::game::magazine::Magazine>().shown(),
            Some((2, 2)),
            "the landing feedback and the UI +1 happen on the same frame"
        );
    }

    #[test]
    fn a_pickup_still_flying_at_round_end_is_withheld_until_it_lands() {
        let mut world = aiming_world(13, Quat::IDENTITY);
        let gun = world.spawn(Transform::default()).id();
        let magazine = crate::game::magazine::spawn(&mut world, gun).unwrap();
        world.insert_resource(magazine);
        start(&mut world, (4, 4, 4));

        {
            let sim = &mut world.resource_mut::<Game>().0;
            sim.magazine = 2;
            sim.bonus = 0;
        }
        crate::game::magazine::settle_round(&mut world);
        crate::game::magazine::update(&mut world, 0.0);
        assert_eq!(
            world.resource::<crate::game::magazine::Magazine>().shown(),
            Some((1, 1)),
            "the bonus already in the magazine is withheld while its pickup flies"
        );

        let mut guard = 0;
        while in_flight(&world) > 0 {
            guard += 1;
            assert!(guard < 600, "the pickup never reached the gun");
            update(&mut world, 1.0 / 60.0);
            crate::game::magazine::update(&mut world, 0.0);
        }
        assert_eq!(
            world.resource::<crate::game::magazine::Magazine>().shown(),
            Some((2, 2)),
            "the landing releases the deferred bonus into the readout"
        );
    }

    #[test]
    fn a_reward_never_fills_the_view_on_its_way_in() {
        let mut world = aiming_world(7, Quat::IDENTITY);
        start(&mut world, (8, 8, 8));
        let entity = world.resource::<Flights>().list[0].entity;

        let mut widest: f32 = 0.0;
        let mut elapsed = 0.0;
        while in_flight(&world) > 0 && elapsed < 5.0 {
            update(&mut world, 1.0 / 60.0);
            elapsed += 1.0 / 60.0;
            let Some(transform) = world.get::<Transform>(entity) else {
                break;
            };
            let distance = seen(&world, entity).distance(eye(&world)).max(0.05);
            let radius = crate::sim::BallType::Standard.diameter() * 0.5 * transform.scale.x;
            widest = widest.max((radius / distance).atan());
        }

        // A quarter of the screen's half-angle is the point at which a reward
        // stops reading as a reward and starts reading as an obstruction.
        assert!(
            widest < 0.22,
            "a flying reward covered {:.0} degrees of the view",
            widest.to_degrees()
        );
    }

    /// The reward comes home the way a ball does: its flight is measured in the
    /// play space and ends on the muzzle, the point a ball's last leg ends on.
    /// Turning the container has to turn the flight's start with it and leave its end
    /// on the gun: a reward that follows the container's own pose instead lands
    /// somewhere the player is not.
    #[test]
    fn a_reward_lands_on_the_muzzle_however_the_container_is_turned() {
        for turn in [
            Quat::IDENTITY,
            Quat::from_rotation_y(1.1),
            Quat::from_rotation_y(2.4) * Quat::from_rotation_x(-0.9),
        ] {
            let mut world = aiming_world(3, turn);
            start(&mut world, (4, 4, 4));
            let entity = world.resource::<Flights>().list[0].entity;
            assert!(
                seen(&world, entity)
                    .distance(world.resource::<CubePose>().to_world(cell_center(4, 4, 4)))
                    < 1e-4,
                "the reward starts at the pickup, wherever the container is turned"
            );

            let landed = fly_to_the_end(&mut world, (4, 4, 4));
            let gun = muzzle(&world);
            assert!(
                landed.distance(gun) < 0.05,
                "the reward ended {:.3} m from the gun with the container turned {turn:?}",
                landed.distance(gun)
            );
        }
    }
}
