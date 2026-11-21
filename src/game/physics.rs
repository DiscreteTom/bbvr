//! The physical world: the container's collision, the layers, and the two spaces.
//!
//! The cube's own space *is* the physics world's space, and it stays there: the
//! world's base is the identity and nothing in it is ever re-posed. The player
//! holds the container by moving their own frame around it instead — the rig wears
//! the inverse of the cube's pose (see [`super::cube::update`]) — so the balls'
//! flight and the grid's geometry stay in the cube's own coordinates, and
//! nothing in the rules has to convert anything.
//!
//! The container is a cage of six static slabs, one per face. Five are walls; the
//! window's own slab is there but collides with nothing, which is the whole of
//! "the window is the only way in and out".
//!
//! The world's contact windows are the game's own too: rapier's defaults are
//! set for metre-scale furniture and are wider than the container's own pockets, so
//! they are closed here (see [`CONTACT_PREDICTION_DISTANCE`]).

use draclyn::ecs::prelude::{Component, Entity, World};
use draclyn::{
    App, Collider3D, ColliderShape3D, LayerSet, Physics3DModule, PhysicsLayer, PhysicsWorld3D,
    Quat, RigidBody3D, RigidBodyType3D, Transform, Vec3,
};

use crate::sim::tuning::{CUBE_HALF, CUBE_SIDE};
use crate::sim::Face;

use super::tuning::WALL_THICKNESS;

/// Which colliders the game puts in the world.
#[derive(PhysicsLayer)]
pub enum Layer {
    /// The container's six faces: five closed, and one window.
    Container,
    /// A block standing on the grid.
    Block,
    /// A ball in flight.
    Ball,
}

/// What a ball collides with: the container and the blocks, and no other ball.
pub fn ball_mask() -> LayerSet {
    LayerSet::of([Layer::Container, Layer::Block])
}

/// The layer a wall or a block is on.
pub fn solid_layer() -> LayerSet {
    LayerSet::of(Layer::Ball)
}

/// How close two colliders have to come for the world to call it a *contact*,
/// and how far a pair may drift apart before the world looks at it again, in
/// meters. Both are shut: a contact is the two shapes touching, and a pair is
/// re-examined every step.
///
/// Rapier's own defaults are set for metre-scale furniture, and the game is
/// played at the scale of a 42 mm ball in a container whose cells are 70 mm
/// across. It opens a *speculative* contact for any pair within 2 cm of touching,
/// and it holds a
/// pair's contacts — even a pair that is not touching at all — until the pair's
/// pose has drifted 5 cm, reusing what it worked out last time in between. A
/// ball has 31 mm of clearance in a one-cell pocket, so a ball jamming in the
/// material never leaves either window: the solver keeps throwing it off one
/// face and the next, which the player sees, while the world reports one
/// unbroken contact — so the rules never learn of a single one of those bounces
/// and the player hears nothing. With the windows shut, a pair is checked every
/// step against the shapes themselves, and every bounce a ball makes in a pocket
/// is a contact end and a contact beginning, which is one hit point and one
/// knock.
///
/// Rapier still opens a contact a step ahead of a body that is *closing* on
/// something, which is what keeps a fast ball from stepping past a face between
/// two steps — with CCD on every ball (see [`super::balls::spawn`]), that is the
/// whole of the safety it needs.
pub const CONTACT_PREDICTION_DISTANCE: f32 = 0.0;
pub const CONTACT_RECYCLE_DISTANCE: f32 = 0.0;

/// The container's own collision: the six slabs, in [`Face::ALL`] order.
#[derive(Clone, Copy, Debug)]
pub struct ContainerCage {
    pub faces: [Entity; 6],
}

/// One of the container's own collision faces.
///
/// A wall takes no damage: every face is a mirror, so nothing about a ball
/// touching one ever reaches the rules. It is its own marker so the view can
/// tell a bounce off the cube from anything else the ball meets and play its
/// impact sound — see [`super::touches`].
#[derive(Component, Clone, Copy, Debug)]
pub struct ContainerWall;

/// Wire the physics world in: the game's own integrator settings, and no
/// gravity — the cube is a box of gravity-free space.
pub fn install(app: &mut App) {
    app.add_module(Physics3DModule);
    let mut physics = app.world.resource_mut::<PhysicsWorld3D>();
    physics.set_gravity(Vec3::ZERO);
    // The world's contact windows, in the world's own units: the engine keeps
    // SI (`length_unit` is one metre), and the pair of values is stored against
    // it rather than against the numbers above.
    let parameters = &mut physics.world.integration_parameters;
    let unit = parameters.length_unit;
    parameters.normalized_prediction_distance = CONTACT_PREDICTION_DISTANCE / unit;
    parameters.normalized_contact_recycle_distance = CONTACT_RECYCLE_DISTANCE / unit;
}

/// Spawn the container's six collision slabs.
///
/// Each slab reaches outwards from its face, so its inner surface is exactly
/// the container's wall. They are authored in the cube's own space, like every block
/// and ball: the physical world never moves, and the player's rig carries the
/// inverse of the cube's pose instead (see [`super::cube::update`]).
pub fn spawn_container(app: &mut App, window: Face) -> ContainerCage {
    let mut faces = Vec::with_capacity(Face::ALL.len());
    for face in Face::ALL {
        let normal = face.normal();
        let entity = app
            .world
            .spawn((
                RigidBody3D {
                    body_type: RigidBodyType3D::Static,
                    ..Default::default()
                },
                Collider3D {
                    shape: ColliderShape3D::Cuboid(Vec3::new(CUBE_SIDE, CUBE_SIDE, WALL_THICKNESS)),
                    friction: 0.0,
                    restitution: 1.0,
                    sensor: false,
                    layer: LayerSet::of(Layer::Container),
                    mask: solid_layer(),
                },
                Transform {
                    translation: normal * (CUBE_HALF + WALL_THICKNESS * 0.5),
                    rotation: Quat::from_rotation_arc(Vec3::Z, normal),
                    ..Default::default()
                },
                ContainerWall,
            ))
            .id();
        faces.push(entity);
    }
    let cage = ContainerCage {
        faces: faces.try_into().expect("one slab per face"),
    };
    set_window(&mut app.world, &cage, window);
    cage
}

/// Open `window` and close the other five faces.
///
/// A closed face collides with the balls; the window's own slab is left in
/// place and made to collide with nothing, which is what a ball can pass
/// through. The write only happens when the window actually moves, so a container
/// nobody is shooting at costs nothing.
pub fn set_window(world: &mut World, cage: &ContainerCage, window: Face) {
    for (index, face) in Face::ALL.into_iter().enumerate() {
        let mask = if face == window {
            LayerSet::NONE
        } else {
            solid_layer()
        };
        let Some(mut collider) = world.get_mut::<Collider3D>(cage.faces[index]) else {
            continue;
        };
        if collider.mask != mask {
            collider.mask = mask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{
        App, ColliderShape3D, LayerSet, PhysicsWorld3D, RigidBody3D, RigidBodyType3D,
        StepCollisionEvents3D, Transform, Vec3,
    };

    use crate::sim::grid::cell_center;
    use crate::sim::tuning::CELL;
    use crate::sim::BallType;

    fn app_with_container(window: Face) -> (App, ContainerCage) {
        let mut app = App::new_frame_loop();
        install(&mut app);
        let cage = spawn_container(&mut app, window);
        (app, cage)
    }

    /// The windows a contact is judged by are the game's own: the world's
    /// defaults are set for furniture, and a ball is 42 mm across.
    ///
    /// This is not a taste: a ball has 31 mm of clearance in a one-cell pocket, so
    /// with rapier's own windows (a contact for anything within 2 cm, reused
    /// until the pair has drifted 5 cm) a ball jammed in the material bounces
    /// for as long as it likes inside one unbroken contact, and neither the
    /// rules nor the player's ears ever hear about it.
    #[test]
    fn the_world_judges_a_contact_by_the_shapes_touching() {
        let (app, _) = app_with_container(Face::PosZ);
        let parameters = &app
            .world
            .resource::<PhysicsWorld3D>()
            .world
            .integration_parameters;

        assert_eq!(
            parameters.prediction_distance(),
            CONTACT_PREDICTION_DISTANCE,
            "a contact is the shapes touching, not a window around them"
        );
        assert_eq!(
            parameters.contact_recycle_distance(),
            CONTACT_RECYCLE_DISTANCE,
            "and a pair is looked at again every step"
        );
    }

    /// A ball rattling in a pocket of the field makes a contact on every bounce,
    /// however long it stays in there.
    ///
    /// Two blocks leave a one-cell slot between them — 72.8 mm of clearance for a
    /// 42 mm ball — and a ball let go down its middle bounces from one face to
    /// the other for as long as the test runs. Every one of those bounces is a
    /// contact the player hears and a hit point the block loses, so the count of
    /// contacts has to keep up with the count of bounces.
    #[test]
    fn a_ball_rattling_in_a_slot_makes_a_contact_on_every_bounce() {
        const STEPS: u32 = 240;

        let mut app = App::new_frame_loop();
        install(&mut app);
        let slot = cell_center(5, 5, 5);
        let mut block = |at: Vec3| {
            app.world.spawn((
                RigidBody3D {
                    body_type: RigidBodyType3D::Static,
                    ..Default::default()
                },
                Collider3D {
                    // A block is the cube the field draws it as: 96% of its
                    // cell, which leaves 72.8 mm between two of them.
                    shape: ColliderShape3D::Cuboid(Vec3::splat(CELL * 0.96)),
                    friction: 0.0,
                    restitution: 1.0,
                    sensor: false,
                    layer: LayerSet::of(Layer::Block),
                    mask: solid_layer(),
                },
                Transform {
                    translation: at,
                    ..Default::default()
                },
            ));
        };
        // A block either side of the slot, one cell apart: the ball's own cell
        // is the only empty one.
        block(slot + Vec3::new(0.0, CELL, 0.0));
        block(slot + Vec3::new(0.0, -CELL, 0.0));

        let ball = app
            .world
            .spawn((
                RigidBody3D {
                    body_type: RigidBodyType3D::Dynamic,
                    lock_rotation: true,
                    // The ball is small and quick, exactly as a shot ball is.
                    ccd: true,
                    initial_linear_velocity: Vec3::new(0.0, BallType::Standard.speed(), 0.0),
                    ..Default::default()
                },
                Collider3D {
                    shape: ColliderShape3D::Ball(BallType::Standard.diameter() * 0.5),
                    friction: 0.0,
                    restitution: 1.0,
                    sensor: false,
                    layer: LayerSet::of(Layer::Ball),
                    mask: ball_mask(),
                },
                Transform {
                    translation: slot,
                    ..Default::default()
                },
            ))
            .id();

        let mut way = Vec3::new(0.0, BallType::Standard.speed(), 0.0);
        let mut bounces = 0u32;
        let mut contacts = 0u32;
        let mut deepest = 0.0f32;
        for _ in 0..STEPS {
            app.world.run_schedule(draclyn::schedule::FixedUpdate);
            let physics = app.world.resource::<PhysicsWorld3D>();
            if let Some((now, _)) = physics.velocity(ball) {
                if way.angle_between(now) > 0.7 {
                    bounces += 1;
                }
                way = now;
            }
            if let Some(pose) = physics.body_pose_local(ball) {
                deepest = deepest.max((pose.translation - slot).length());
            }
            let _ = physics;
            if let Some(events) = app.world.get_resource::<StepCollisionEvents3D>() {
                contacts += events
                    .started()
                    .filter(|(a, b)| *a == ball || *b == ball)
                    .count() as u32;
            }
        }

        assert!(
            bounces >= 30,
            "the ball rattles in the slot all run long: {bounces} bounces in {STEPS} steps"
        );
        assert!(
            contacts >= bounces,
            "every bounce is a contact: {contacts} contacts for {bounces} bounces"
        );
        // And the face it bounces off is still the face the player can see: the
        // ball's centre at a touch is 15.4 mm from the slot's middle (36.4 mm to
        // the face, less the ball's own 21 mm radius). A contact is a spring, so
        // a ball thrown off a face presses a few millimetres into it on the step
        // it turns — five, measured here — where a ball left to rattle inside a
        // pair's stale contacts settled *forty* millimetres inside the block and
        // bounced there out of sight of the rules.
        assert!(
            deepest < 0.021,
            "a ball bounces off the face it is drawn with, not inside it: {deepest} m"
        );
    }

    /// The slab's inner surface is the container's wall, whatever face it is on: a
    /// ball bouncing off it once more is still inside the container.
    #[test]
    fn a_face_s_slab_starts_at_the_container_s_own_wall() {
        let (app, cage) = app_with_container(Face::PosZ);
        for (index, face) in Face::ALL.into_iter().enumerate() {
            let transform = *app
                .world
                .get::<Transform>(cage.faces[index])
                .expect("a slab");
            // The slabs are authored in the cube's own space, which is the space
            // the physical world lives in.
            let inner = transform.translation - face.normal() * (WALL_THICKNESS * 0.5);
            assert!(
                (inner - face.normal() * CUBE_HALF).length() < 1e-4,
                "{face:?}: the slab's inner surface is at {inner:?}, not on the container's wall"
            );
        }
    }

    #[test]
    fn only_the_window_face_lets_a_ball_through() {
        let (mut app, cage) = app_with_container(Face::NegZ);
        let mask_of = |app: &App, index: usize| {
            app.world
                .get::<Collider3D>(cage.faces[index])
                .expect("a slab")
                .mask
        };
        for (index, face) in Face::ALL.into_iter().enumerate() {
            let expected = if face == Face::NegZ {
                LayerSet::NONE
            } else {
                solid_layer()
            };
            assert_eq!(mask_of(&app, index), expected, "{face:?}");
        }

        // The window moves: the old face closes and the new one opens.
        set_window(&mut app.world, &cage, Face::PosX);
        for (index, face) in Face::ALL.into_iter().enumerate() {
            let expected = if face == Face::PosX {
                LayerSet::NONE
            } else {
                solid_layer()
            };
            assert_eq!(mask_of(&app, index), expected, "{face:?}");
        }
    }
}
