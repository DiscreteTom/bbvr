//! The copy of the gun a shot leaves at the spot it was fired from.
//!
//! The gun rides the player's hand, so the round's balls keep leaving the point
//! the trigger was pulled at while the gun itself moves on with the hand. This
//! is what marks that point: a paler copy of the gun's body, standing where the
//! volley's own origin is in the container. It goes up the instant the trigger is
//! pulled and comes down once the whole volley has left the muzzle — its job is
//! done the moment the last ball is out, not when the last one is home.
//!
//! The copy carries no number and no aim line — it is a marker, not a second
//! gun — and it lives in the container's own space, so it stays on the spot the shot
//! came from however the player works the container afterwards.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{Transform, Vec3};

use super::components::{CubePose, Game, RigRefs};
use crate::sim::State;

/// The marker: the copy's root, and the pose the gun was fired with, read in the
/// container's own space. `None` until the run's first shot.
#[derive(Resource)]
pub struct Ghost {
    root: Entity,
    at: Option<Transform>,
}

impl Ghost {
    pub fn new(root: Entity) -> Self {
        Self { root, at: None }
    }
}

/// Mark the spot the gun is standing at, in the container's own space, as the place
/// this volley was fired from.
///
/// Called the moment a trigger pull actually starts a round: the gun is still in
/// the pose it fired with, so its own transform is what is recorded.
pub fn mark(world: &mut World) {
    let Some(gun) = world
        .get_resource::<RigRefs>()
        .and_then(|refs| world.get::<Transform>(refs.gun).copied())
    else {
        return;
    };
    let pose = *world.resource::<CubePose>();
    let at = Transform {
        translation: pose.to_local(gun.translation),
        rotation: pose.rotation.inverse() * gun.rotation,
        ..Default::default()
    };
    if let Some(mut ghost) = world.get_resource_mut::<Ghost>() {
        ghost.at = Some(at);
    }
}

/// Stand the copy on the spot the shot was fired from, for as long as the volley
/// is still coming out of the muzzle. A shot with no marker, a volley that has
/// fully left the gun, and a round that is over all leave it put away.
pub fn update(world: &mut World) {
    let Some((root, at)) = world
        .get_resource::<Ghost>()
        .map(|ghost| (ghost.root, ghost.at))
    else {
        return;
    };
    let emitting = world
        .get_resource::<Game>()
        .is_some_and(|game| game.0.state == State::Resolving && game.0.pending > 0);
    let Some(mut transform) = world.get_mut::<Transform>(root) else {
        return;
    };
    if let Some(at) = at {
        transform.translation = at.translation;
        transform.rotation = at.rotation;
    }
    transform.scale = if emitting && at.is_some() {
        Vec3::ONE
    } else {
        Vec3::ZERO
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::spawn::{CubeParts, FaceParts};
    use crate::sim::Sim;
    use draclyn::Quat;

    /// A world with the copy in it, put away, and a run to mark shots in.
    fn world_with_ghost() -> (World, Entity) {
        let mut world = World::new();
        let root = world
            .spawn(Transform {
                scale: Vec3::ZERO,
                ..Default::default()
            })
            .id();
        world.insert_resource(Ghost::new(root));
        (world, root)
    }

    /// The entity registry the marker reads the gun out of.
    fn refs_with_gun(gun: Entity) -> RigRefs {
        RigRefs {
            origin: gun,
            camera: gun,
            gun,
            aim_line: Vec::new(),
            barrel: gun,
            cube: CubeParts {
                root: gun,
                faces: std::array::from_fn(|_| FaceParts {
                    glass: gun,
                    frame: Vec::new(),
                    ribs: Vec::new(),
                }),
            },
            cage: crate::game::physics::ContainerCage { faces: [gun; 6] },
            light: gun,
            impact_flashes: Vec::new(),
            laser_beams: Vec::new(),
        }
    }

    /// The spot is the gun's own, read in the container's own space: where the volley
    /// leaves from, not where the hand has since carried the gun.
    #[test]
    fn the_marker_records_the_gun_s_fire_pose_in_the_container() {
        let (mut world, _) = world_with_ghost();
        let gun_rotation = Quat::from_rotation_y(0.7) * Quat::from_rotation_x(0.2);
        let gun_muzzle = Vec3::new(0.4, 1.3, -0.6);
        let gun = world
            .spawn(Transform {
                translation: gun_muzzle,
                rotation: gun_rotation,
                ..Default::default()
            })
            .id();
        world.insert_resource(refs_with_gun(gun));
        let pose = CubePose {
            translation: Vec3::new(0.2, 1.1, -0.8),
            rotation: Quat::from_rotation_y(1.9) * Quat::from_rotation_x(-0.3),
            ..Default::default()
        };
        world.insert_resource(pose);

        mark(&mut world);

        let at = world.resource::<Ghost>().at.expect("the shot is marked");
        assert!(
            (at.translation - pose.to_local(gun_muzzle)).length() < 1e-5,
            "the marker stands at the muzzle, in the container's own space: {:?}",
            at.translation
        );
        // The gun's whole orientation comes with it, roll included, so the copy
        // is the same pose the shot was fired with.
        let want = pose.rotation.inverse() * (gun_rotation * Vec3::X);
        assert!(
            (at.rotation * Vec3::X - want).length() < 1e-4,
            "and it wears the gun's own turn: {:?}",
            at.rotation
        );
    }

    /// The copy stands only while the volley is still leaving the muzzle. Once
    /// the last ball is out its job is done, and the round's end never brings it
    /// back.
    #[test]
    fn the_marker_stands_until_the_volley_has_left_the_gun() {
        let (mut world, root) = world_with_ghost();
        let mut sim = Sim::new(1);
        sim.state = State::Resolving;
        sim.pending = 3;
        world.insert_resource(Game(sim));
        world.resource_mut::<Ghost>().at = Some(Transform {
            translation: Vec3::new(0.1, 0.2, 0.3),
            ..Default::default()
        });

        update(&mut world);

        let placed = *world.get::<Transform>(root).expect("the copy is placed");
        assert_eq!(placed.scale, Vec3::ONE, "a volley coming out is marked");
        assert_eq!(placed.translation, Vec3::new(0.1, 0.2, 0.3));

        // The last ball leaves the muzzle: the marker's job is done, even
        // though the round goes on resolving with balls still in the air.
        world.resource_mut::<Game>().0.pending = 0;
        update(&mut world);
        assert_eq!(
            world.get::<Transform>(root).expect("the copy").scale,
            Vec3::ZERO,
            "once the whole volley is out, the copy goes away"
        );

        world.resource_mut::<Game>().0.state = State::Ready;
        update(&mut world);

        assert_eq!(
            world.get::<Transform>(root).expect("the copy").scale,
            Vec3::ZERO,
            "and the round's end never brings it back"
        );
    }

    #[test]
    fn there_is_no_marker_before_the_first_shot() {
        let (mut world, root) = world_with_ghost();
        let mut sim = Sim::new(1);
        sim.state = State::Resolving;
        world.insert_resource(Game(sim));

        update(&mut world);

        assert_eq!(
            world.get::<Transform>(root).expect("the copy").scale,
            Vec3::ZERO,
            "nothing has been fired yet"
        );
    }
}
