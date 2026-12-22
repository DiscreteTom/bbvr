//! Ball models and the runtime switch between catalogue entries.

use draclyn::ecs::prelude::{Component, Entity, World};
use draclyn::{Collider3D, ColliderShape3D, Color, Mesh3D, PhysicsWorld3D, Transform, Vec3};

use crate::sim::BallType;

use super::super::components::Game;
use super::super::tuning::*;
use super::Balls;

/// Which catalogue entry a ball's world model is showing.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BallVisual(pub BallType);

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
/// survive a gallery selection. Only the sphere's size and material change.
fn set_model(world: &mut World, entity: Entity, ball: BallType, dimmed: bool) {
    let radius = ball.diameter() * 0.5;
    let mut mesh = ball_mesh(ball, radius);
    if dimmed {
        mesh.color = recalled_ball_color(ball);
        mesh.emissive = scaled(ball_glow_color(ball), BALL_RECALL_DIM);
    }

    if let Some(mut current) = world.get_mut::<Mesh3D>(entity) {
        *current = mesh;
    } else {
        world.entity_mut(entity).insert(mesh);
    }
    world.entity_mut(entity).insert(BallVisual(ball));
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
