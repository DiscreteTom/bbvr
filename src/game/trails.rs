//! The fading path behind every ball in flight.
//!
//! The engine has no dynamic `TrailRenderer3D`, so a ball records its recent
//! positions and rebuilds a short tapered tube through them each frame. The
//! tube tapers from the ball at the head to a fine point at the tail, and is
//! drawn as a blended unlit child. Parenting the mesh to the ball lets the
//! existing visibility and fade machinery carry the trail along for free.

use std::collections::VecDeque;
use std::f32::consts::TAU;

use draclyn::ecs::prelude::{ChildOf, Component, Entity, QueryState, World};
use draclyn::{Color, Mesh3D, MeshVertex, Transform, Vec3};

use super::tuning::{
    TRAIL_LIFETIME, TRAIL_MIN_DISTANCE, TRAIL_POINTS, TRAIL_RADIUS, TRAIL_TAIL_SCALE,
};

const TRAIL_SIDES: usize = 4;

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

/// Move a ball's recorded path with a camera-rig jump, so an interface ball
/// keeps the same visual position when the container is recentred underneath it.
pub fn transform_points(world: &mut World, ball: Entity, delta: Transform) {
    let Some(mut trail) = world.get_mut::<Trail3D>(ball) else {
        return;
    };
    for sample in &mut trail.points {
        sample.point = delta.translation + delta.rotation * (delta.scale * sample.point);
    }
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
    let frames = path_frames(path);
    if frames.len() < 2 {
        return empty_trail(color);
    }
    let points = frames.len();
    let mut vertices = Vec::with_capacity(points * TRAIL_SIDES);
    let mut indices = Vec::with_capacity((points - 1) * TRAIL_SIDES * 6);
    let last = points - 1;
    for (i, frame) in frames.iter().enumerate() {
        let along = i as f32 / last as f32;
        let radius = TRAIL_RADIUS * (TRAIL_TAIL_SCALE + (1.0 - TRAIL_TAIL_SCALE) * along.sqrt());
        let alpha = color.a * (0.12 + along * 0.88);
        for side in 0..TRAIL_SIDES {
            let angle = TAU * side as f32 / TRAIL_SIDES as f32;
            let (sin, cos) = angle.sin_cos();
            let normal = frame.normal * cos + frame.binormal * sin;
            let mut vertex = MeshVertex::new(
                (frame.position + normal * radius).to_array(),
                normal.to_array(),
                [side as f32 / TRAIL_SIDES as f32, along],
                [frame.tangent.x, frame.tangent.y, frame.tangent.z, 1.0],
            );
            vertex.color = [1.0, 1.0, 1.0, alpha];
            vertices.push(vertex);
        }
    }
    for i in 0..last {
        let here = (i * TRAIL_SIDES) as u32;
        let next = ((i + 1) * TRAIL_SIDES) as u32;
        for side in 0..TRAIL_SIDES {
            let after = (side + 1) % TRAIL_SIDES;
            let a = here + side as u32;
            let b = here + after as u32;
            let c = next + side as u32;
            let d = next + after as u32;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    Mesh3D::new(vertices, indices, Color::rgb(color.r, color.g, color.b))
        .unlit()
        .blended()
        .two_sided()
}

fn empty_trail(color: Color) -> Mesh3D {
    Mesh3D::new(Vec::new(), Vec::new(), color)
        .unlit()
        .blended()
        .two_sided()
}

#[derive(Clone, Copy)]
struct Frame {
    position: Vec3,
    tangent: Vec3,
    normal: Vec3,
    binormal: Vec3,
}

fn path_frames(path: &[Vec3]) -> Vec<Frame> {
    let mut points: Vec<Vec3> = Vec::with_capacity(path.len());
    for &point in path {
        if points
            .last()
            .is_none_or(|last| last.distance_squared(point) > 1e-10)
        {
            points.push(point);
        }
    }
    if points.len() < 2 {
        return Vec::new();
    }
    let last = points.len() - 1;
    let tangents: Vec<Vec3> = (0..points.len())
        .map(|i| {
            let before = points[i.saturating_sub(1)];
            let after = points[(i + 1).min(last)];
            (after - before).normalize_or(Vec3::Z)
        })
        .collect();
    let mut normal = perpendicular(tangents[0], Vec3::Y);
    let mut frames = Vec::with_capacity(points.len());
    for i in 0..points.len() {
        if i > 0 {
            let carried = normal - tangents[i] * normal.dot(tangents[i]);
            normal = if carried.length_squared() > 1e-10 {
                carried.normalize()
            } else {
                perpendicular(tangents[i], Vec3::Y)
            };
        }
        frames.push(Frame {
            position: points[i],
            tangent: tangents[i],
            normal,
            binormal: tangents[i].cross(normal).normalize_or(Vec3::X),
        });
    }
    frames
}

fn perpendicular(tangent: Vec3, hint: Vec3) -> Vec3 {
    let projected = hint - tangent * hint.dot(tangent);
    if projected.length_squared() > 1e-10 {
        return projected.normalize();
    }
    let axis = if tangent.x.abs() < 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    (axis - tangent * axis.dot(tangent)).normalize_or(Vec3::Z)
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
        assert_eq!(
            mesh.vertices.len(),
            16,
            "one four-sided ring spans each of the four samples"
        );
        assert_eq!(mesh.alpha_mode, draclyn::AlphaMode3D::Blend);
        assert!(mesh.unlit);
    }

    #[test]
    fn the_trail_is_wide_at_the_ball_and_tapers_to_its_tail() {
        let path = [Vec3::new(0.0, 0.0, -0.3), Vec3::ZERO];
        let mesh = trail_mesh(&path, Color::rgba(0.2, 0.8, 1.0, 0.4));
        let width = |ring: usize| {
            let base = ring * TRAIL_SIDES;
            let opposite = base + TRAIL_SIDES / 2;
            Vec3::from(mesh.vertices[base].position)
                .distance(Vec3::from(mesh.vertices[opposite].position))
        };
        let tail = width(0);
        let head = width(1);
        assert!(
            head > tail * 4.0,
            "the head is {head} m wide and the tail {tail} m wide"
        );
        let tail_alpha = mesh.vertices[0].color[3];
        let head_alpha = mesh.vertices[mesh.vertices.len() - 1].color[3];
        assert!(head_alpha > tail_alpha, "the tail also fades out");
    }

    #[test]
    fn a_bent_trail_is_one_connected_surface_not_two_strips() {
        let path = [
            Vec3::new(-0.2, 0.0, -0.2),
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.2, 0.1, 0.0),
            Vec3::new(0.3, 0.3, 0.1),
        ];
        let mesh = trail_mesh(&path, Color::rgba(0.2, 0.8, 1.0, 0.4));
        let mut neighbours = vec![Vec::new(); mesh.vertices.len()];
        for triangle in mesh.indices.chunks_exact(3) {
            for edge in [
                (triangle[0], triangle[1]),
                (triangle[1], triangle[2]),
                (triangle[2], triangle[0]),
            ] {
                neighbours[edge.0 as usize].push(edge.1 as usize);
                neighbours[edge.1 as usize].push(edge.0 as usize);
            }
        }

        let mut seen = vec![false; mesh.vertices.len()];
        let mut stack = vec![0];
        while let Some(vertex) = stack.pop() {
            if std::mem::replace(&mut seen[vertex], true) {
                continue;
            }
            stack.extend(neighbours[vertex].iter().copied());
        }
        assert!(
            seen.into_iter().all(|reached| reached),
            "the trail must form one tube instead of two disconnected strips"
        );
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
