//! Building the cube and the gun.

use draclyn::ecs::prelude::Entity;
use draclyn::{
    App, AudioListener2D, Camera, ChildOf, Color, DirectionalLight3D, Light3D, Mesh3D, Quat,
    Transform, Vec2, Vec3, XrCamera3D, XrOrigin,
};

use crate::sim::face::Face;
use crate::sim::tuning::{CELL, CUBE_SIDE};

use super::components::{CubeRoot, GunBarrel, GunRoot, HeadCamera};
use super::tuning::*;

/// The meshes of one face of the cube: its glass, its edge bars, the ribs that
/// read as a closed surface, and the field's own wall inside it.
#[derive(Clone, Debug)]
pub struct FaceParts {
    pub glass: Entity,
    pub frame: Vec<Entity>,
    pub ribs: Vec<Entity>,
    /// The inner room's face on this side, one cell in from the glass: drawn
    /// as a semi-transparent red sheet when the field's box has reached it.
    pub wall: Entity,
}

/// The cube room: the root everything the simulation owns is parented to, and
/// the six faces that say which way in is open.
#[derive(Clone, Debug)]
pub struct CubeParts {
    pub root: Entity,
    /// One entry per face, in [`Face::ALL`] order.
    pub faces: [FaceParts; 6],
}

/// Spawn the tracked origin and the headset camera under it.
///
/// Everything the game places lives in the play space: the origin is where the
/// player is standing, and the camera is its child, so the head's own transform
/// is the pose the game reads the player by. The room is not a child of it —
/// the world *is* the cube's own space, and the rig wears the inverse of the
/// cube's pose instead (see [`super::cube::update`]), so turning the room turns
/// the player around it.
pub fn spawn_xr_rig(app: &mut App) -> (Entity, Entity) {
    let origin = app
        .world
        .spawn((XrOrigin::default(), Transform::default()))
        .id();
    let camera = app
        .world
        .spawn((
            Camera::default_3d(),
            XrCamera3D,
            HeadCamera,
            // Spatial audio is panned between these ears, which is how the
            // player hears which corner of the cube a hit landed in.
            AudioListener2D::new(0.18),
            Transform {
                translation: Vec3::new(0.0, EYE_HEIGHT, 0.0),
                rotation: Quat::from_rotation_x(-0.22),
                ..Default::default()
            },
            ChildOf(origin),
        ))
        .id();
    (origin, camera)
}

/// Lighting. The XR renderers shade from the lights in the scene plus a small
/// ambient term, so a scene with no light renders almost black.
///
/// The key light is the player's, not the room's: it rides the play-space rig,
/// so it keeps its bearing on the player however they turn the cube. Left at
/// the scene root instead it would sit in the room's own space with the blocks,
/// and turning the room would swing the lit side of the field around with it.
///
/// The key light comes back so the loss can drop the play space down.
pub fn spawn_lighting(app: &mut App, origin: Entity) -> Entity {
    app.world
        .spawn((
            Light3D {
                color: KEY_LIGHT_COLOR,
                energy: KEY_LIGHT_ENERGY,
                ..Default::default()
            },
            DirectionalLight3D::default(),
            Transform {
                // Down and toward the player's end of the play space.
                rotation: Quat::from_rotation_x(-1.05) * Quat::from_rotation_y(0.35),
                ..Default::default()
            },
            ChildOf(origin),
        ))
        .id()
}

/// The flashes an impact borrows: the marker the struck cell wears while the hit
/// is new.
///
/// A light at the impact point would join every draw's light table, and every
/// lit fragment in the cube would then run a whole extra BRDF per impact still
/// in flight. The marker is an unlit box around the struck cell instead: it
/// reads from outside the cube just the same — which is the whole job of the
/// light channel — at the cost of one small blended draw.
pub fn spawn_impact_flashes(app: &mut App, cube: Entity) -> Vec<Entity> {
    (0..IMPACT_FLASH_POOL)
        .map(|_| {
            let mut mesh = Mesh3D::cube(IMPACT_FLASH_SIZE, IMPACT_FLASH_COLOR).blended();
            mesh.unlit = true;
            app.world
                .spawn((
                    mesh,
                    Transform {
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                    // The room's own space, like the blocks the markers sit on:
                    // a flash is drawn where it was struck, not in front of the
                    // player.
                    ChildOf(cube),
                ))
                .id()
        })
        .collect()
}

/// The beams a laser's sweep is drawn with: one per axis and direction, plus
/// room for a second laser firing in the same round.
pub fn spawn_laser_beams(app: &mut App, cube: Entity) -> Vec<Entity> {
    (0..LASER_BEAM_POOL)
        .map(|_| {
            app.world
                .spawn((
                    Mesh3D::cuboid(Vec3::ONE, LASER_BEAM_COLOR)
                        .unlit()
                        .single_sided(),
                    Transform {
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                    // The beams are drawn in the cube's own space, so they turn
                    // with it for free.
                    ChildOf(cube),
                ))
                .id()
        })
        .collect()
}

/// The cube room: a cage of five faces and one window.
///
/// Every face is drawn as glass with a frame and a few ribs, so the player can
/// see the field inside from any angle. The window's own face is drawn bright
/// and clear instead, and it is the one the ball can leave by — so the look of
/// the cube *is* the rule the player is playing with.
/// The room lives in its own space: its root sits at the origin and everything
/// inside is authored in cube coordinates. The player's rig carries the inverse
/// of where the cube is held (see [`super::cube::update`]), so turning the room
/// turns the player around it instead of moving the room.
pub fn spawn_cube(app: &mut App) -> CubeParts {
    let root = app.world.spawn((CubeRoot, Transform::default())).id();

    let half = CUBE_SIDE * 0.5;
    let bar = FACE_BAR;
    let ribs = FACE_RIBS;
    let mut faces = Vec::new();
    for face in Face::ALL {
        let rotation = Quat::from_rotation_arc(Vec3::Z, face.normal());
        let node = app
            .world
            .spawn((
                Transform {
                    translation: face.normal() * half,
                    rotation,
                    ..Default::default()
                },
                ChildOf(root),
            ))
            .id();

        let glass = app
            .world
            .spawn((
                // The glass is a tint, not a surface: shading it per fragment
                // costs a whole screen of PBR for the few millimetres of light
                // it changes. Unlit leaves the colour the player reads.
                Mesh3D::quad(Vec2::splat(CUBE_SIDE), CAGE_GLASS_COLOR)
                    .blended()
                    .unlit(),
                Transform::default(),
                ChildOf(node),
            ))
            .id();

        // The field's own wall, one cell in from the glass: the inner room's
        // face the box grows up against. It is drawn only on a face the field
        // has reached (see [`super::sync`]), so the player can watch the walls
        // close in.
        let wall = app
            .world
            .spawn((
                Mesh3D::quad(Vec2::splat(FIELD_WALL_SIDE), FIELD_WALL_COLOR)
                    .blended()
                    .unlit(),
                Transform {
                    // The face node's own +Z runs outward along the normal, so
                    // one cell inward is a negative local z.
                    translation: Vec3::new(0.0, 0.0, -CELL),
                    scale: Vec3::ZERO,
                    ..Default::default()
                },
                ChildOf(node),
            ))
            .id();

        let mut frame = Vec::new();
        let inset = half - bar * 0.5;
        for (translation, size) in [
            (Vec3::new(0.0, inset, 0.0), Vec3::new(CUBE_SIDE, bar, bar)),
            (Vec3::new(0.0, -inset, 0.0), Vec3::new(CUBE_SIDE, bar, bar)),
            (Vec3::new(-inset, 0.0, 0.0), Vec3::new(bar, CUBE_SIDE, bar)),
            (Vec3::new(inset, 0.0, 0.0), Vec3::new(bar, CUBE_SIDE, bar)),
        ] {
            frame.push(
                app.world
                    .spawn((
                        Mesh3D::cuboid(size, CUBE_FRAME_COLOR).single_sided(),
                        Transform {
                            translation,
                            ..Default::default()
                        },
                        ChildOf(node),
                    ))
                    .id(),
            );
        }

        let mut rib_bars = Vec::new();
        let rib = bar * 0.6;
        for step in 1..=ribs {
            let at = (step as f32 / (ribs + 1) as f32 - 0.5) * CUBE_SIDE;
            for (translation, size) in [
                (Vec3::new(at, 0.0, 0.0), Vec3::new(rib, CUBE_SIDE, rib)),
                (Vec3::new(0.0, at, 0.0), Vec3::new(CUBE_SIDE, rib, rib)),
            ] {
                rib_bars.push(
                    app.world
                        .spawn((
                            Mesh3D::cuboid(size, CUBE_RIB_COLOR).single_sided(),
                            Transform {
                                translation,
                                ..Default::default()
                            },
                            ChildOf(node),
                        ))
                        .id(),
                );
            }
        }

        faces.push(FaceParts {
            glass,
            frame,
            ribs: rib_bars,
            wall,
        });
    }

    CubeParts {
        root,
        faces: faces.try_into().expect("one entry per face"),
    }
}

/// The gun and its aim line, parented to a root the aim system moves.
pub struct GunParts {
    pub root: Entity,
    pub barrel: Entity,
    pub aim_line: Vec<Entity>,
}

pub fn spawn_gun(app: &mut App, origin: Entity) -> GunParts {
    // The gun is the player's, not the room's: it rides the play-space rig, and
    // the pose the aim system writes is read in the rig's own frame.
    let root = app
        .world
        .spawn((GunRoot, Transform::default(), ChildOf(origin)))
        .id();

    let barrel = app
        .world
        .spawn((
            GunBarrel,
            Mesh3D::cuboid(Vec3::new(0.045, 0.045, BARREL_LEN), GUN_COLOR).single_sided(),
            Transform {
                translation: Vec3::new(0.0, 0.0, BARREL_Z),
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();

    // The grip hangs under the breech, which is where the hand is: the barrel
    // is a child of the root at the muzzle, so its centre is BARREL_Z back from
    // the muzzle and the hand is MUZZLE_OFFSET back from it.
    app.world.spawn((
        Mesh3D::cuboid(Vec3::new(0.055, 0.13, 0.06), Color::rgb(0.15, 0.15, 0.19)).single_sided(),
        Transform {
            translation: Vec3::new(0.0, -0.08, MUZZLE_OFFSET - BARREL_Z),
            ..Default::default()
        },
        ChildOf(barrel),
    ));

    // One segment per run of the line between two surfaces. The line reflects
    // off the cube, inside and out, so it is a chain of short beams rather than
    // a single one; the unused ones are scaled away.
    let aim_line = (0..AIM_LINE_SEGMENTS)
        .map(|_| {
            app.world
                .spawn((
                    Mesh3D::cuboid(
                        Vec3::new(AIM_LINE_RADIUS, AIM_LINE_RADIUS, 1.0),
                        AIM_LINE_COLOR,
                    )
                    // The aim line is light, not a surface: it has no shading
                    // to gain from the PBR pass.
                    .unlit()
                    .single_sided(),
                    Transform {
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                    ChildOf(root),
                ))
                .id()
        })
        .collect();

    GunParts {
        root,
        barrel,
        aim_line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::CubePose;

    /// The world pose of an entity, composed down from the root the way the
    /// renderer reads it.
    fn world_transform(world: &draclyn::ecs::prelude::World, entity: Entity) -> Transform {
        let mut placed = *world.get::<Transform>(entity).expect("a placed entity");
        let mut current = entity;
        while let Some(parent) = world.get::<ChildOf>(current).map(|child| child.0) {
            let above = *world.get::<Transform>(parent).expect("a placed parent");
            placed = Transform {
                translation: above.translation + above.rotation * placed.translation,
                rotation: above.rotation * placed.rotation,
                ..Default::default()
            };
            current = parent;
        }
        placed
    }

    /// The key light is a lamp in the play space, not a part of the room:
    /// turning the room turns the room under it, so the light keeps the bearing
    /// it was authored with however the room is held.
    #[test]
    fn the_key_light_keeps_its_bearing_however_the_room_is_turned() {
        let mut app = App::new_frame_loop();
        let (origin, _) = spawn_xr_rig(&mut app);
        let light = spawn_lighting(&mut app, origin);
        let authored = *app.world.get::<Transform>(light).expect("a placed light");

        for room in [
            Quat::IDENTITY,
            CubePose::default().rotation,
            Quat::from_rotation_y(2.4) * Quat::from_rotation_x(-0.9),
        ] {
            // The rig the player's own things ride wears the inverse of where
            // the cube is held.
            let (translation, rotation) = CubePose {
                rotation: room,
                ..Default::default()
            }
            .rig();
            *app.world.get_mut::<Transform>(origin).expect("the rig") = Transform {
                translation,
                rotation,
                ..Default::default()
            };

            // A directional light shines along its own -Z, and what the player
            // sees is the world direction taken back into their own frame.
            let seen = room * (world_transform(&app.world, light).rotation * Vec3::NEG_Z);
            let want = authored.rotation * Vec3::NEG_Z;
            assert!(
                (seen - want).length() < 1e-4,
                "the light turned with the room: {seen:?} against {want:?}"
            );
        }
    }

    /// The gun's root stands at the muzzle, and -Z is the way it points, so the
    /// barrel has to hang back from it: a positive z is the way to the hand.
    #[test]
    fn the_gun_art_runs_from_the_muzzle_into_the_hand() {
        let mut app = App::new_frame_loop();
        let origin = app.world.spawn(()).id();
        let gun = spawn_gun(&mut app, origin);
        let barrel = app
            .world
            .get::<Transform>(gun.barrel)
            .copied()
            .expect("the gun has a barrel");

        assert!(
            barrel.translation.z > 0.0,
            "the art hangs back from the muzzle, not out in front of it: {}",
            barrel.translation.z
        );
        let tip = barrel.translation.z - BARREL_LEN * 0.5;
        assert!(
            tip.abs() < 1e-6,
            "the barrel's tip sits on the muzzle, where the ball leaves: {tip}"
        );
        let breech = barrel.translation.z + BARREL_LEN * 0.5;
        assert!(
            breech <= MUZZLE_OFFSET + 1e-6,
            "and its breech is no further back than the hand: {breech}"
        );
        assert!(
            MUZZLE_OFFSET - breech < 0.10,
            "the hand holds the breech, not a gun floating in mid air: {} m of gap",
            MUZZLE_OFFSET - breech
        );
    }
}
