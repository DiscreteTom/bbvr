//! The physical world: the room's collision, the layers, and the two spaces.
//!
//! The cube's own space *is* the physics world's space. The player's hand moves
//! the cube's pose, and the game hands that pose to the engine as the physics
//! world's base transform, so the whole physical world turns with the room
//! while everything inside it — the balls' flight, the grid's geometry — stays
//! in the cube's own coordinates. Nothing in the rules has to convert anything.
//!
//! The room is a cage of six static slabs, one per face. Five are walls; the
//! window's own slab is there but collides with nothing, which is the whole of
//! "the window is the only way in and out".

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{
    App, Collider3D, ColliderShape3D, LayerSet, Physics3DModule, PhysicsBase3D, PhysicsLayer,
    PhysicsWorld3D, Quat, RigidBody3D, RigidBodyType3D, Transform, Vec3,
};

use crate::sim::tuning::{CUBE_HALF, CUBE_SIDE};
use crate::sim::Face;

use super::components::CubePose;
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

/// Wire the physics world in: the game's own integrator settings, and no
/// gravity — the cube is a box of gravity-free space.
pub fn install(app: &mut App) {
    app.add_module(Physics3DModule);
    app.world
        .resource_mut::<PhysicsWorld3D>()
        .set_gravity(Vec3::ZERO);
}

/// Put the physics world where the cube is.
///
/// Everything the physics engine holds keeps its own space; only the pose the
/// ECS reads back moves. Turning the room is this call, and nothing else.
pub fn set_base(world: &mut World, pose: &CubePose) {
    let Some(mut physics) = world.get_resource_mut::<PhysicsWorld3D>() else {
        return;
    };
    physics.set_base_transform(PhysicsBase3D::from_pose(pose.translation, pose.rotation));
}

/// Spawn the room's six collision slabs.
///
/// Each slab reaches outwards from its face, so its inner surface is exactly
/// the room's wall. They live at the scene root: the physics world's base is
/// what puts them in the room, and a slab under the cube's own art would be
/// placed twice.
pub fn spawn_room(app: &mut App, pose: &CubePose, window: Face) -> RoomCage {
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
                    translation: pose.to_world(normal * (CUBE_HALF + WALL_THICKNESS * 0.5)),
                    rotation: pose.rotation * Quat::from_rotation_arc(Vec3::Z, normal),
                    ..Default::default()
                },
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
        let pose = CubePose::default();
        let cage = spawn_room(&mut app, &pose, window);
        (app, cage)
    }

    /// The slab's inner surface is the room's wall, whatever face it is on: a
    /// ball bouncing off it once more is still inside the room.
    #[test]
    fn a_face_s_slab_starts_at_the_room_s_own_wall() {
        let (app, cage) = app_with_room(Face::PosZ);
        let pose = CubePose::default();
        for (index, face) in Face::ALL.into_iter().enumerate() {
            let transform = *app
                .world
                .get::<Transform>(cage.faces[index])
                .expect("a slab");
            let local = pose.to_local(transform.translation);
            let inner = local - face.normal() * (WALL_THICKNESS * 0.5);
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
