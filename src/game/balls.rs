//! The balls in flight.
//!
//! The balls live in the cube's own space and are parented to the cube, so they
//! follow the room around when the player turns it. Every ball is drawn the same
//! size and in the same colour: how a shot is going is read from where the balls
//! are, never from what they look like.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{despawn_recursive, ChildOf, Mesh3D, Sphere3D, Transform, Vec3};

use crate::game::components::{Game, RigRefs};
use crate::game::tuning::*;

/// One ball's mesh.
pub struct BallView {
    pub head: Entity,
}

impl BallView {
    pub fn despawn(self, world: &mut World) {
        despawn_recursive(world, self.head);
    }
}

/// Every ball the view is drawing, in the simulation's own order.
#[derive(Resource, Default)]
pub struct BallViews {
    views: Vec<BallView>,
    /// Radius the meshes in `views` were built with.
    radius: f32,
}

impl BallViews {
    pub fn count(&self) -> usize {
        self.views.len()
    }
}

/// Keep one mesh per ball in flight.
pub fn sync(world: &mut World) {
    let wanted = world.resource::<Game>().0.ball_type.diameter() * 0.5;
    if (world.resource::<BallViews>().radius - wanted).abs() > 1e-6 {
        let stale: Vec<BallView> = world.resource_mut::<BallViews>().views.drain(..).collect();
        for view in stale {
            view.despawn(world);
        }
        world.resource_mut::<BallViews>().radius = wanted;
    }

    let balls: Vec<Vec3> = world
        .resource::<Game>()
        .0
        .balls
        .iter()
        .map(|ball| ball.pos)
        .collect();

    while world.resource::<BallViews>().views.len() < balls.len() {
        let ball = world.resource::<Game>().0.ball_type;
        let view = spawn_view(world, wanted, ball);
        world.resource_mut::<BallViews>().views.push(view);
    }
    while world.resource::<BallViews>().views.len() > balls.len() {
        let view = world
            .resource_mut::<BallViews>()
            .views
            .pop()
            .expect("checked above");
        view.despawn(world);
    }

    for (slot, position) in balls.into_iter().enumerate() {
        place(world, slot, position);
    }
}

/// Drop every ball mesh, because the next run draws a different set.
pub fn forget(world: &mut World) {
    let stale: Vec<BallView> = world.resource_mut::<BallViews>().views.drain(..).collect();
    for view in stale {
        view.despawn(world);
    }
}

fn spawn_view(world: &mut World, radius: f32, ball: crate::sim::BallType) -> BallView {
    let parent = world.get_resource::<RigRefs>().map(|refs| refs.cube.root);
    let head = world
        .spawn((
            Mesh3D::sphere_with(
                Sphere3D {
                    radius,
                    height: radius * 2.0,
                    radial_segments: 10,
                    rings: 8,
                    ..Default::default()
                },
                ball_color(ball),
            )
            .emissive_color(ball_glow_color(ball)),
            Transform::default(),
        ))
        .id();
    if let Some(parent) = parent {
        world.entity_mut(head).insert(ChildOf(parent));
    }
    BallView { head }
}

/// Put a ball where the simulation says it is.
///
/// Nothing about a ball changes on the way: not its size, and not its colour.
/// Every ball in the cube is the same ball from the moment it leaves the muzzle
/// to the moment it comes home, and it comes home only by leaving the window.
fn place(world: &mut World, slot: usize, position: Vec3) {
    let head = world.resource::<BallViews>().views[slot].head;
    if let Some(mut transform) = world.get_mut::<Transform>(head) {
        transform.translation = position;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::effects::test_support::world_with;
    use crate::sim::grid::cell_center;
    use crate::sim::tuning::CUBE_HALF;
    use crate::sim::Face;
    use crate::sim::{Ball, BallType, Phase, State};

    fn fire(world: &mut World, magazine: u32) {
        let mut game = world.resource_mut::<Game>();
        game.0.field.clear();
        game.0.magazine = magazine;
        game.0.muzzle = Vec3::new(0.0, 0.0, -1.0);
        assert!(game.0.fire(Vec3::new(0.0, 0.0, -1.0), Vec3::Z));
    }

    #[test]
    fn every_ball_is_drawn_the_same_size_and_the_same_colour() {
        let mut world = world_with(7);
        fire(&mut world, 3);
        for _ in 0..40 {
            world.resource_mut::<Game>().0.update(1.0 / 90.0);
            sync(&mut world);
        }

        let heads: Vec<Entity> = world
            .resource::<BallViews>()
            .views
            .iter()
            .map(|view| view.head)
            .collect();
        assert!(heads.len() > 1, "a volley is out");
        let look = |entity| {
            let mesh = world.get::<Mesh3D>(entity).expect("a ball mesh");
            let scale = world
                .get::<Transform>(entity)
                .expect("a ball transform")
                .scale;
            ((mesh.color.r, mesh.color.g, mesh.color.b), scale)
        };
        let first = look(heads[0]);
        for head in &heads[1..] {
            assert_eq!(
                look(*head),
                first,
                "every ball is the same ball: the same colour and the same size"
            );
        }
    }

    #[test]
    fn a_ball_keeps_its_look_for_its_whole_flight() {
        let mut world = world_with(4);
        {
            // A ball inside the cube, with a window it cannot reach and no
            // intervention waiting on it: it keeps flying while the test runs.
            let mut game = world.resource_mut::<Game>();
            game.0.field.clear();
            game.0.window = Face::PosX;
            game.0.muzzle = Face::PosX.normal() * (CUBE_HALF + 0.3);
            // No intervention, however long the ball flies.
            game.0.since_impact = -1000.0;
            game.0.balls.push(Ball::with_ball_type(
                cell_center(4, 4, 4),
                Vec3::Z,
                BallType::Standard,
            ));
            game.0.state = State::Resolving;
        }

        sync(&mut world);
        let head = world.resource::<BallViews>().views[0].head;
        let look = |world: &World| {
            let mesh = world.get::<Mesh3D>(head).expect("head");
            let scale = world.get::<Transform>(head).expect("head").scale;
            (
                mesh.color.r,
                mesh.color.g,
                mesh.color.b,
                mesh.emissive.r,
                mesh.emissive.g,
                mesh.emissive.b,
                scale.x,
            )
        };
        let first = look(&world);

        // Far longer than a ball was ever allowed to stay: nothing about it
        // changes, because nothing but the window sends a ball home.
        for _ in 0..600 {
            world.resource_mut::<Game>().0.update(1.0 / 90.0);
            sync(&mut world);
            assert_eq!(look(&world), first, "a ball never changes colour or size");
        }
        assert!(
            world
                .resource::<Game>()
                .0
                .balls
                .first()
                .is_some_and(|ball| ball.phase == Phase::Inside),
            "and it is still out there looking for the window"
        );
    }

    #[test]
    fn the_ball_meshes_go_away_when_the_balls_do() {
        let mut world = world_with(9);
        fire(&mut world, 3);
        for _ in 0..40 {
            world.resource_mut::<Game>().0.update(1.0 / 90.0);
            sync(&mut world);
        }
        assert!(world.resource::<BallViews>().count() > 1);
        let heads: Vec<Entity> = world
            .resource::<BallViews>()
            .views
            .iter()
            .map(|view| view.head)
            .collect();

        world.resource_mut::<Game>().0.balls.clear();
        sync(&mut world);

        assert_eq!(world.resource::<BallViews>().count(), 0);
        for head in heads {
            assert!(world.get_entity(head).is_err(), "the mesh is despawned");
        }
    }
}
