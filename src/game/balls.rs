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
    despawn_recursive, Collider3D, ColliderShape3D, Color, FixedStepInterpolation, LayerSet,
    Mesh3D, PhysicsWorld3D, Quat, RigidBody3D, RigidBodyType3D, Transform, Vec3,
};

use crate::sim::BallType;

use super::components::Game;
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
    dress_ball_model(world, entity, ball, false);
    world.resource_mut::<Balls>().live.push((id, entity));
    super::trails::attach(world, entity, super::tuning::ball_trail_color(ball));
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

/// Add the ball's own model details around its collision sphere.
fn dress_ball_model(world: &mut World, entity: Entity, ball: BallType, dimmed: bool) {
    let radius = ball.diameter() * 0.5;
    let accent = if dimmed {
        recalled_ball_color(ball)
    } else {
        ball_glow_color(ball)
    };
    let mut part = |size: Vec3, translation: Vec3, color: Color| {
        world
            .spawn((
                Mesh3D::cuboid(size, color).single_sided(),
                Transform {
                    translation,
                    ..Default::default()
                },
                draclyn::ChildOf(entity),
            ))
            .id()
    };
    match ball {
        BallType::Standard | BallType::Pebble => {}
        BallType::Drift => {
            part(
                Vec3::new(radius * 2.25, radius * 0.12, radius * 0.35),
                Vec3::ZERO,
                accent,
            );
            part(
                Vec3::new(radius * 0.35, radius * 0.12, radius * 2.25),
                Vec3::ZERO,
                accent,
            );
        }
        BallType::Dart => {
            for side in [-1.0, 1.0] {
                part(
                    Vec3::new(radius * 0.18, radius * 0.7, radius * 1.8),
                    Vec3::new(side * radius * 0.48, 0.0, radius * 0.55),
                    accent,
                );
            }
        }
        BallType::Cannon => {
            for z in [-0.38, 0.38] {
                part(
                    Vec3::new(radius * 2.12, radius * 0.10, radius * 0.28),
                    Vec3::new(0.0, 0.0, radius * z),
                    accent,
                );
            }
        }
        BallType::Draclyn => {
            for (size, at) in [
                (
                    Vec3::new(radius * 2.18, radius * 0.10, radius * 0.10),
                    Vec3::ZERO,
                ),
                (
                    Vec3::new(radius * 0.10, radius * 2.18, radius * 0.10),
                    Vec3::ZERO,
                ),
                (
                    Vec3::new(radius * 0.10, radius * 0.10, radius * 2.18),
                    Vec3::ZERO,
                ),
            ] {
                part(size, at, Color::rgb(0.18, 0.82, 1.0));
            }
        }
    }
}

/// A recalled ball for the pickup's flight home: the current ball's full model,
/// already in the dim colour every returning ball wears.
pub fn spawn_recalled(world: &mut World, ball: BallType, at: Vec3) -> Entity {
    spawn_model(world, ball, at, true)
}

/// A ball model for a menu or gallery, with no physics body.
pub(crate) fn spawn_display(world: &mut World, ball: BallType, at: Vec3) -> Entity {
    spawn_model(world, ball, at, false)
}

fn spawn_model(world: &mut World, ball: BallType, at: Vec3, dimmed: bool) -> Entity {
    let radius = ball.diameter() * 0.5;
    let mut mesh = ball_mesh(ball, radius);
    if dimmed {
        mesh.color = recalled_ball_color(ball);
        mesh.emissive = scaled(ball_glow_color(ball), BALL_RECALL_DIM);
    }
    let entity = world
        .spawn((
            mesh,
            Transform {
                translation: at,
                ..Default::default()
            },
        ))
        .id();
    dress_ball_model(world, entity, ball, dimmed);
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
/// visibly dimmed, while balls still working through the room keep their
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

fn scaled(color: draclyn::Color, k: f32) -> draclyn::Color {
    draclyn::Color::rgb(color.r * k, color.g * k, color.b * k)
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

/// How far round its bend a ball on its way home has come.
///
/// The last leg of a ball's journey is not the physics world's: the rules say
/// when a ball has left the room and when it is home, and the game flies it in
/// between (see [`super::rules`]). This is the shape of that flight — the way
/// the ball was going when it left the room, and how long it has been coming
/// round since.
#[derive(Component, Clone, Copy, Debug)]
pub struct ComingHome {
    /// The way the ball was flying when it left the room, in the play space.
    ///
    /// The bend starts from here, which is what makes it the player's own: a
    /// flight read off the room's own axes would swing round with the room the
    /// player is working under it.
    launch: Vec3,
    /// How long it has been on its way home.
    secs: f32,
}

impl ComingHome {
    /// A ball that has just left the room, flying `launch` in the play space.
    pub fn leaving(launch: Vec3) -> Self {
        Self {
            launch: launch.normalize_or_zero(),
            secs: 0.0,
        }
    }

    /// Count the flight on by `dt`, and hand back the way the ball is going now.
    ///
    /// That is the way it left the room, turned toward `way` — the run at the
    /// gun, both in the play space — over [`HOME_TURN_SECS`]. The turn is eased
    /// at each end, so the ball leaves the room still flying the way it was,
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
mod tests {
    use super::*;
    use crate::sim::tuning::CUBE_HALF;
    use crate::sim::{Ball, Phase, Sim};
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
        assert!(
            world.get::<crate::game::trails::Trail3D>(entity).is_some(),
            "and leaves a trail through the path it flies"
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
    fn a_ball_dims_only_once_it_is_on_its_way_home() {
        let mut world = world_with_pose();
        let mut sim = Sim::new(1);
        sim.balls.push(Ball::with_ball_type(
            7,
            Vec3::ZERO,
            Vec3::Z,
            BallType::Standard,
        ));
        world.insert_resource(Game(sim));
        let entity = spawn(&mut world, 7, Vec3::ZERO, Vec3::Z, BallType::Standard);

        let bright = world.get::<Mesh3D>(entity).expect("the ball mesh").color;
        world.resource_mut::<Game>().0.balls[0].phase = Phase::Home;
        update_recall_look(&mut world);
        let dim = world.get::<Mesh3D>(entity).expect("the ball mesh").color;
        assert!(dim.r < bright.r && dim.g < bright.g && dim.b < bright.b);
        assert_eq!(dim, recalled_ball_color(BallType::Standard));

        world.resource_mut::<Game>().0.balls[0].phase = Phase::Inside;
        update_recall_look(&mut world);
        assert_eq!(
            world.get::<Mesh3D>(entity).expect("the ball mesh").color,
            bright,
            "only the returned leg wears the dimmed colour"
        );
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

    /// A ball on its way home leaves the room flying the way it arrived, and is
    /// bent onto the run at the gun a little at a time rather than turned on the
    /// spot: that is the difference between a corner in its path and a curve.
    #[test]
    fn a_ball_leaving_the_room_is_bent_round_onto_the_gun() {
        let launch = Vec3::Z;
        let way = Vec3::X;
        let corner = launch.angle_between(way);
        let bend = |along: f32| {
            let mut coming = ComingHome::leaving(launch);
            coming.turn(way, HOME_TURN_SECS * along)
        };

        assert_eq!(
            bend(0.0),
            launch,
            "the bend starts from the flight the ball arrived on"
        );
        assert!(
            bend(1.0).angle_between(way) < 1e-4,
            "and ends on the run at the gun: {:?}",
            bend(1.0)
        );

        // Eased in and out: a tenth of the way through the bend has turned a
        // fraction of the corner, and no single step of it is a corner of its
        // own.
        let early = launch.angle_between(bend(0.1)).abs();
        assert!(
            early < corner * 0.05,
            "a tenth of the way round is {early} rad of a {corner} rad corner"
        );
        let mut last = launch;
        for step in 1..=24 {
            let now = bend(step as f32 / 24.0);
            let turned = last.angle_between(now);
            assert!(
                turned < corner * 0.15,
                "step {step} of the bend turns {turned} rad of {corner}"
            );
            assert!(
                now.angle_between(launch) >= last.angle_between(launch) - 1e-4,
                "and it never turns back"
            );
            last = now;
        }
    }

    /// A ball that has to turn right about — the gun directly behind the way it
    /// is flying — still comes round onto it, and keeps flying the whole way
    /// round rather than stopping dead on the spot.
    #[test]
    fn a_ball_turned_right_about_still_finds_its_way_home() {
        let mut coming = ComingHome::leaving(Vec3::Z);
        let mut last = Vec3::Z;
        for _ in 1..=24 {
            let now = coming.turn(Vec3::NEG_Z, HOME_TURN_SECS / 24.0);
            assert!(
                (now.length() - 1.0).abs() < 1e-4,
                "the ball is flying somewhere the whole way round: {now:?}"
            );
            assert!(
                last.angle_between(now) < 0.5,
                "and never jumps: {last:?} to {now:?}"
            );
            last = now;
        }
        assert!(
            last.angle_between(Vec3::NEG_Z) < 1e-3,
            "and it comes round onto the gun: {last:?}"
        );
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
