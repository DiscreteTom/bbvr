//! The fading path behind every ball in flight.
//!
//! The engine has no dynamic `TrailRenderer3D`, but its swept tube primitive is
//! exactly the geometry one needs.  A ball records its recent room-space
//! positions, rebuilds a short tube through them each frame, and draws it as a
//! blended unlit child.  Parenting the mesh to the ball lets the existing
//! visibility and fade machinery carry the trail along for free.

use std::collections::VecDeque;

use draclyn::ecs::prelude::{ChildOf, Component, Entity, QueryState, World};
use draclyn::{Color, Mesh3D, Transform, Vec3};

use super::tuning::{TRAIL_LIFETIME, TRAIL_MIN_DISTANCE, TRAIL_POINTS, TRAIL_RADIUS};

#[derive(Clone, Copy)]
struct Sample {
    point: Vec3,
    age: f32,
}

/// One ball's rolling trail and the mesh that draws it.
#[derive(Component)]
pub struct Trail3D {
    mesh: Entity,
    color: Color,
    points: VecDeque<Sample>,
}

/// Add a trail to `ball`, whose transform is the ball's pose in its own scene
/// space.
pub fn attach(world: &mut World, ball: Entity, color: Color) {
    let color = Color::rgba(color.r, color.g, color.b, 0.42);
    let mesh = world
        .spawn((empty_trail(color), Transform::default(), ChildOf(ball)))
        .id();
    world.entity_mut(ball).insert(Trail3D {
        mesh,
        color,
        points: VecDeque::new(),
    });
}

/// Recolour a ball's trail, keeping the translucency the trail was authored
/// with.
pub fn recolor(world: &mut World, ball: Entity, color: Color) {
    let color = Color::rgba(color.r, color.g, color.b, 0.42);
    let Some(mut trail) = world.get_mut::<Trail3D>(ball) else {
        return;
    };
    trail.color = color;
}

/// Sample every ball's current pose and rebuild its trail.
///
/// `dt` may be zero while a view is held still; the trail then keeps its shape
/// instead of ageing away behind a paused ball.
pub fn update(world: &mut World, dt: f32) {
    let updates = {
        let mut trails = QueryState::<(Entity, &Transform, &mut Trail3D)>::new(world);
        let mut updates = Vec::new();
        for (_, transform, mut trail) in trails.iter_mut(world) {
            let here = transform.translation;
            if dt > 0.0 {
                for point in &mut trail.points {
                    point.age += dt;
                }
                while trail
                    .points
                    .back()
                    .is_some_and(|point| point.age > TRAIL_LIFETIME)
                {
                    trail.points.pop_back();
                }
            }

            let moved = trail
                .points
                .front()
                .is_none_or(|head| head.point.distance(here) >= TRAIL_MIN_DISTANCE);
            if moved {
                trail.points.push_front(Sample {
                    point: here,
                    age: 0.0,
                });
            }
            while trail.points.len() > TRAIL_POINTS {
                trail.points.pop_back();
            }

            // The mesh is a child of the ball, so its path is relative to the
            // ball's current pose. The oldest sample is the tube's first point.
            let path: Vec<Vec3> = trail
                .points
                .iter()
                .rev()
                .map(|sample| sample.point - here)
                .collect();
            updates.push((trail.mesh, trail_mesh(&path, trail.color)));
        }
        updates
    };
    for (entity, mesh) in updates {
        world.entity_mut(entity).insert(mesh);
    }
}

fn trail_mesh(path: &[Vec3], color: Color) -> Mesh3D {
    if path.len() < 2 {
        return empty_trail(color);
    }
    Mesh3D::tube(path, TRAIL_RADIUS, color)
        .unlit()
        .blended()
        .single_sided()
}

fn empty_trail(color: Color) -> Mesh3D {
    Mesh3D::new(Vec::new(), Vec::new(), color)
        .unlit()
        .blended()
        .single_sided()
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::World;

    #[test]
    fn a_ball_gets_a_child_trail_that_follows_its_recent_positions() {
        let mut world = World::new();
        let ball = world.spawn(Transform::from_translation(Vec3::ZERO)).id();
        attach(&mut world, ball, Color::CYAN);

        for x in [0.0, 0.05, 0.10, 0.15] {
            *world.get_mut::<Transform>(ball).expect("the ball") =
                Transform::from_translation(Vec3::X * x);
            update(&mut world, 1.0 / 60.0);
        }

        let trail = world.get::<Trail3D>(ball).expect("a trail");
        assert_eq!(trail.points.len(), 4);
        assert_eq!(
            world.get::<ChildOf>(trail.mesh).map(|child| child.0),
            Some(ball),
            "the trail is drawn with the ball it belongs to"
        );
        let mesh = world.get::<Mesh3D>(trail.mesh).expect("the ribbon mesh");
        assert!(mesh.vertices.len() >= 8, "the tube spans the sampled path");
        assert_eq!(mesh.alpha_mode, draclyn::AlphaMode3D::Blend);
        assert!(mesh.unlit);
    }

    #[test]
    fn a_resting_paused_ball_keeps_its_trail() {
        let mut world = World::new();
        let ball = world.spawn(Transform::default()).id();
        attach(&mut world, ball, Color::CYAN);
        update(&mut world, 0.1);

        for _ in 0..30 {
            update(&mut world, 0.0);
        }

        assert_eq!(
            world.get::<Trail3D>(ball).expect("a trail").points.len(),
            1,
            "zero-time updates do not expire the sample"
        );
    }
}
