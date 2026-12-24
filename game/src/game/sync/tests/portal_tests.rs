use super::*;
use crate::sim::Face;
use draclyn::ecs::prelude::QueryState;
use draclyn::{
    ChildOf, Collider3D, EmissionShape3D, LayerSet, Particles3D, ShaderMaterial3D, Vec2,
};
use project_components::container::SIDE;

/// Sample the glass, one cross-brace and one frame from each prefab face.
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
            assert_eq!(scale, Vec3::ZERO, "and its cross-braces stand aside");
        } else {
            assert!(
                (colour.a - 0.24).abs() < 1e-4,
                "a closed face keeps its dark glass: {colour:?}"
            );
            let scale = world.get::<Transform>(*rib).expect("rib").scale;
            assert_eq!(scale, Vec3::ONE, "and its cross-braces are drawn");
        }
    }
}

fn radius(world: &World, glass: Entity) -> f32 {
    world.get::<ShaderMaterial3D>(glass).unwrap().params[0][0]
}

#[test]
fn a_new_window_opens_while_the_old_one_closes_immediately_and_physics_switches() {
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
            Face::NegX => 0.25,
            _ => 0.0,
        };
        assert!((radius(&world, glass) - corner * fraction).abs() < 1e-6);
    }
    let old_glass = pairs[Face::ALL
        .iter()
        .position(|face| *face == Face::PosX)
        .unwrap()]
    .0;
    assert_eq!(
        world.get::<Mesh3D>(old_glass).unwrap().color.a,
        0.24,
        "the old window is already closed instead of retracting"
    );
    let old_rib = pairs[Face::ALL
        .iter()
        .position(|face| *face == Face::PosX)
        .unwrap()]
    .1;
    assert_eq!(
        world.get::<Transform>(old_rib).unwrap().scale,
        Vec3::ONE,
        "its cross-braces return at once"
    );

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
fn changing_aim_again_snaps_the_open_face_closed_and_restarts_the_new_one() {
    let (mut world, pairs) = world_with_faces();
    let mut game = Sim::new(1);
    game.window = Face::PosX;
    world.insert_resource(Game(game));
    sync_faces(&mut world, 0.0);
    world.resource_mut::<Game>().0.window = Face::NegX;
    sync_faces(&mut world, 0.1);
    let (glass, rib, _) = pairs[1];
    assert!(world.get::<Transform>(rib).unwrap().scale.y > 0.0);
    assert!(radius(&world, glass) > 0.0);

    world.resource_mut::<Game>().0.window = Face::PosX;
    sync_faces(&mut world, 0.05);
    assert_eq!(radius(&world, glass), 0.0);
    assert_eq!(world.get::<Transform>(rib).unwrap().scale, Vec3::ONE);
    assert_eq!(world.get::<Mesh3D>(glass).unwrap().color.a, 0.24);

    let reopened = pairs[0].0;
    let corner = Vec2::splat(0.5).length();
    assert!(
        (radius(&world, reopened) - corner * 0.25).abs() < 1e-6,
        "the newly selected face opens from the centre, not from old progress"
    );
}

fn emitter_count(world: &mut World) -> usize {
    let mut emitters = QueryState::<&Particles3D>::new(world);
    emitters.iter(world).count()
}

#[test]
fn opening_a_window_releases_one_cyan_particle_ring_and_cleans_it_up() {
    let (mut world, pairs) = world_with_faces();
    let mut game = Sim::new(1);
    game.window = Face::PosX;
    world.insert_resource(Game(game));
    sync_faces(&mut world, 0.0);
    assert_eq!(
        emitter_count(&mut world),
        0,
        "a settled window does not keep emitting"
    );

    world.resource_mut::<Game>().0.window = Face::NegX;
    sync_faces(&mut world, 0.05);
    let new_glass = pairs[1].0;
    let portal_speed = radius(&world, new_glass) * SIDE / 0.05;
    let burst_lifetime = {
        let mut emitters = QueryState::<(&Particles3D, &ChildOf, &Transform)>::new(&mut world);
        let mut count = 0;
        let mut slots = 0;
        let mut radial_sum = Vec3::ZERO;
        let mut lifetime: f32 = 0.0;
        for (particles, parent, transform) in emitters.iter(&world) {
            count += 1;
            slots += particles.amount;
            lifetime = lifetime.max(particles.lifetime);
            assert_eq!(parent.0, new_glass, "the burst follows the face it opens");
            assert!(particles.one_shot);
            assert!(particles.local_coords);
            assert_eq!(particles.explosiveness_ratio, 1.0);
            assert_eq!(particles.material.emission_shape, EmissionShape3D::Point);
            assert!(
                (particles.material.initial_velocity_min - portal_speed).abs() < 1e-5,
                "the burst uses the portal ring's radial speed"
            );
            assert_eq!(
                particles.material.initial_velocity_max,
                particles.material.initial_velocity_min
            );
            assert_eq!(particles.material.damping_min, 0.0);
            assert_eq!(particles.material.radial_accel_min, 0.0);
            assert_eq!(particles.material.gravity, Vec3::ZERO);
            assert_eq!(particles.lifetime_randomness, 0.0);
            assert!(particles.material.color.g > particles.material.color.r);
            assert_eq!(particles.material.color_end.map(|color| color.a), Some(0.0));
            let radial = transform.rotation * particles.material.direction;
            assert!((radial.length() - 1.0).abs() < 1e-5);
            assert!(radial.z.abs() < 1e-5, "the lanes lie in the face plane");
            radial_sum += radial;
        }
        assert_eq!(count, 16, "the lanes cover every direction around the face");
        assert_eq!(slots, 32);
        assert!(
            radial_sum.length() < 1e-4,
            "the lanes are spread evenly, not biased toward one side"
        );
        lifetime
    };

    sync_faces(&mut world, 0.05);
    assert_eq!(
        emitter_count(&mut world),
        16,
        "continuing the same opening does not retrigger the burst"
    );

    sync_faces(&mut world, burst_lifetime + 0.1);
    assert_eq!(
        emitter_count(&mut world),
        0,
        "the finished one-shot emitter is removed"
    );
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
