//! The physical world: the room's collision, the layers, and the two spaces.
//!
//! The cube's own space *is* the physics world's space, and it stays there: the
//! world's base is the identity and nothing in it is ever re-posed. The player
//! holds the room by moving their own frame around it instead — the rig wears
//! the inverse of the cube's pose (see [`super::cube::update`]) — so the balls'
//! flight and the grid's geometry stay in the cube's own coordinates, and
//! nothing in the rules has to convert anything.
//!
//! The room is a cage of six static slabs, one per face. Five are walls; the
//! window's own slab is there but collides with nothing, which is the whole of
//! "the window is the only way in and out".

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
    /// The room's six faces: five closed, and one window.
    Room,
    /// A block standing on the grid.
    Block,
    /// A ball in flight.
    Ball,
}

/// What a ball collides with: the room and the blocks, and no other ball.
pub fn ball_mask() -> LayerSet {
    LayerSet::of([Layer::Room, Layer::Block])
}

/// The layer a wall or a block is on.
pub fn solid_layer() -> LayerSet {
    LayerSet::of(Layer::Ball)
}

/// The room's own collision: the six slabs, in [`Face::ALL`] order.
#[derive(Clone, Copy, Debug)]
pub struct RoomCage {
    pub faces: [Entity; 6],
}

/// One of the room's own collision faces.
///
/// A wall takes no damage: every face is a mirror, so nothing about a ball
/// touching one ever reaches the rules. It is its own marker so the view can
/// tell a bounce off the cube from anything else the ball meets — see
/// [`super::touches`].
#[derive(Component, Clone, Copy, Debug)]
pub struct RoomWall;

/// Wire the physics world in: the game's own integrator settings, and no
/// gravity — the cube is a box of gravity-free space.
pub fn install(app: &mut App) {
    app.add_module(Physics3DModule);
    app.world
        .resource_mut::<PhysicsWorld3D>()
        .set_gravity(Vec3::ZERO);
}

/// Spawn the room's six collision slabs.
///
/// Each slab reaches outwards from its face, so its inner surface is exactly
/// the room's wall. They are authored in the cube's own space, like every block
/// and ball: the physical world never moves, and the player's rig carries the
/// inverse of the cube's pose instead (see [`super::cube::update`]).
pub fn spawn_room(app: &mut App, window: Face) -> RoomCage {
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
                    layer: LayerSet::of(Layer::Room),
                    mask: solid_layer(),
                },
                Transform {
                    translation: normal * (CUBE_HALF + WALL_THICKNESS * 0.5),
                    rotation: Quat::from_rotation_arc(Vec3::Z, normal),
                    ..Default::default()
                },
                RoomWall,
            ))
            .id();
        faces.push(entity);
    }
    let cage = RoomCage {
        faces: faces.try_into().expect("one slab per face"),
    };
    set_window(&mut app.world, &cage, window);
    cage
}

/// Open `window` and close the other five faces.
///
/// A closed face collides with the balls; the window's own slab is left in
/// place and made to collide with nothing, which is what a ball can pass
/// through. The write only happens when the window actually moves, so a room
/// nobody is shooting at costs nothing.
pub fn set_window(world: &mut World, cage: &RoomCage, window: Face) {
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
    use draclyn::App;

    fn app_with_room(window: Face) -> (App, RoomCage) {
        let mut app = App::new_frame_loop();
        install(&mut app);
        let cage = spawn_room(&mut app, window);
        (app, cage)
    }

    /// The slab's inner surface is the room's wall, whatever face it is on: a
    /// ball bouncing off it once more is still inside the room.
    #[test]
    fn a_face_s_slab_starts_at_the_room_s_own_wall() {
        let (app, cage) = app_with_room(Face::PosZ);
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
                "{face:?}: the slab's inner surface is at {inner:?}, not on the room's wall"
            );
        }
    }

    #[test]
    fn only_the_window_face_lets_a_ball_through() {
        let (mut app, cage) = app_with_room(Face::NegZ);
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
