//! The ball pickup, on its way to the player.
//!
//! A pickup that simply disappears and increments a number is a counter. A
//! pickup that flies to the player's hands is a thing the player earned, and it
//! is visible from wherever they happened to be looking.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{despawn_recursive, Color, Mesh3D, Sphere3D, Transform, Vec3};

use crate::game::components::{Aim, CubePose};
use crate::game::effects::scaled;
use crate::game::tuning::*;
use crate::sim::grid::cell_center;
use crate::sim::Event;

/// One collected ball pickup, on its way to the player.
struct Flight {
    entity: Entity,
    from: Vec3,
    elapsed: f32,
    secs: f32,
}

/// Every pickup currently in flight.
#[derive(Resource, Default)]
pub struct Flights {
    list: Vec<Flight>,
}

/// Send a collected pickup to the player.
pub fn start(world: &mut World, at: (i32, i32, i32), color: Color, radius: f32) {
    // The cube's own space is the space the scene draws in.
    let from = cell_center(at.0, at.1, at.2);
    let entity = world
        .spawn((
            Mesh3D::sphere_with(
                Sphere3D {
                    radius,
                    height: radius * 2.0,
                    radial_segments: 10,
                    rings: 6,
                    ..Default::default()
                },
                color,
            )
            .single_sided()
            .emissive_color(scaled(color, 0.5)),
            Transform {
                translation: from,
                ..Default::default()
            },
        ))
        .id();
    let to = arrival_point(world);
    let secs = ((to - from).length() / COLLECT_FLIGHT_SPEED).max(COLLECT_FLIGHT_MIN);
    world.resource_mut::<Flights>().list.push(Flight {
        entity,
        from,
        elapsed: 0.0,
        secs,
    });
}

/// Move every pickup on, and land the ones that have arrived.
pub fn update(world: &mut World, dt: f32) {
    if world.resource::<Flights>().list.is_empty() {
        return;
    }
    let arrival = arrival_point(world);
    let mut list = std::mem::take(&mut world.resource_mut::<Flights>().list);
    for flight in list.iter_mut() {
        flight.elapsed += dt;
        let t = (flight.elapsed / flight.secs).clamp(0.0, 1.0);
        // Ease out, so the reward decelerates into the player's hands.
        let k = 1.0 - (1.0 - t) * (1.0 - t);
        if let Some(mut transform) = world.get_mut::<Transform>(flight.entity) {
            transform.translation = flight.from.lerp(arrival, k);
            // And it shrinks away as it closes, so a pickup on its way in is
            // never a blob filling the room.
            let close = ((t - COLLECT_SHRINK_FROM) / (1.0 - COLLECT_SHRINK_FROM)).clamp(0.0, 1.0);
            transform.scale = Vec3::splat(1.0 - COLLECT_SHRINK * close);
        }
    }
    list.retain(|flight| {
        if flight.elapsed < flight.secs {
            return true;
        }
        despawn_recursive(world, flight.entity);
        false
    });
    world.resource_mut::<Flights>().list = list;
}

/// Where pickups land: in the player's hands, not on their face.
///
/// The flight is drawn in the room's own space, like everything else the
/// simulation owns, and the player is out in the play space. Bringing the
/// arrival point back into the room is what keeps the reward aimed at the hands:
/// reading it as a room coordinate instead lands it wherever the room's own
/// turn happens to put it, which is nowhere near the player once they turn the
/// room.
fn arrival_point(world: &World) -> Vec3 {
    let aim = world.resource::<Aim>();
    let pose = world.resource::<CubePose>();
    let at = aim.head + aim.dir * COLLECT_ARRIVAL_AHEAD + Vec3::Y * COLLECT_ARRIVAL_BELOW;
    pose.to_local(at)
}

/// How many pickups are still in the air, for the tests and the readout.
pub fn in_flight(world: &World) -> usize {
    world.resource::<Flights>().list.len()
}

/// The event that starts a flight, kept here so the mapping stays in one place.
pub fn on_event(world: &mut World, event: &Event) -> bool {
    match event {
        Event::BallPickup { at } => {
            start(world, *at, PICKUP_COLOR, PICKUP_MESH_RADIUS);
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::effects::test_support::world_with;
    use draclyn::Quat;

    /// The eye the flight is aimed at, in the play space.
    fn eye(world: &World) -> Vec3 {
        world.resource::<Aim>().head
    }

    /// Where a flying pickup is, in the play space: the flight itself is drawn
    /// in the room's own space, so what the player sees is the room's own turn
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

    #[test]
    fn a_flight_ends_at_the_player_and_leaves_nothing_behind() {
        let mut world = world_with(1);
        start(&mut world, (4, 4, 4), PICKUP_COLOR, PICKUP_MESH_RADIUS);
        let entity = world.resource::<Flights>().list[0].entity;
        assert!(world.resource::<Flights>().list[0].secs >= COLLECT_FLIGHT_MIN);

        let mut elapsed = 0.0;
        let mut biggest: f32 = 0.0;
        let mut last_scale = 1.0;
        let mut distance = f32::MAX;
        while in_flight(&world) > 0 && elapsed < 5.0 {
            update(&mut world, 1.0 / 60.0);
            elapsed += 1.0 / 60.0;
            if let Some(transform) = world.get::<Transform>(entity) {
                biggest = biggest.max(transform.scale.x);
                last_scale = transform.scale.x;
                distance = distance.min(seen(&world, entity).distance(eye(&world)));
            }
        }

        assert_eq!(in_flight(&world), 0);
        assert!(
            world.get_entity(entity).is_err(),
            "the pickup is gone once it reaches the player"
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
    }

    #[test]
    fn a_reward_never_fills_the_view_on_its_way_in() {
        let mut world = world_with(7);
        start(&mut world, (8, 8, 8), PICKUP_COLOR, PICKUP_MESH_RADIUS);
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
            let radius = PICKUP_MESH_RADIUS * transform.scale.x;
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

    /// The flight is drawn in the room's own space and aimed at the player,
    /// who is out in the play space. Turning the room has to turn the flight's
    /// start with it and leave its end where the hands are: a reward that
    /// follows the room's own pose instead lands somewhere the player is not.
    #[test]
    fn a_reward_lands_in_the_player_s_hands_however_the_room_is_turned() {
        for turn in [
            Quat::IDENTITY,
            Quat::from_rotation_y(1.1),
            Quat::from_rotation_y(2.4) * Quat::from_rotation_x(-0.9),
        ] {
            let mut world = world_with(3);
            world.resource_mut::<CubePose>().rotation = turn;
            let (head, dir) = {
                let aim = world.resource::<Aim>();
                (aim.head, aim.dir)
            };
            start(&mut world, (4, 4, 4), PICKUP_COLOR, PICKUP_MESH_RADIUS);
            let entity = world.resource::<Flights>().list[0].entity;
            assert!(
                seen(&world, entity)
                    .distance(world.resource::<CubePose>().to_world(cell_center(4, 4, 4)))
                    < 1e-4,
                "the reward starts at the pickup, wherever the room is turned"
            );

            let mut landed = seen(&world, entity);
            let mut elapsed = 0.0;
            while in_flight(&world) > 0 && elapsed < 5.0 {
                update(&mut world, 1.0 / 60.0);
                elapsed += 1.0 / 60.0;
                if world.get::<Transform>(entity).is_some() {
                    landed = seen(&world, entity);
                }
            }

            let hands = head + dir * COLLECT_ARRIVAL_AHEAD + Vec3::Y * COLLECT_ARRIVAL_BELOW;
            assert!(
                landed.distance(hands) < 0.06,
                "the reward ended {:.3} m from the hands with the room turned {turn:?}",
                landed.distance(hands)
            );
        }
    }
}
