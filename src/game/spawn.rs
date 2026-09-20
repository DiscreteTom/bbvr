//! Building the room, the gun and the HUD.

use draclyn::{
    App, AudioListener2D, Camera, ChildOf, Color, ColorRectBuilder, DirectionalLight3D,
    LabelBuilder, Light3D, Mesh3D, OmniLight3D, Quat, Sphere3D, Transform, UiNode, Vec2, Vec3,
    XrCamera3D, XrOrigin,
};
use draclyn::ecs::prelude::Entity;

use crate::game::components::{GunBarrel, GunRoot, HeadCamera, HudBack, HudLabel};
use crate::game::tuning::*;

/// Spawn the tracked origin and the headset camera under it.
pub fn spawn_xr_rig(app: &mut App) -> (Entity, Entity) {
    let origin = app.world.spawn((XrOrigin::default(), Transform::default())).id();
    let camera = app.world.spawn((
        Camera::default_3d(),
        XrCamera3D,
        HeadCamera,
        // Spatial audio is panned between these ears, which is how the player
        // hears which side of the room a hit landed on.
        AudioListener2D::new(0.18),
        Transform {
            translation: Vec3::new(0.0, EYE_HEIGHT, 0.0),
            rotation: Quat::from_rotation_x(-0.10),
            ..Default::default()
        },
        ChildOf(origin),
    )).id();
    (origin, camera)
}

/// Room lighting. The XR renderers shade from the lights in the scene plus a
/// small ambient term, so a room with no light renders almost black.
///
/// The key light comes back so the loss can drop the room to its floor marking.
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
            // Down and toward the player's end of the room.
            rotation: Quat::from_rotation_x(-1.05) * Quat::from_rotation_y(0.35),
            ..Default::default()
        },
    ))
        .id()
}

/// The lights the impact flashes borrow from. Four is the same budget the
/// impact sounds use, so a wide stream cannot light up the whole room.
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
pub fn spawn_laser_beams(app: &mut App) -> Vec<Entity> {
    (0..LASER_BEAM_POOL)
        .map(|_| {
            app.world
                .spawn((
                    Mesh3D::cuboid(Vec3::ONE, LASER_BEAM_COLOR),
                    Transform {
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                ))
                .id()
        })
        .collect()
}

/// The sealed room: six surfaces, plus the launch-zone marking on the floor.
pub fn spawn_room(app: &mut App) {
    let min = room_min();
    let max = room_max();
    let size = max - min;
    let center = (min + max) * 0.5;
    let t = WALL_T;

    let floor_size = Vec3::new(size.x + 2.0 * t, t, size.z + 2.0 * t);
    let side_x = Vec3::new(t, size.y + 2.0 * t, size.z + 2.0 * t);
    let side_z = Vec3::new(size.x + 2.0 * t, size.y + 2.0 * t, t);

    let shell = [
        (Vec3::new(center.x, min.y - t / 2.0, center.z), floor_size, FLOOR_COLOR),
        (Vec3::new(center.x, max.y + t / 2.0, center.z), floor_size, WALL_COLOR),
        (Vec3::new(min.x - t / 2.0, center.y, center.z), side_x, WALL_COLOR),
        (Vec3::new(max.x + t / 2.0, center.y, center.z), side_x, WALL_COLOR),
        (Vec3::new(center.x, center.y, min.z - t / 2.0), side_z, WALL_COLOR),
        (Vec3::new(center.x, center.y, max.z + t / 2.0), side_z, WALL_COLOR),
    ];
    for (pos, sz, color) in shell {
        app.world.spawn((
            Mesh3D::cuboid(sz, color),
            Transform {
                translation: pos,
                ..Default::default()
            },
        ));
    }

    // The launch zone: a floor plate the player learns to come back to.
    let zone = Vec3::new(crate::sim::tuning::CELL * 4.0, 0.01, crate::sim::tuning::CELL * 4.0);
    app.world.spawn((
        Mesh3D::cuboid(zone, LAUNCH_ZONE_COLOR),
        Transform {
            translation: Vec3::new(0.0, 0.005, 0.0),
            ..Default::default()
        },
    ));
}

/// The gun and its aim line, parented to a root the aim system moves.
pub struct GunParts {
    pub root: Entity,
    pub barrel: Entity,
    pub aim_line: Vec<Entity>,
    pub magazine: Vec<Entity>,
}

/// The physical readout for balls in flight: a row of small markers lying on
/// the launch pad, one per ball still out.
///
/// The design's target is that the player never reads a number: the magazine is
/// balls on the gun, and what is in the air is a row of lights at their feet.
pub fn spawn_flight_marks(app: &mut App) -> Vec<Entity> {
    (0..FLIGHT_MARKS)
        .map(|slot| {
            let offset = (slot as f32 - (FLIGHT_MARKS as f32 - 1.0) * 0.5) * FLIGHT_MARK_SPACING;
            app.world
                .spawn((
                    Mesh3D::sphere_with(
                        Sphere3D {
                            radius: FLIGHT_MARK_RADIUS,
                            height: FLIGHT_MARK_RADIUS * 2.0,
                            radial_segments: 8,
                            rings: 6,
                            ..Default::default()
                        },
                        BALL_COLOR,
                    )
                    .emissive_color(BALL_COLOR),
                    Transform {
                        translation: Vec3::new(
                            offset,
                            FLIGHT_MARK_Y,
                            crate::sim::tuning::LAUNCH_Z + FLIGHT_MARK_Z,
                        ),
                        scale: Vec3::ZERO,
                        ..Default::default()
                    },
                ))
                .id()
        })
        .collect()
}

pub fn spawn_gun(app: &mut App) -> GunParts {
    let root = app
        .world
        .spawn((GunRoot, Transform::default()))
        .id();

    let barrel = app
        .world
        .spawn((
            GunBarrel,
            Mesh3D::cuboid(Vec3::new(0.045, 0.045, BARREL_LEN), GUN_COLOR),
            Transform {
                translation: Vec3::new(0.0, 0.0, -BARREL_LEN * 0.5),
                ..Default::default()
            },
            ChildOf(root),
        ))
        .id();

    app.world.spawn((
        Mesh3D::cuboid(Vec3::new(0.055, 0.13, 0.06), Color::rgb(0.15, 0.15, 0.19)),
        Transform {
            translation: Vec3::new(0.0, -0.08, -0.02),
            ..Default::default()
        },
        ChildOf(barrel),
    ));

    // One segment per run of the line between two surfaces. The line reflects
    // off the room, so it is a chain of short beams rather than a single one;
    // the unused ones are scaled away.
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

    // The magazine, as balls standing on the gun. The player never has to read
    // a number to know how much is left: the rack empties as the stream fires
    // and fills again when the last ball comes home.
    let magazine = (0..MAGAZINE_VISIBLE)
        .map(|slot| {
            let at = magazine_slot(slot as i32);
            app.world
                .spawn((
                    Mesh3D::sphere_with(
                        Sphere3D {
                            radius: MAGAZINE_BALL_RADIUS,
                            height: MAGAZINE_BALL_RADIUS * 2.0,
                            radial_segments: 8,
                            rings: 6,
                            ..Default::default()
                        },
                        BALL_COLOR,
                    ),
                    Transform {
                        translation: at,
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
        magazine,
    }
}

/// Where the ball in a magazine slot stands, in the gun's own space: a rack
/// under and to the side of the barrel, so it reads from the hand.
pub fn magazine_slot(slot: i32) -> Vec3 {
    let column = slot % MAGAZINE_COLUMNS;
    let row = slot / MAGAZINE_COLUMNS;
    Vec3::new(
        MAGAZINE_X,
        MAGAZINE_Y - row as f32 * MAGAZINE_SPACING,
        MAGAZINE_Z + column as f32 * MAGAZINE_SPACING,
    )
}

/// A wide, low panel across the top of the view.
///
/// The engine draws screen-space UI into the headset too, so this one label is
/// what the player reads both in the preview window and in VR.
pub fn spawn_hud(app: &mut App) -> Entity {
    let rect = UiNode::bar(Vec2::new(980.0, 34.0), 150.0);
    let back = ColorRectBuilder::new(Color::rgba(0.02, 0.03, 0.05, 0.55))
        .spawn(&mut app.world, rect, None);
    app.world.entity_mut(back).insert(HudBack);

    let label = LabelBuilder::new("BBVR")
        .font_size(17.0)
        .colored(Color::rgb(0.88, 0.94, 1.0))
        .spawn(&mut app.world, rect, None);
    app.world.entity_mut(label).insert(HudLabel);
    label
}
