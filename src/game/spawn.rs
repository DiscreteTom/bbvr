//! Building the cube and the gun.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    App, AudioListener2D, Camera, ChildOf, Color, ComputedRect, DirectionalLight3D, Light3D,
    Mesh3D, Quat, ShaderMaterial3D, Transform, UiNode, Vec2, Vec3, Visibility, XrCamera3D,
    XrOrigin,
};

use crate::sim::face::Face;
use crate::sim::tuning::CUBE_SIDE;
use crate::sim::GunType;

use super::components::{CubeRoot, GunBarrel, GunRoot, HeadCamera, PreviewCamera, RigRefs};
use super::tuning::*;

/// The meshes of one face of the cube: its glass, its edge bars, and the ribs
/// that read as a closed surface.
#[derive(Clone, Debug)]
pub struct FaceParts {
    pub glass: Entity,
    pub frame: Vec<Entity>,
    pub ribs: Vec<Entity>,
}

/// The cube container: the root everything the simulation owns is parented to, and
/// the six faces that say which way in is open.
#[derive(Clone, Debug)]
pub struct CubeParts {
    pub root: Entity,
    /// One entry per face, in [`Face::ALL`] order.
    pub faces: [FaceParts; 6],
}

/// Spawn the tracked origin, head anchor and preview camera under it.
///
/// Everything the game places lives in the play space: the origin is where the
/// player is standing. The head anchor is its child, so its transform is the
/// pose the game reads the player by. A separate host camera follows the XR
/// left eye for the desktop preview. The container is not a child of either —
/// the world *is* the cube's own space, and the rig wears the inverse of the
/// cube's pose instead (see [`super::cube::update`]), so turning the container
/// turns the player around it.
pub fn spawn_xr_rig(app: &mut App) -> (Entity, Entity) {
    let origin = app
        .world
        .spawn((XrOrigin::default(), Transform::default()))
        .id();
    let head = app
        .world
        .spawn((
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
    // The host renderer draws through a separate camera. XR composes each eye
    // from the head anchor above plus the runtime's eye offset, while this one
    // previews the left eye directly in the desktop window.
    app.world.spawn((
        Camera::perspective(PC_PREVIEW_FOV_Y),
        PreviewCamera,
        Transform {
            translation: Vec3::new(0.0, EYE_HEIGHT, 0.0),
            rotation: Quat::from_rotation_x(-0.22),
            ..Default::default()
        },
        ChildOf(origin),
    ));
    (origin, head)
}

/// Spawn the small cube that marks the hand not holding the gun.
///
/// The marker has a mesh and a transform but deliberately no collider: it is
/// only a position cue, and nothing in the game can attack it.
pub fn spawn_off_hand(app: &mut App, origin: Entity) -> Entity {
    app.world
        .spawn((
            Mesh3D::cuboid(Vec3::splat(OFF_HAND_MARKER_SIZE), OFF_HAND_MARKER_COLOR).single_sided(),
            Transform {
                scale: Vec3::ZERO,
                ..Default::default()
            },
            ChildOf(origin),
        ))
        .id()
}

/// Lighting. The XR renderers shade from the lights in the scene plus a small
/// ambient term, so a scene with no light renders almost black.
///
/// The key light is the player's, not the container's: it rides the play-space rig,
/// so it keeps its bearing on the player however they turn the cube. Left at
/// the scene root instead it would sit in the container's own space with the blocks,
/// and turning the container would swing the lit side of the field around with it.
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
                // The play-space placement starts looking straight ahead. The
                // rig update turns this with the player's horizontal heading,
                // so the face on screen is always the lit face.
                rotation: Quat::IDENTITY,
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
            // The flash is a glow, not a surface: its far faces blend through
            // its near ones, so both sides have to draw. A solid is single-sided
            // by default, and culling the back would thin the tint the flash is
            // tuned to.
            let mut mesh = Mesh3D::cube(IMPACT_FLASH_SIZE, IMPACT_FLASH_COLOR)
                .blended()
                .two_sided();
            mesh.unlit = true;
            app.world
                .spawn((
                    mesh,
                    Transform {
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                    // The container's own space, like the blocks the markers sit on:
                    // a flash is drawn where it was struck, not in front of the
                    // player.
                    ChildOf(cube),
                ))
                .id()
        })
        .collect()
}

/// The beams a laser's sweep is drawn with: one per axis and direction, plus
/// space for a second laser firing in the same round.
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

/// The cube container: a cage of five faces and one window.
///
/// Every face is drawn as glass with a frame and a few ribs, so the player can
/// see the field inside from any angle. The window's own face is drawn bright
/// and clear instead, and it is the one the ball can leave by — so the look of
/// the cube *is* the rule the player is playing with.
/// The container lives in its own space: its root sits at the origin and everything
/// inside is authored in cube coordinates. The player's rig carries the inverse
/// of where the cube is held (see [`super::cube::update`]), so turning the container
/// turns the player around it instead of moving the container.
pub fn spawn_cube(app: &mut App) -> CubeParts {
    // The container is the common parent of world UI as well as its geometry. A
    // `UiNode` makes that scene root a layout root, so panels attached above the
    // container are reachable rather than reported as dangling controls.
    let root = app
        .world
        .spawn((
            CubeRoot,
            UiNode::full_rect(),
            ComputedRect::default(),
            Transform::default(),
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
                // The glass is a tint, not a surface: shading it per fragment
                // costs a whole screen of PBR for the few millimetres of light
                // it changes. Unlit leaves the colour the player reads.
                Mesh3D::quad(Vec2::splat(CUBE_SIDE), CAGE_GLASS_COLOR)
                    .blended()
                    .unlit(),
                ShaderMaterial3D::new(&crate::assets::shaders::CAGE_GLASS),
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
    pub styles: Vec<GunVariant>,
}

/// One gun model under the player's gun root or the shot marker.
#[derive(Clone, Copy, Debug)]
pub struct GunVariant {
    pub gun: GunType,
    pub root: Entity,
    pub barrel: Entity,
}

/// Both gun models in both places they are drawn: the player's hand and the
/// translucent marker a shot leaves behind.
#[derive(Resource, Default)]
pub struct GunModels {
    pub player: Vec<GunVariant>,
    pub ghost: Vec<GunVariant>,
    pub active: GunType,
}

pub fn spawn_gun(app: &mut App, origin: Entity) -> GunParts {
    // The gun is the player's, not the container's: it rides the play-space rig, and
    // the pose the aim system writes is read in the rig's own frame.
    let root = app
        .world
        .spawn((GunRoot, Transform::default(), ChildOf(origin)))
        .id();

    let styles: Vec<GunVariant> = GunType::ALL
        .into_iter()
        .map(|gun| {
            let model_root = app.world.spawn((Transform::default(), ChildOf(root))).id();
            let barrel = spawn_gun_model(&mut app.world, model_root, gun, false);
            if gun != GunType::Standard {
                app.world.entity_mut(model_root).insert(Visibility::Hidden);
            }
            GunVariant {
                gun,
                root: model_root,
                barrel,
            }
        })
        .collect();
    let barrel = styles
        .iter()
        .find(|style| style.gun == GunType::Standard)
        .map(|style| style.barrel)
        .expect("the standard gun is always in the catalogue");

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
        styles,
    }
}

/// The gun's body: the barrel that runs from the muzzle back into the hand, and
/// the grip that hangs under its breech. Returns the barrel.
///
/// `barrel` and `grip` are the colours the two pieces are drawn in — the gun
/// itself wears two close shades — and `blended` draws a paler copy of it as
/// the marker a shot leaves behind (see [`super::ghost`]) rather than the gun
/// the player is holding.
fn spawn_gun_body(
    world: &mut World,
    root: Entity,
    barrel: Color,
    grip: Color,
    blended: bool,
) -> Entity {
    let piece = |size: Vec3, color: Color| {
        let mesh = Mesh3D::cuboid(size, color).single_sided();
        if blended {
            mesh.blended()
        } else {
            mesh
        }
    };
    let barrel = world
        .spawn((
            piece(Vec3::new(0.045, 0.045, BARREL_LEN), barrel),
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
    world.spawn((
        piece(Vec3::new(0.055, 0.13, 0.06), grip),
        Transform {
            translation: Vec3::new(0.0, -0.08, MUZZLE_OFFSET - BARREL_Z),
            ..Default::default()
        },
        ChildOf(barrel),
    ));
    barrel
}

/// Spawn one catalogue gun under `root` and return its barrel.
pub(crate) fn spawn_gun_model(
    world: &mut World,
    root: Entity,
    gun: GunType,
    blended: bool,
) -> Entity {
    let barrel = match gun {
        GunType::Standard => {
            if blended {
                spawn_gun_body(world, root, GUN_GHOST_COLOR, GUN_GHOST_COLOR, true)
            } else {
                spawn_gun_body(world, root, GUN_COLOR, GUN_GRIP_COLOR, false)
            }
        }
        GunType::Draclyn => {
            let body = if blended {
                GUN_GHOST_COLOR
            } else {
                Color::rgb(0.025, 0.035, 0.05)
            };
            let grip = if blended {
                GUN_GHOST_COLOR
            } else {
                Color::rgb(0.20, 0.35, 0.42)
            };
            let barrel = spawn_gun_body(world, root, body, grip, blended);
            for side in [-1.0, 1.0] {
                let mut rail = Mesh3D::cuboid(
                    Vec3::new(0.012, 0.012, BARREL_LEN * 0.88),
                    Color::rgb(0.18, 0.82, 1.0),
                )
                .single_sided();
                if blended {
                    rail = rail.blended();
                }
                world.spawn((
                    rail,
                    Transform {
                        translation: Vec3::new(side * 0.032, 0.018, 0.0),
                        ..Default::default()
                    },
                    ChildOf(barrel),
                ));
            }
            barrel
        }
    };
    world.entity_mut(barrel).insert(GunBarrel);
    barrel
}

/// Show the equipped gun model and put the marker on the same one.
pub(crate) fn apply_gun_type(world: &mut World, gun: GunType) {
    let models = {
        let Some(models) = world.get_resource::<GunModels>() else {
            return;
        };
        GunModels {
            player: models.player.clone(),
            ghost: models.ghost.clone(),
            active: gun,
        }
    };
    for style in models.player.iter().chain(models.ghost.iter()) {
        if style.gun == gun {
            world.entity_mut(style.root).remove::<Visibility>();
        } else {
            world.entity_mut(style.root).insert(Visibility::Hidden);
        }
    }
    let active_barrel = models
        .player
        .iter()
        .find(|style| style.gun == gun)
        .map(|style| style.barrel);
    if let Some(barrel) = active_barrel {
        if let Some(mut refs) = world.get_resource_mut::<RigRefs>() {
            refs.barrel = barrel;
        }
    }
    if let Some(mut resource) = world.get_resource_mut::<GunModels>() {
        resource.active = gun;
    }
}

/// A copy of the gun's body, to stand where a shot was fired from.
///
/// It is the gun's own shape in a paler colour, with no aim line and no number:
/// the marker is only there to say where the volley came from, and it is placed
/// by [`super::ghost`].
pub fn spawn_gun_ghost(app: &mut App, container: Entity) -> (Entity, Vec<GunVariant>) {
    let root = app
        .world
        .spawn((
            // The copy marks a spot in the container, so it lives in the container's own
            // space and turns with it. It starts put away: there is no shot to
            // mark until the first trigger pull.
            Transform {
                scale: Vec3::ZERO,
                ..Default::default()
            },
            ChildOf(container),
        ))
        .id();
    let styles: Vec<GunVariant> = GunType::ALL
        .into_iter()
        .map(|gun| {
            let model_root = app.world.spawn((Transform::default(), ChildOf(root))).id();
            let barrel = spawn_gun_model(&mut app.world, model_root, gun, true);
            if gun != GunType::Standard {
                app.world.entity_mut(model_root).insert(Visibility::Hidden);
            }
            GunVariant {
                gun,
                root: model_root,
                barrel,
            }
        })
        .collect();
    (root, styles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::CubePose;
    use draclyn::ecs::prelude::QueryState;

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

    #[test]
    fn every_cage_face_uses_the_compiled_glass_surface_shader() {
        let mut app = App::new_frame_loop();
        let cube = spawn_cube(&mut app);
        for face in cube.faces {
            let material = app
                .world
                .get::<ShaderMaterial3D>(face.glass)
                .expect("the glass carries its custom shader");
            assert_eq!(
                material.shader.key,
                crate::assets::shaders::CAGE_GLASS.key,
                "the generated shader is what the face draws with"
            );
        }
    }

    /// The key light is a lamp in the play space, not a part of the container:
    /// turning the container turns the container under it, so the light keeps the bearing
    /// it was authored with however the container is held.
    #[test]
    fn the_key_light_keeps_its_bearing_however_the_container_is_turned() {
        let mut app = App::new_frame_loop();
        let (origin, _) = spawn_xr_rig(&mut app);
        let light = spawn_lighting(&mut app, origin);
        let authored = *app.world.get::<Transform>(light).expect("a placed light");

        for container in [
            Quat::IDENTITY,
            CubePose::default().rotation,
            Quat::from_rotation_y(2.4) * Quat::from_rotation_x(-0.9),
        ] {
            // The rig the player's own things ride wears the inverse of where
            // the cube is held.
            let (translation, rotation) = CubePose {
                rotation: container,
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
            let seen = container * (world_transform(&app.world, light).rotation * Vec3::NEG_Z);
            let want = authored.rotation * Vec3::NEG_Z;
            assert!(
                (seen - want).length() < 1e-4,
                "the light turned with the container: {seen:?} against {want:?}"
            );
        }
    }

    /// The face a player looks at is the brightest one: the key light must
    /// arrive from behind the eye along the player's forward axis, not from
    /// above or off to one side.
    #[test]
    fn the_key_light_lights_the_player_facing_side_head_on() {
        let mut app = App::new_frame_loop();
        let (origin, _) = spawn_xr_rig(&mut app);
        let light = spawn_lighting(&mut app, origin);
        let transform = app.world.get::<Transform>(light).expect("a placed light");
        let travel = transform.rotation * Vec3::NEG_Z;
        let toward_light = -travel;

        assert!(
            toward_light.dot(Vec3::Z) > 1.0 - 1e-6,
            "the player-facing side (+Z) must receive the key light head-on: {travel:?}"
        );
        assert!(
            toward_light.x.abs() < 1e-6 && toward_light.y.abs() < 1e-6,
            "the key light must not bias the bright side above or to one side: {travel:?}"
        );
    }

    /// The test above composes the hierarchy itself. This one runs the engine's
    /// real schedule and reads the light through the same collector the desktop
    /// and XR renderers use, so a stale `GlobalTransform` cannot pass.
    #[test]
    fn the_renderer_collects_the_key_light_in_the_moving_origin_frame() {
        let mut app = draclyn::AppBuilder::new().headless().build_3d();
        app.add_module(draclyn::SceneModule);
        let (origin, _) = spawn_xr_rig(&mut app);
        let light = spawn_lighting(&mut app, origin);
        let authored = *app.world.get::<Transform>(light).expect("a placed light");

        for container in [
            Quat::IDENTITY,
            CubePose::default().rotation,
            Quat::from_rotation_y(2.4) * Quat::from_rotation_x(-0.9),
        ] {
            let (translation, rotation) = CubePose {
                rotation: container,
                ..Default::default()
            }
            .rig();
            *app.world.get_mut::<Transform>(origin).expect("the rig") = Transform {
                translation,
                rotation,
                ..Default::default()
            };
            app.update();

            let light = draclyn::collect_lights3d(&mut app.world)
                .into_iter()
                .next()
                .expect("the key light reaches the renderer");
            let seen = container * light.forward;
            let want = authored.rotation * Vec3::NEG_Z;
            assert!(
                (seen - want).length() < 1e-4,
                "the renderer read a stale light direction: {seen:?} against {want:?}"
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

    #[test]
    fn the_empty_hand_marker_is_a_collisionless_cube() {
        let mut app = App::new_frame_loop();
        let origin = app.world.spawn(()).id();
        let marker = spawn_off_hand(&mut app, origin);

        assert_eq!(
            app.world
                .get::<ChildOf>(marker)
                .expect("the marker follows the player")
                .0,
            origin
        );
        assert!(
            app.world.get::<Mesh3D>(marker).is_some(),
            "the marker has a cube model"
        );
        assert!(
            app.world.get::<draclyn::Collider3D>(marker).is_none(),
            "the position cue cannot be struck"
        );
        assert_eq!(
            app.world
                .get::<Transform>(marker)
                .expect("the marker is placed")
                .scale,
            Vec3::ZERO,
            "there is no hand pose until the runtime supplies one"
        );
    }

    /// The copy a shot leaves is the gun's own body — a barrel and the grip
    /// under it — in a paler, blended colour, with no aim line and no number on
    /// it. It lives in the container and starts put away.
    #[test]
    fn the_shot_s_marker_is_a_paler_copy_of_the_gun() {
        let mut app = App::new_frame_loop();
        let container = app.world.spawn(()).id();
        let (ghost, styles) = spawn_gun_ghost(&mut app, container);

        assert_eq!(
            app.world
                .get::<ChildOf>(ghost)
                .expect("the copy is in the container")
                .0,
            container,
            "the marker lives in the container's own space"
        );
        assert_eq!(
            app.world
                .get::<Transform>(ghost)
                .expect("a placed copy")
                .scale,
            Vec3::ZERO,
            "and it starts put away"
        );

        assert_eq!(styles.len(), GunType::ALL.len());
        let standard = styles
            .iter()
            .find(|style| style.gun == GunType::Standard)
            .expect("the standard copy");
        let barrel = app
            .world
            .get::<Mesh3D>(standard.barrel)
            .expect("the copy has a barrel");
        assert_eq!(
            barrel.alpha_mode,
            draclyn::AlphaMode3D::Blend,
            "see-through"
        );
        assert!(
            barrel.color.a < 1.0,
            "paler than the gun: {:?}",
            barrel.color
        );
        assert_eq!(
            barrel.color.a, GUN_GHOST_ALPHA,
            "the copy uses the tuned, clearly visible opacity"
        );
        assert!(
            barrel.color.a >= 0.50,
            "the shot marker stays easy to see: {:?}",
            barrel.color
        );
        assert!(barrel.texture.is_none(), "the copy wears no number");

        // The grip under the breech is part of the copy, and the barrel has no
        // other child: there is no aim line hanging off the marker.
        let mut grip = 0;
        let mut children = QueryState::<(&ChildOf, &Mesh3D)>::new(&mut app.world);
        for (child_of, mesh) in children.iter(&app.world) {
            if child_of.0 != standard.barrel {
                continue;
            }
            grip += 1;
            assert!(
                mesh.color.a < 1.0,
                "the grip is part of the pale copy: {:?}",
                mesh.color
            );
        }
        assert_eq!(grip, 1, "the grip hangs under the barrel");
    }

    #[test]
    fn the_draclyn_gun_has_its_own_rails() {
        let mut app = App::new_frame_loop();
        let root = app.world.spawn(Transform::default()).id();
        let barrel = spawn_gun_model(&mut app.world, root, GunType::Draclyn, false);

        let mut children = QueryState::<&ChildOf>::new(&mut app.world);
        let under_barrel = children
            .iter(&app.world)
            .filter(|child| child.0 == barrel)
            .count();
        assert_eq!(
            under_barrel, 3,
            "the Draclyn model adds two cyan rails beside the grip"
        );
    }
}
