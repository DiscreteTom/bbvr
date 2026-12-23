use super::*;
use crate::sim::Face;
use draclyn::{Collider3D, LayerSet, ShaderMaterial3D, Vec2};

/// Sample the glass, one rib and one frame from each prefab face.
fn world_with_faces() -> (World, Vec<(Entity, Entity, Entity)>) {
    let mut app = App::new_frame_loop();
    let cube = crate::game::spawn::spawn_cube(&mut app);
    let cage = crate::game::physics::spawn_container(&mut app, Face::PosZ);
    let root = cube.root;
    let pairs = cube
        .faces
        .iter()
        .map(|p| (p.glass, p.ribs[0], p.frame[0]))
        .collect();
    let refs = RigRefs {
        origin: root,
        camera: root,
        gun: root,
        aim_line: Vec::new(),
        barrel: root,
        cube,
        cage,
        light: root,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    };
    app.world.insert_resource(refs);
    (app.world, pairs)
}

#[test]
fn the_window_is_the_face_that_reads_as_open() {
    let (mut world, pairs) = world_with_faces();
    let mut game = Sim::new(1);
    game.window = Face::PosY;
    world.insert_resource(Game(game));

    sync_faces(&mut world, 0.0);

    for (face, (glass, rib, _wall)) in Face::ALL.into_iter().zip(&pairs) {
        let open = face == Face::PosY;
        let colour = world.get::<Mesh3D>(*glass).expect("glass").color;
        if open {
            assert!(
                (colour.a - 0.08).abs() < 1e-4,
                "the window's glass is the clear one: {colour:?}"
            );
            let scale = world.get::<Transform>(*rib).expect("rib").scale;
            assert_eq!(scale, Vec3::ZERO, "and its ribs stand aside");
        } else {
            assert!(
                (colour.a - 0.24).abs() < 1e-4,
                "a closed face keeps its dark glass: {colour:?}"
            );
            let scale = world.get::<Transform>(*rib).expect("rib").scale;
            assert_eq!(scale, Vec3::ONE, "and its ribs are drawn");
        }
    }
}

fn radius(world: &World, glass: Entity) -> f32 {
    world.get::<ShaderMaterial3D>(glass).unwrap().params[0][0]
}

#[test]
fn a_new_window_opens_while_the_old_one_closes_and_physics_switches_immediately() {
    let (mut world, pairs) = world_with_faces();
    let mut game = Sim::new(1);
    game.window = Face::PosX;
    world.insert_resource(Game(game));
    sync_faces(&mut world, 0.0);

    world.resource_mut::<Game>().0.window = Face::NegX;
    sync_faces(&mut world, 0.05);
    let corner = Vec2::splat(0.5).length();
    let walls = world.resource::<RigRefs>().cage.faces;
    for (index, &(glass, _, _)) in pairs.iter().enumerate() {
        let mask = world.get::<Collider3D>(walls[index]).unwrap().mask;
        assert_eq!(mask == LayerSet::NONE, Face::ALL[index] == Face::NegX);
        let fraction = match Face::ALL[index] {
            Face::PosX => 0.75,
            Face::NegX => 0.25,
            _ => 0.0,
        };
        assert!((radius(&world, glass) - corner * fraction).abs() < 1e-6);
    }

    sync_faces(&mut world, 0.15);
    for (face, (glass, rib, _)) in Face::ALL.into_iter().zip(pairs) {
        let open = face == Face::NegX;
        assert_eq!(radius(&world, glass), 0.0, "the glowing rim has cleared");
        assert_eq!(
            world.get::<Mesh3D>(glass).unwrap().color.a,
            if open { 0.08 } else { 0.24 }
        );
        assert_eq!(
            world.get::<Transform>(rib).unwrap().scale,
            if open { Vec3::ZERO } else { Vec3::ONE }
        );
    }
}

#[test]
fn reversing_aim_retraces_the_same_circle_and_rib_cut() {
    let (mut world, pairs) = world_with_faces();
    let mut game = Sim::new(1);
    game.window = Face::PosX;
    world.insert_resource(Game(game));
    sync_faces(&mut world, 0.0);
    world.resource_mut::<Game>().0.window = Face::NegX;
    sync_faces(&mut world, 0.1);
    let (glass, rib, frame) = pairs[1];
    let look = |world: &World| {
        let pose = world.get::<Transform>(rib).unwrap();
        (
            radius(world, glass),
            pose.translation,
            pose.scale,
            world.get::<Mesh3D>(frame).unwrap().color,
        )
    };
    let halfway = look(&world);
    assert!(halfway.2.y > 0.0 && halfway.2.y < 0.5);
    sync_faces(&mut world, 0.05);
    assert!(radius(&world, glass) > halfway.0);
    world.resource_mut::<Game>().0.window = Face::PosX;
    sync_faces(&mut world, 0.05);
    assert_eq!(look(&world), halfway);
    sync_faces(&mut world, 1.0);
    assert_eq!(look(&world).2, Vec3::ONE);
}

/// A ball bouncing off the container is heard but leaves every face looking exactly
/// as it did. The container itself must not flash in the headset.
#[test]
fn a_wall_bounce_does_not_change_the_container_faces() {
    let (mut world, pairs) = world_with_faces();
    world.insert_resource(Game(crate::sim::Sim::new(1)));
    world.insert_resource(crate::game::audio::Sfx::new());
    sync_faces(&mut world, 0.0);
    let look = |world: &World| {
        pairs
            .iter()
            .map(|(glass, rib, frame)| {
                let glass = world.get::<Mesh3D>(*glass).expect("glass");
                let rib = world.get::<Transform>(*rib).expect("rib");
                let frame = world.get::<Mesh3D>(*frame).expect("frame");
                (
                    glass.color,
                    glass.emissive,
                    frame.color,
                    frame.emissive,
                    rib.scale,
                )
            })
            .collect::<Vec<_>>()
    };
    let before = look(&world);

    handle_events(
        &mut world,
        &[crate::game::touches::WallHit {
            at: Vec3::new(0.12, -0.08, 0.4),
        }],
    );
    sync_faces(&mut world, 0.1);

    assert_eq!(
        look(&world),
        before,
        "a wall bounce changes no glass, frame or rib"
    );
}
