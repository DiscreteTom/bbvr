//! Building the cube and the gun.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    App, AudioListener2D, Camera, ChildOf, ComputedRect, DirectionalLight3D, Light3D, Mesh3D, Quat,
    ShaderMaterial3D, Transform, UiNode, Vec3, Visibility, XrCamera3D, XrOrigin,
};

use crate::sim::GunType;
use draclyn::prefab::PrefabComponent;
use project_components::container::Cage;
pub use project_components::container::FaceParts;
mod gun;
pub(crate) use gun::{place_barrel, spawn_gun_model};
#[cfg(test)]
mod tests;

use super::components::{CubeRoot, GunBarrel, GunRoot, HeadCamera, PreviewCamera, RigRefs};
use super::tuning::*;

/// The cube container: the root everything the simulation owns is parented to, and
/// the six faces that say which way in is open.
#[derive(Clone, Debug)]
pub struct CubeParts {
    pub root: Entity,
    /// One entry per face, in [`crate::sim::Face::ALL`] order.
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
    let world = &mut app.world;
    world.get_resource_or_insert_with(project_components::prefab_registry);
    let root = crate::assets::prefabs::container::prefab()
        .spawn(world, crate::assets::prefabs::editor_assets())
        .unwrap_or_else(|e| {
            log::error!("Cannot load container: {e}");
            world.spawn_empty().id()
        });
    // The coordinate frame belongs to the simulation, even after an editor move.
    world.entity_mut(root).insert((
        CubeRoot,
        UiNode::full_rect(),
        ComputedRect::default(),
        Transform::default(),
    ));
    if world.get::<Cage>(root).is_none() {
        log::error!("Container root needs bbvr::Cage, using the default shell");
        Cage::apply(world, root, Default::default()).expect("default shell is valid");
    }
    let faces = world
        .get::<Cage>(root)
        .expect("installed shell")
        .faces
        .clone();
    for face in &faces {
        world
            .entity_mut(face.glass)
            .insert(ShaderMaterial3D::new(&crate::assets::shaders::CAGE_GLASS));
    }
    CubeParts { root, faces }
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

    let styles = gun::variants(&mut app.world, root, false);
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
    let styles = gun::variants(&mut app.world, root, true);
    (root, styles)
}
