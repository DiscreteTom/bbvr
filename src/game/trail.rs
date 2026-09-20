//! The balls in flight, and the trail that makes a volley readable after the
//! fact.
//!
//! The balls live in the cube's own space and are parented to the cube, so they
//! follow the room around when the player turns it. A trail is also the only
//! thing that shows a scrambler took one ball: it changes colour and keeps it
//! for the rest of that ball's life.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{despawn_recursive, ChildOf, Mesh3D, Sphere3D, Transform, Vec3};

use crate::game::components::{Game, RigRefs};
use crate::game::tuning::*;

/// One ball's meshes: the head, and the puffs behind it.
pub struct BallView {
    pub head: Entity,
    pub trail: Vec<Entity>,
    /// Recent positions, newest first.
    pub history: Vec<Vec3>,
    pub scrambled: bool,
}

impl BallView {
    pub fn despawn(self, world: &mut World) {
        despawn_recursive(world, self.head);
        for entity in self.trail {
            despawn_recursive(world, entity);
        }
    }
}

/// Every ball the view is drawing, in the simulation's own order.
#[derive(Resource, Default)]
pub struct Trails {
    views: Vec<BallView>,
    /// Radius the meshes in `views` were built with.
    radius: f32,
}

impl Trails {
    pub fn count(&self) -> usize {
        self.views.len()
    }
}

/// Keep one mesh, and its trail, per ball in flight.
pub fn sync(world: &mut World) {
    let wanted = world.resource::<Game>().0.ball_type.diameter() * 0.5;
    if (world.resource::<Trails>().radius - wanted).abs() > 1e-6 {
        let stale: Vec<BallView> = world.resource_mut::<Trails>().views.drain(..).collect();
        for view in stale {
            view.despawn(world);
        }
        world.resource_mut::<Trails>().radius = wanted;
    }

    let balls: Vec<(Vec3, bool, f32)> = world
        .resource::<Game>()
        .0
        .balls
        .iter()
        .map(|ball| (ball.pos, ball.scrambled, ball.fading()))
        .collect();

    while world.resource::<Trails>().views.len() < balls.len() {
        let ball = world.resource::<Game>().0.ball_type;
        let view = spawn_view(world, wanted, ball);
        world.resource_mut::<Trails>().views.push(view);
    }
    while world.resource::<Trails>().views.len() > balls.len() {
        let view = world
            .resource_mut::<Trails>()
            .views
            .pop()
            .expect("checked above");
        view.despawn(world);
    }

    for (slot, (position, scrambled, fade)) in balls.into_iter().enumerate() {
        place(world, slot, position, scrambled, fade);
    }
}

/// Drop every ball mesh, because the next run draws a different set.
pub fn forget(world: &mut World) {
    let stale: Vec<BallView> = world.resource_mut::<Trails>().views.drain(..).collect();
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
                super::tuning::ball_color(ball),
            )
            .emissive_color(super::tuning::ball_trail_color(ball)),
            Transform::default(),
        ))
        .id();
    let trail: Vec<Entity> = (0..TRAIL_LEN)
        .map(|_| {
            let puff = radius * TRAIL_RADIUS;
            world
                .spawn((
                    Mesh3D::sphere_with(
                        Sphere3D {
                            radius: puff,
                            height: puff * 2.0,
                            radial_segments: 6,
                            rings: 4,
                            ..Default::default()
                        },
                        super::tuning::ball_trail_color(ball),
                    ),
                    Transform {
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                ))
                .id()
        })
        .collect();
    if let Some(parent) = parent {
        for entity in std::iter::once(head).chain(trail.iter().copied()) {
            world.entity_mut(entity).insert(ChildOf(parent));
        }
    }
    BallView {
        head,
        trail,
        history: Vec::new(),
        scrambled: false,
    }
}

fn place(world: &mut World, slot: usize, position: Vec3, scrambled: bool, fade: f32) {
    let (head, trail, positions, recolour) = {
        let mut trails = world.resource_mut::<Trails>();
        let view = &mut trails.views[slot];
        let recolour = view.scrambled != scrambled || view.history.is_empty();
        view.scrambled = scrambled;
        // Balls are removed from the middle of the list, so the view in a slot
        // is not always the ball that was in it a frame ago. A trail drawn
        // across that change would be a line through the cube, so the history
        // starts again when the ball jumps.
        if view
            .history
            .first()
            .is_some_and(|last| last.distance(position) > TRAIL_MAX_STEP)
        {
            view.history.clear();
        }
        view.history.insert(0, position);
        view.history.truncate(TRAIL_LEN);
        (view.head, view.trail.clone(), view.history.clone(), recolour)
    };

    // The equipped ball's own look, unless a scrambler has taken this one.
    let ball = world.resource::<Game>().0.ball_type;
    if let Some(mut mesh) = world.get_mut::<Mesh3D>(head) {
        mesh.color = if scrambled {
            SCRAMBLED_BALL_COLOR
        } else {
            super::tuning::ball_color(ball)
        };
    }
    if let Some(mut transform) = world.get_mut::<Transform>(head) {
        transform.translation = position;
        transform.scale = Vec3::splat(fade.max(0.05));
    }

    for (index, entity) in trail.iter().enumerate() {
        let behind = 1.0 - (index as f32 + 1.0) / (TRAIL_LEN as f32 + 1.0);
        if recolour {
            if let Some(mut mesh) = world.get_mut::<Mesh3D>(*entity) {
                mesh.color = if scrambled {
                    SCRAMBLED_TRAIL_COLOR
                } else {
                    super::tuning::ball_trail_color(ball)
                };
            }
        }
        if let Some(mut transform) = world.get_mut::<Transform>(*entity) {
            match positions.get(index) {
                Some(at) => {
                    transform.translation = *at;
                    transform.scale = Vec3::splat(behind * TRAIL_RADIUS);
                }
                None => transform.scale = Vec3::ZERO,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::effects::test_support::world_with;

    fn fire(world: &mut World, magazine: u32) {
        let mut game = world.resource_mut::<Game>();
        game.0.field.clear();
        game.0.magazine = magazine;
        game.0.muzzle = Vec3::new(0.0, 0.0, -1.0);
        assert!(game.0.fire(Vec3::new(0.0, 0.0, -1.0), Vec3::Z));
    }

    #[test]
    fn a_ball_trail_follows_the_ball_and_marks_a_scrambled_one() {
        let mut world = world_with(3);
        fire(&mut world, 1);
        for _ in 0..5 {
            world.resource_mut::<Game>().0.update(1.0 / 90.0);
            sync(&mut world);
        }

        let (head, trail_len, history) = {
            let trails = world.resource::<Trails>();
            let view = &trails.views[0];
            (view.head, view.trail.len(), view.history.len())
        };
        assert_eq!(trail_len, TRAIL_LEN);
        assert!(history > 1, "the trail has something to draw");
        let head_at = world.get::<Transform>(head).expect("head").translation;
        assert!(head_at.z > -1.0, "the ball has left the muzzle");

        world.resource_mut::<Game>().0.balls[0].scrambled = true;
        sync(&mut world);
        let color = world.get::<Mesh3D>(head).expect("head").color;
        assert_eq!(
            (color.r, color.g, color.b),
            (
                SCRAMBLED_BALL_COLOR.r,
                SCRAMBLED_BALL_COLOR.g,
                SCRAMBLED_BALL_COLOR.b
            ),
            "a scrambled ball reads differently from the rest of the volley"
        );
    }

    #[test]
    fn a_slot_that_holds_a_new_ball_starts_its_trail_again() {
        let mut world = world_with(5);
        fire(&mut world, 3);
        for _ in 0..40 {
            world.resource_mut::<Game>().0.update(1.0 / 90.0);
            sync(&mut world);
        }
        assert_eq!(world.resource::<Game>().0.balls.len(), 3);
        let (head, filled) = {
            let trails = world.resource::<Trails>();
            (trails.views[0].head, trails.views[0].history.len())
        };
        assert!(filled > 1, "the first ball drew a trail");

        // A ball home from the cube is taken out of the middle of the list, so
        // the last ball of the volley moves into its slot.
        world.resource_mut::<Game>().0.balls.swap_remove(0);
        // Put the ball that moved somewhere else entirely, which is what a
        // swap really looks like: a different ball is now in this slot.
        world.resource_mut::<Game>().0.balls[0].pos = Vec3::new(3.0, 3.0, 3.0);
        sync(&mut world);

        let (new_head, history) = {
            let trails = world.resource::<Trails>();
            (trails.views[0].head, trails.views[0].history.len())
        };
        assert_eq!(new_head, head, "the slot keeps its meshes");
        assert_eq!(history, 1, "and forgets where the ball that left had been");
    }

    #[test]
    fn the_ball_meshes_go_away_when_the_balls_do() {
        let mut world = world_with(9);
        fire(&mut world, 3);
        for _ in 0..40 {
            world.resource_mut::<Game>().0.update(1.0 / 90.0);
            sync(&mut world);
        }
        assert!(world.resource::<Trails>().count() > 1);
        let heads: Vec<Entity> = world
            .resource::<Trails>()
            .views
            .iter()
            .map(|view| view.head)
            .collect();

        world.resource_mut::<Game>().0.balls.clear();
        sync(&mut world);

        assert_eq!(world.resource::<Trails>().count(), 0);
        for head in heads {
            assert!(world.get_entity(head).is_err(), "the mesh is despawned");
        }
    }
}
