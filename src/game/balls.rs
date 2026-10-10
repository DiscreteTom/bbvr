//! The balls in flight: one physics body and one mesh per ball.
//!
//! A ball is a dynamic body in the cube's own space. The physics engine flies
//! it — straight, off the room's five closed faces, off the blocks — and the
//! view draws it wherever the engine says it is. The rules never touch its
//! pose; they read it back each frame (see [`super::rules`]).
//!
//! A ball carries [`FixedStepInterpolation`], so its mesh renders the blend of
//! the last two fixed-step poses: the ball glides on a high-refresh display
//! instead of advancing in 60 Hz steps. The pose the physics engine wrote stays
//! exact — the rules read it back from the physics world, not the render one.
//!
//! Every ball is drawn the same size and in the same colour: how a shot is
//! going is read from where the balls are, never from what they look like.

use draclyn::ecs::prelude::{Component, Entity, Resource, World};
use draclyn::{
    despawn_recursive, Collider3D, ColliderShape3D, FixedStepInterpolation, LayerSet, Mesh3D,
    PhysicsWorld3D, RigidBody3D, RigidBodyType3D, Transform, Vec3,
};

use crate::sim::BallType;

use super::physics::{ball_mask, Layer};
use super::tuning::*;

/// Marks the physics body the run's ball with this id.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BallBody(pub u32);

/// Which entity is drawing which ball, by the simulation's own id.
///
/// Ball ids never repeat within a run, so a list that reorders as balls come
/// home never confuses the view: it looks a ball up by the id the rules use.
#[derive(Resource, Default)]
pub struct Balls {
    live: Vec<(u32, Entity)>,
}

impl Balls {
    pub fn entity(&self, id: u32) -> Option<Entity> {
        self.live
            .iter()
            .find(|(known, _)| *known == id)
            .map(|(_, entity)| *entity)
    }

    /// Every ball the view is drawing, in the simulation's own order.
    ///
    /// This is a snapshot rather than a borrow: every caller walks it while
    /// changing the world around it.
    pub fn live(&self) -> Vec<(u32, Entity)> {
        self.live.clone()
    }

    pub fn count(&self) -> usize {
        self.live.len()
    }

    pub fn is_empty(&self) -> bool {
        self.live.is_empty()
    }
}

/// Put one ball of the volley into the world, at the muzzle it was fired from.
///
/// The muzzle and the direction are in the cube's own space; the direction the
/// body is launched along is a *physics-space* quantity, like every other
/// velocity the physics API takes, so it needs no conversion.
pub fn spawn(world: &mut World, id: u32, muzzle: Vec3, aim: Vec3, ball: BallType) -> Entity {
    let radius = ball.diameter() * 0.5;
    let entity = world
        .spawn((
            BallBody(id),
            ball_mesh(ball, radius),
            RigidBody3D {
                body_type: RigidBodyType3D::Dynamic,
                // A ball is a mirror, not a spinning top: the lock keeps the
                // solver from turning a bounce into spin.
                lock_rotation: true,
                // A ball is small and quick: CCD is the insurance against one
                // stepping past a face between two fixed steps.
                ccd: true,
                initial_linear_velocity: aim.normalize_or_zero() * ball.speed(),
                ..Default::default()
            },
            Collider3D {
                shape: ColliderShape3D::Ball(radius),
                friction: 0.0,
                restitution: 1.0,
                sensor: false,
                layer: LayerSet::of(Layer::Ball),
                mask: ball_mask(),
            },
            // The physics writeback moves the body on the fixed step, so the
            // mesh renders from the blended pose instead of stepping at 60 Hz.
            FixedStepInterpolation::default(),
            SpeedCheck::new(),
            Transform {
                // The muzzle is already in the cube's own space, which is the
                // space the physical world lives in.
                translation: muzzle,
                ..Default::default()
            },
        ))
        .id();
    world.resource_mut::<Balls>().live.push((id, entity));
    entity
}

/// The mesh a ball is drawn with: a sphere of the ball's own radius, so what
/// the player sees is the body the physics world flies.
///
/// The engine builds a UV sphere whose vertices sit exactly on that radius, and
/// uses its own default tessellation. A coarse sphere's faces are chords inside
/// the radius, so the silhouette reads as a ball a little smaller than the
/// collider that actually bounces; the default is fine enough for that to be
/// under half a millimetre, which is what makes the mesh and the collision line
/// up. The test `the_drawn_ball_keeps_the_collider_it_flew_with` holds it.
fn ball_mesh(ball: BallType, radius: f32) -> Mesh3D {
    Mesh3D::sphere(radius, ball_color(ball))
        .single_sided()
        .emissive_color(ball_glow_color(ball))
}

/// Take a ball out of the world, because it is home.
pub fn despawn(world: &mut World, id: u32) {
    let Some(entity) = world.resource::<Balls>().entity(id) else {
        return;
    };
    despawn_recursive(world, entity);
    world
        .resource_mut::<Balls>()
        .live
        .retain(|(known, _)| *known != id);
}

/// Drop every ball, because the next run draws a different set.
pub fn forget(world: &mut World) {
    let live = world.resource::<Balls>().live();
    for (_, entity) in live {
        despawn_recursive(world, entity);
    }
    world.resource_mut::<Balls>().live.clear();
}

/// Fly a ball along `dir` at `speed`, in the cube's own space.
///
/// This is how a scrambler turns a ball: the direction changes, the speed the
/// design gives the ball never does.
pub fn steer(world: &mut World, id: u32, dir: Vec3, speed: f32) {
    fly(world, id, dir.normalize_or_zero() * speed);
}

/// Set a ball's velocity outright, in the cube's own space.
///
/// A scrambler and the speed check both fly a ball along a direction at the
/// ball's own speed, and go through [`steer`]. The last leg home is the one
/// flight measured in the play space rather than the room's own, so it is the
/// one caller that needs the whole velocity: take the room's own motion out of
/// the run at the gun and hand the rest over in the room's own axes (see the
/// game's `rules::fly_home`).
pub fn fly(world: &mut World, id: u32, velocity: Vec3) {
    let Some(entity) = world.resource::<Balls>().entity(id) else {
        return;
    };
    let Some(mut physics) = world.get_resource_mut::<PhysicsWorld3D>() else {
        return;
    };
    physics.set_velocity(entity, velocity, Vec3::ZERO);
}

/// Start or stop a ball colliding with the room and the blocks.
///
/// A ball on its way home is done with the cube: it has left through the
/// window, and nothing out here should be able to turn it around.
pub fn set_colliding(world: &mut World, id: u32, colliding: bool) {
    let Some(entity) = world.resource::<Balls>().entity(id) else {
        return;
    };
    let Some(mut collider) = world.get_mut::<Collider3D>(entity) else {
        return;
    };
    let mask = if colliding {
        ball_mask()
    } else {
        LayerSet::NONE
    };
    if collider.mask != mask {
        collider.mask = mask;
    }
}

/// The ball's speed, in meters per second, or `None` when the physics world
/// does not know the ball yet.
pub fn speed(world: &World, id: u32) -> Option<f32> {
    let entity = world.resource::<Balls>().entity(id)?;
    let physics = world.get_resource::<PhysicsWorld3D>()?;
    physics.velocity(entity).map(|(linear, _)| linear.length())
}

/// How long until a ball's speed is checked again against the speed its ball
/// type flies at.
///
/// The check is deliberately rare — twice a second — so a ball's flight is the
/// engine's own, and the design's "no energy loss" is only held where the
/// engine cannot hold it (see [`super::rules`]).
#[derive(Component, Clone, Copy, Debug)]
pub struct SpeedCheck(f32);

impl SpeedCheck {
    pub fn new() -> Self {
        Self(SPEED_CHECK_SECS)
    }

    /// Count the frame down, and report whether this frame is a check.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.0 -= dt;
        if self.0 > 0.0 {
            return false;
        }
        self.0 += SPEED_CHECK_SECS;
        true
    }
}

impl Default for SpeedCheck {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::tuning::CUBE_HALF;
    use draclyn::ecs::prelude::World;

    fn world_with_pose() -> World {
        let mut world = World::new();
        world.insert_resource(Balls::default());
        world
    }

    #[test]
    fn a_ball_is_a_body_at_the_muzzle_it_was_fired_from() {
        let mut world = world_with_pose();
        let muzzle = Vec3::new(0.0, 0.0, -CUBE_HALF - 0.3);
        let entity = spawn(&mut world, 7, muzzle, Vec3::Z, BallType::Standard);

        let body = world.get::<RigidBody3D>(entity).expect("a body");
        assert_eq!(body.body_type, RigidBodyType3D::Dynamic);
        assert!(body.lock_rotation, "a ball never spins");
        assert!(body.ccd, "and never steps past a face unnoticed");
        let velocity = body.initial_linear_velocity;
        assert!(
            velocity.z > 0.0 && (velocity.length() - BallType::Standard.speed()).abs() < 1e-5,
            "launched along the shot at the ball's own speed: {velocity:?}"
        );

        let radius = BallType::Standard.diameter() * 0.5;
        let collider = world.get::<Collider3D>(entity).expect("a collider");
        assert_eq!(collider.shape, ColliderShape3D::Ball(radius));
        assert_eq!(collider.friction, 0.0);
        assert_eq!(collider.restitution, 1.0);
        assert_eq!(collider.mask, ball_mask());
        assert!(
            world.get::<FixedStepInterpolation>(entity).is_some(),
            "a ball renders from the interpolated pose, not the stepped one"
        );

        let transform = world.get::<Transform>(entity).expect("a place");
        assert!(
            (transform.translation - muzzle).length() < 1e-5,
            "the ball starts at the muzzle, in the cube's own space"
        );
        assert_eq!(world.resource::<Balls>().entity(7), Some(entity));
    }

    #[test]
    fn a_ball_that_comes_home_leaves_nothing_behind() {
        let mut world = world_with_pose();
        let entity = spawn(&mut world, 1, Vec3::ZERO, Vec3::Z, BallType::Standard);
        despawn(&mut world, 1);
        assert!(world.get_entity(entity).is_err());
        assert_eq!(world.resource::<Balls>().entity(1), None);
    }

    #[test]
    fn the_speed_is_checked_twice_a_second() {
        let mut check = SpeedCheck::new();
        let dt = 1.0 / 60.0;
        let mut checks = 0;
        for _ in 0..600 {
            if check.tick(dt) {
                checks += 1;
            }
        }
        assert_eq!(checks, 20, "ten seconds of flight, two checks a second");
    }

    /// What the player sees is the ball the physics world flies: the mesh and
    /// the collider are the same sphere.
    ///
    /// A UV sphere's vertices sit on its radius, but its flat faces are chords
    /// inside it, so a coarse one reads as a ball smaller than the collider that
    /// bounces it. The mesh is fine enough that the worst direction is within a
    /// couple of percent of the collider — under half a millimetre for every
    /// ball in the catalogue.
    #[test]
    fn the_drawn_ball_keeps_the_collider_it_flew_with() {
        for ball in BallType::ALL {
            let radius = ball.diameter() * 0.5;
            let mesh = ball_mesh(ball, radius);

            let mut nearest = f32::MAX;
            let mut farthest = 0.0f32;
            for vertex in &mesh.vertices {
                let at = Vec3::from(vertex.position).length();
                nearest = nearest.min(at);
                farthest = farthest.max(at);
            }
            assert!(
                (nearest - radius).abs() < 1e-5 && (farthest - radius).abs() < 1e-5,
                "{ball:?} is drawn between {nearest} and {farthest} m for a {radius} m collider"
            );

            // The closest a face plane comes to the centre: the worst the drawn
            // silhouette can read against the perfect sphere the collider is.
            let mut insphere = f32::MAX;
            for triangle in mesh.indices.chunks_exact(3) {
                let at = |i: u32| Vec3::from(mesh.vertices[i as usize].position);
                let (a, b, c) = (at(triangle[0]), at(triangle[1]), at(triangle[2]));
                let normal = (b - a).cross(c - a).normalize_or_zero();
                if normal != Vec3::ZERO {
                    insphere = insphere.min(normal.dot(a).abs());
                }
            }
            assert!(
                insphere > radius * 0.98,
                "{ball:?} is drawn {:.1}% of its {} m collider: the mesh is too coarse",
                100.0 * insphere / radius,
                radius
            );
        }
    }
}
