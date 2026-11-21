//! The balls in flight: one physics body and one mesh per ball.
//!
//! A ball is a dynamic body in the cube's own space. The physics engine flies
//! it — straight, off the container's five closed faces, off the blocks — and the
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

mod model;

use draclyn::ecs::prelude::{Component, Entity, Resource, World};
use draclyn::{
    despawn_recursive, Collider3D, ColliderShape3D, FixedStepInterpolation, LayerSet, Mesh3D,
    PhysicsWorld3D, Quat, RigidBody3D, RigidBodyType3D, Transform, Vec3,
};

use crate::sim::BallType;

use super::components::Game;
use super::physics::{ball_mask, Layer};
use super::tuning::*;

pub use model::spawn_recalled;
pub use model::BallVisual;
use model::{ball_mesh, dress_ball_model, scaled};
pub(crate) use model::{
    current_type, dim_interface_ball, equip_live, spawn_display, spawn_interface_ball,
};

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
            BallVisual(ball),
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
    dress_ball_model(world, entity, ball, false);
    world.resource_mut::<Balls>().live.push((id, entity));
    super::trails::attach(world, entity, super::tuning::ball_trail_color(ball));
    entity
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

/// Keep each ball's look in step with its phase: balls on their way home are
/// visibly dimmed, while balls still working through the container keep their
/// normal colour and glow.
pub fn update_recall_look(world: &mut World) {
    let (ball_type, home) = {
        let game = world.resource::<Game>();
        let home: Vec<u32> = game
            .0
            .balls
            .iter()
            .filter(|ball| ball.phase == crate::sim::Phase::Home)
            .map(|ball| ball.id)
            .collect();
        (game.0.ball_type, home)
    };
    for (id, entity) in world.resource::<Balls>().live() {
        let returning = home.contains(&id);
        let (body, glow, trail) = if returning {
            let body = recalled_ball_color(ball_type);
            (
                body,
                scaled(ball_glow_color(ball_type), BALL_RECALL_DIM),
                body,
            )
        } else {
            (
                ball_color(ball_type),
                ball_glow_color(ball_type),
                ball_trail_color(ball_type),
            )
        };
        if let Some(mut mesh) = world.get_mut::<Mesh3D>(entity) {
            mesh.color = body;
            mesh.emissive = glow;
        }
        super::trails::recolor(world, entity, trail);
    }
}

/// Set a ball's velocity outright, in the cube's own space.
///
/// A scrambler and the speed check both fly a ball along a direction at the
/// ball's own speed, and go through [`steer`]. The last leg home is the one
/// flight measured in the play space rather than the container's own, so it is the
/// one caller that needs the whole velocity: take the container's own motion out of
/// the run at the gun and hand the rest over in the container's own axes (see the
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

/// Start or stop a ball colliding with the container and the blocks.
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

/// How far round its bend a ball on its way home has come.
///
/// The last leg of a ball's journey is not the physics world's: the rules say
/// when a ball has left the container and when it is home, and the game flies it in
/// between (see [`super::rules`]). This is the shape of that flight — the way
/// the ball was going when it left the container, and how long it has been coming
/// round since.
#[derive(Component, Clone, Copy, Debug)]
pub struct ComingHome {
    /// The way the ball was flying when it left the container, in the play space.
    ///
    /// The bend starts from here, which is what makes it the player's own: a
    /// flight read off the container's own axes would swing round with the container the
    /// player is working under it.
    launch: Vec3,
    /// How long it has been on its way home.
    secs: f32,
}

impl ComingHome {
    /// A ball that has just left the container, flying `launch` in the play space.
    pub fn leaving(launch: Vec3) -> Self {
        Self {
            launch: launch.normalize_or_zero(),
            secs: 0.0,
        }
    }

    /// Count the flight on by `dt`, and hand back the way the ball is going now.
    ///
    /// That is the way it left the container, turned toward `way` — the run at the
    /// gun, both in the play space — over [`HOME_TURN_SECS`]. The turn is eased
    /// at each end, so the ball leaves the container still flying the way it was,
    /// with no corner at the handoff, and settles onto the run at the gun rather
    /// than arriving at it still turning.
    pub fn turn(&mut self, way: Vec3, dt: f32) -> Vec3 {
        self.secs += dt;
        let way = way.normalize_or_zero();
        if self.launch == Vec3::ZERO || way == Vec3::ZERO {
            return way;
        }
        let along = (self.secs / HOME_TURN_SECS).clamp(0.0, 1.0);
        // Smooth at both ends: the bend is entered from the flight the ball was
        // already flying, and left onto the run at the gun.
        let eased = along * along * (3.0 - 2.0 * along);
        let arc = Quat::from_rotation_arc(self.launch, way);
        (Quat::IDENTITY.slerp(arc, eased) * self.launch).normalize_or_zero()
    }
}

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
mod tests;
