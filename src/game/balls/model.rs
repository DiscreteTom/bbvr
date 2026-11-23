//! Ball models and the runtime switch between catalogue entries.

use draclyn::ecs::prelude::{Component, Entity, World};
use draclyn::{
    despawn_recursive, Children, Collider3D, ColliderShape3D, Color, Mesh3D, PhysicsWorld3D,
    Transform, Vec3,
};

use crate::sim::BallType;

use super::super::components::Game;
use super::super::tuning::*;
use super::Balls;

/// Which catalogue entry a ball's world model is showing.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BallVisual(pub BallType);

/// The extra meshes that make one ball type's model distinct from the sphere.
#[derive(Component, Clone, Copy, Debug)]
struct BallDetail;

/// The mesh a ball is drawn with: a sphere of the ball's own radius, so what
/// the player sees is the body the physics world flies.
///
/// The engine builds a UV sphere whose vertices sit exactly on that radius, and
/// uses its own default tessellation. A coarse sphere's faces are chords inside
/// the radius, so the silhouette reads as a ball a little smaller than the
/// collider that actually bounces; the default is fine enough for that to be
/// under half a millimetre, which is what makes the mesh and the collision line
/// up. The test `the_drawn_ball_keeps_the_collider_it_flew_with` holds it.
pub(super) fn ball_mesh(ball: BallType, radius: f32) -> Mesh3D {
    Mesh3D::sphere(radius, ball_color(ball))
        .single_sided()
        .emissive_color(ball_glow_color(ball))
}

/// Add the ball's own model details around its collision sphere.
pub(super) fn dress_ball_model(world: &mut World, entity: Entity, ball: BallType, dimmed: bool) {
    let radius = ball.diameter() * 0.5;
    let accent = if dimmed {
        recalled_ball_color(ball)
    } else {
        ball_glow_color(ball)
    };
    let mut part = |size: Vec3, translation: Vec3, color: Color| {
        world
            .spawn((
                BallDetail,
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
        BallType::Standard | BallType::Pebble | BallType::Drift => {}
        BallType::Dart => {
            for side in [-1.0, 1.0] {
                part(
                    Vec3::new(radius * 0.18, radius * 0.7, radius * 1.8),
                    Vec3::new(side * radius * 0.48, 0.0, radius * 0.55),
                    accent,
                );
            }
        }
        BallType::Bb => {
            // A brick-coloured ball wearing two broad raised bands and four
            // corner studs: visibly the title's BBVR blocks rolled into a ball.
            for z in [-0.34, 0.34] {
                part(
                    Vec3::new(radius * 2.12, radius * 0.12, radius * 0.30),
                    Vec3::new(0.0, 0.0, radius * z),
                    accent,
                );
            }
            for x in [-0.43, 0.43] {
                for y in [-0.43, 0.43] {
                    part(
                        Vec3::new(radius * 0.34, radius * 0.34, radius * 0.18),
                        Vec3::new(radius * x, radius * y, 0.0),
                        Color::rgb(0.92, 0.97, 1.0),
                    );
                }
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
    let entity = world
        .spawn((Transform {
            translation: at,
            ..Default::default()
        },))
        .id();
    set_model(world, entity, ball, dimmed);
    entity
}

/// Put one ball type's world model on `entity`, replacing the previous one.
///
/// The ball body remains the same entity, so its pose, physics handle and trail
/// survive a gallery selection. Only the sphere and the model details change.
fn set_model(world: &mut World, entity: Entity, ball: BallType, dimmed: bool) {
    let radius = ball.diameter() * 0.5;
    let mut mesh = ball_mesh(ball, radius);
    if dimmed {
        mesh.color = recalled_ball_color(ball);
        mesh.emissive = scaled(ball_glow_color(ball), BALL_RECALL_DIM);
    }

    let old_details = world
        .get::<Children>(entity)
        .map(|children| {
            children
                .iter()
                .copied()
                .filter(|child| world.get::<BallDetail>(*child).is_some())
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    for detail in old_details {
        despawn_recursive(world, detail);
    }

    if let Some(mut current) = world.get_mut::<Mesh3D>(entity) {
        *current = mesh;
    } else {
        world.entity_mut(entity).insert(mesh);
    }
    world.entity_mut(entity).insert(BallVisual(ball));
    dress_ball_model(world, entity, ball, dimmed);
}

/// The ball the game is currently using.
pub(crate) fn current_type(world: &World) -> BallType {
    world
        .get_resource::<Game>()
        .map(|game| game.0.ball_type)
        .unwrap_or(BallType::Standard)
}

/// Spawn the single ball every menu and button screen fires.
///
/// It is a real ball of the equipped catalogue entry, not a fixed white stand-in,
/// so the choice the player made in the gallery is visible before a run starts.
pub(crate) fn spawn_interface_ball(world: &mut World, at: Vec3) -> (Entity, BallType) {
    let ball = current_type(world);
    let entity = spawn_model(world, ball, at, false);
    super::super::trails::attach(world, entity, ball_trail_color(ball));
    (entity, ball)
}

/// Turn an interface ball into the dimmed recalled look of its selected model.
pub(crate) fn dim_interface_ball(world: &mut World, entity: Entity, ball: BallType) {
    set_model(world, entity, ball, true);
    super::super::trails::recolor(world, entity, recalled_ball_color(ball));
}

/// Apply a newly selected ball to every ball already being drawn in the run.
pub(crate) fn equip_live(world: &mut World, ball: BallType) {
    let Some(live) = world.get_resource::<Balls>().map(Balls::live) else {
        return;
    };
    let updates = live
        .into_iter()
        .filter_map(|(id, entity)| {
            let flying = world
                .resource::<Game>()
                .0
                .balls
                .iter()
                .find(|flying| flying.id == id)?;
            Some((entity, flying.phase == crate::sim::Phase::Home, flying.dir))
        })
        .collect::<Vec<_>>();

    for (entity, returning, dir) in updates {
        set_model(world, entity, ball, returning);
        super::super::trails::recolor(
            world,
            entity,
            if returning {
                recalled_ball_color(ball)
            } else {
                ball_trail_color(ball)
            },
        );
        if let Some(mut collider) = world.get_mut::<Collider3D>(entity) {
            collider.shape = ColliderShape3D::Ball(ball.diameter() * 0.5);
        }
        if !returning {
            if let Some(mut physics) = world.get_resource_mut::<PhysicsWorld3D>() {
                physics.set_velocity(entity, dir * ball.speed(), Vec3::ZERO);
            }
        }
    }
}

pub(super) fn scaled(color: Color, k: f32) -> Color {
    Color::rgb(color.r * k, color.g * k, color.b * k)
}
