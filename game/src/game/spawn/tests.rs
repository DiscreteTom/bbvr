use super::*;
use crate::game::components::CubePose;
use crate::sim::face::Face;
use draclyn::ecs::prelude::QueryState;

/// The world pose of an entity, composed down from the root the way the
/// renderer reads it.
fn world_transform(world: &draclyn::ecs::prelude::World, entity: Entity) -> Transform {
    let mut placed = *world.get::<Transform>(entity).expect("a placed entity");
    let mut current = entity;
    while let Some(parent) = world.get::<ChildOf>(current).map(|child| child.0) {
        let above = *world.get::<Transform>(parent).expect("a placed parent");
        placed = Transform {
            translation: above.translation + above.rotation * (above.scale * placed.translation),
            rotation: above.rotation * placed.rotation,
            scale: above.scale * placed.scale,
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
    let half_length = -app.world.get::<GunBarrel>(gun.barrel).unwrap().tip_z;
    let tip = barrel.translation.z - half_length;
    assert!(
        tip.abs() < 1e-6,
        "the barrel's tip sits on the muzzle, where the ball leaves: {tip}"
    );
    let breech = barrel.translation.z + half_length;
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
    let barrel = spawn_gun_model(&mut app.world, root, GunType::Draclyn, false).barrel;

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

#[test]
fn shell_planes_match_the_simulation_faces_and_grid() {
    use project_components::container::{NORMALS, SIDE};
    assert!((SIDE - crate::sim::tuning::CUBE_SIDE).abs() < 1e-6);
    let mut app = App::new_frame_loop();
    let cube = spawn_cube(&mut app);
    for ((normal, parts), face) in NORMALS.into_iter().zip(cube.faces).zip(Face::ALL) {
        assert_eq!(normal, face.normal());
        let glass = world_transform(&app.world, parts.glass);
        assert!(
            (glass.translation - face.normal() * crate::sim::tuning::CUBE_HALF).length() < 1e-6
        );
        assert!((glass.rotation * Vec3::Z - normal).length() < 1e-6);
    }
}

#[test]
fn each_grip_intersects_its_barrel_and_spans_the_controller() {
    let mut app = App::new_frame_loop();
    let parent = app.world.spawn(Transform::default()).id();
    let gun = spawn_gun(&mut app, parent);
    for model in gun.styles {
        let grip = app
            .world
            .query::<(&ChildOf, &draclyn::prefab::PrefabId, Entity)>()
            .iter(&app.world)
            .find(|(p, id, _)| p.0 == model.barrel && id.0 == "grip")
            .unwrap()
            .2;
        let bounds = |entity| {
            let mesh = app.world.get::<Mesh3D>(entity).unwrap();
            let pose = world_transform(&app.world, entity);
            mesh.vertices
                .iter()
                .map(|v| pose.translation + pose.rotation * (pose.scale * Vec3::from(v.position)))
                .fold(
                    (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
                    |(min, max), v| (min.min(v), max.max(v)),
                )
        };
        let (low, high) = bounds(grip);
        let (front, back) = bounds(model.barrel);
        assert!(low.cmplt(back).all() && high.cmpgt(front).all());
        assert!((low.z..=high.z).contains(&MUZZLE_OFFSET));
    }
}
