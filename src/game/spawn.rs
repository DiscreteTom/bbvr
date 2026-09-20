//! Building the cube, the gun and the HUD.

use draclyn::ecs::prelude::Entity;
use draclyn::{
    App, AudioListener2D, Camera, ChildOf, Color, ColorRectBuilder, DirectionalLight3D,
    LabelBuilder, Light3D, Mesh3D, OmniLight3D, Quat, Transform, UiNode, Vec2, Vec3, XrCamera3D,
    XrOrigin,
};

use crate::sim::face::Face;
use crate::sim::tuning::CUBE_SIDE;

use super::components::{CubePose, CubeRoot, GunBarrel, GunRoot, HeadCamera, HudBack, HudLabel};
use super::tuning::*;

/// The meshes of one face of the cube: its glass, its edge bars, and the ribs
/// that read as a closed surface.
#[derive(Clone, Debug)]
pub struct FaceParts {
    pub glass: Entity,
    pub frame: Vec<Entity>,
    pub ribs: Vec<Entity>,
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
/// player is standing, and the camera and the cube are both children of it, so
/// recentring the play space moves the player and the cube together.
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
/// The key light comes back so the loss can drop the play space down.
pub fn spawn_lighting(app: &mut App) -> Entity {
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
        ))
        .id()
}

/// The lights the impact flashes borrow from.
pub fn spawn_impact_lights(app: &mut App) -> Vec<Entity> {
    (0..IMPACT_LIGHT_POOL)
        .map(|_| {
            app.world
                .spawn((
                    Light3D {
                        color: IMPACT_LIGHT_COLOR,
                        energy: 0.0,
                        range: IMPACT_LIGHT_RANGE,
                        attenuation: 1.4,
                        ..Default::default()
                    },
                    OmniLight3D::default(),
                    Transform::default(),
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
                    Mesh3D::cuboid(Vec3::ONE, LASER_BEAM_COLOR),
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
pub fn spawn_cube(app: &mut App, origin: Entity, pose: &CubePose) -> CubeParts {
    let root = app
        .world
        .spawn((
            CubeRoot,
            Transform {
                translation: pose.translation,
                rotation: pose.rotation,
                ..Default::default()
            },
            ChildOf(origin),
        ))
        .id();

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
                Mesh3D::quad(Vec2::splat(CUBE_SIDE), CAGE_GLASS_COLOR).blended(),
                Transform::default(),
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
                        Mesh3D::cuboid(size, CUBE_FRAME_COLOR),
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
                            Mesh3D::cuboid(size, CUBE_RIB_COLOR),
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

pub fn spawn_gun(app: &mut App) -> GunParts {
    let root = app.world.spawn((GunRoot, Transform::default())).id();

    let barrel = app
        .world
        .spawn((
            GunBarrel,
            Mesh3D::cuboid(Vec3::new(0.045, 0.045, BARREL_LEN), GUN_COLOR),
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
        Mesh3D::cuboid(Vec3::new(0.055, 0.13, 0.06), Color::rgb(0.15, 0.15, 0.19)),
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
                    ),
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

/// A wide, low panel across the top of the view.
///
/// The engine draws screen-space UI into the headset too, so this one label is
/// what the player reads both in the preview window and in VR.
pub fn spawn_hud(app: &mut App) -> Entity {
    let rect = UiNode::bar(Vec2::new(980.0, 34.0), 150.0);
    let back = ColorRectBuilder::new(Color::rgba(0.02, 0.03, 0.05, 0.55)).spawn(
        &mut app.world,
        rect,
        None,
    );
    app.world.entity_mut(back).insert(HudBack);

    let label = LabelBuilder::new("BBVR")
        .font_size(17.0)
        .colored(Color::rgb(0.88, 0.94, 1.0))
        .spawn(&mut app.world, rect, None);
    app.world.entity_mut(label).insert(HudLabel);
    label
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gun's root stands at the muzzle, and -Z is the way it points, so the
    /// barrel has to hang back from it: a positive z is the way to the hand.
    #[test]
    fn the_gun_art_runs_from_the_muzzle_into_the_hand() {
        let mut app = App::new_frame_loop();
        let gun = spawn_gun(&mut app);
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
