//! What a wall bounce looks like: the struck face lights, the impact point
//! pulses, and the other faces and the window stay as they were.

use draclyn::ecs::prelude::{Entity, World};
use draclyn::{Mesh3D, Transform, Vec2, Vec3};

use super::*;
use crate::game::components::{CubePose, Game, RigRefs, Views};
use crate::game::effects::Effects;
use crate::game::physics::RoomCage;
use crate::game::spawn::{CubeParts, FaceParts};
use crate::game::tuning::{
    CAGE_GLASS_ALPHA, CAGE_GLASS_COLOR, CUBE_FRAME_COLOR, IMPACT_FLASH_COLOR, IMPACT_FLASH_SIZE,
    WINDOW_GLASS_ALPHA, WINDOW_GLASS_COLOR,
};
use crate::sim::tuning::CUBE_HALF;
use crate::sim::Sim;

fn world_with_faces(window: Face) -> (World, [FaceParts; 6]) {
    let mut world = World::new();
    let root = world.spawn(Transform::default()).id();
    let faces: [FaceParts; 6] = std::array::from_fn(|_| {
        let glass = world
            .spawn((
                Mesh3D::quad(Vec2::ONE, CAGE_GLASS_COLOR).blended(),
                Transform::default(),
                draclyn::ChildOf(root),
            ))
            .id();
        let frame = world
            .spawn((
                Mesh3D::cuboid(Vec3::ONE, CUBE_FRAME_COLOR),
                Transform::default(),
                draclyn::ChildOf(root),
            ))
            .id();
        let rib = world
            .spawn((
                Mesh3D::cuboid(Vec3::ONE, CUBE_FRAME_COLOR),
                Transform::default(),
                draclyn::ChildOf(root),
            ))
            .id();
        FaceParts {
            glass,
            frame: vec![frame],
            ribs: vec![rib],
        }
    });
    if let Some(mut glass) = world.get_mut::<Mesh3D>(faces[slot(window)].glass) {
        glass.color = WINDOW_GLASS_COLOR;
    }
    let mut sim = Sim::new(1);
    sim.window = window;
    world.insert_resource(Game(sim));
    world.insert_resource(Effects::default());
    world.insert_resource(WallFlashes::default());
    world.insert_resource(Views::default());
    world.insert_resource(CubePose::default());
    world.insert_resource(RigRefs {
        origin: root,
        camera: root,
        gun: root,
        aim_line: Vec::new(),
        barrel: root,
        cube: CubeParts {
            root,
            faces: faces.clone(),
        },
        cage: RoomCage { faces: [root; 6] },
        light: root,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    });
    (world, faces)
}

/// Find a face's position in [`Face::ALL`], which is the order the view stores
/// its face parts in.
fn slot(face: Face) -> usize {
    Face::ALL
        .iter()
        .position(|known| *known == face)
        .expect("every face has a slot")
}

/// Attach the same impact-marker pool a built game uses, and return the first
/// marker so its position can be checked.
fn give_marker_pool(world: &mut World) -> Entity {
    let root = world
        .get_resource::<RigRefs>()
        .expect("the test room")
        .cube
        .root;
    let marker = world
        .spawn((
            Mesh3D::cube(IMPACT_FLASH_SIZE, IMPACT_FLASH_COLOR).blended(),
            Transform {
                scale: Vec3::ZERO,
                ..Default::default()
            },
            draclyn::ChildOf(root),
        ))
        .id();
    world.resource_mut::<RigRefs>().impact_flashes = vec![marker];
    marker
}

#[test]
fn a_closed_wall_flashes_where_it_was_struck_and_then_returns_to_normal() {
    let (mut world, faces) = world_with_faces(Face::NegX);
    let marker = give_marker_pool(&mut world);
    let struck = Face::PosZ;
    let hit = WallHit {
        face: struck,
        at: Vec3::new(0.12, -0.08, CUBE_HALF - 0.021),
    };

    on_hits(&mut world, &[hit]);
    paint(&mut world);

    let parts = &faces[slot(struck)];
    let glass = world.get::<Mesh3D>(parts.glass).expect("glass");
    assert!(
        (glass.color.a - WALL_IMPACT_GLASS_ALPHA).abs() < 1e-5,
        "the struck wall turns bright: {:?}",
        glass.color
    );
    let frame = world.get::<Mesh3D>(parts.frame[0]).expect("frame");
    assert!(
        (frame.emissive.r - WALL_IMPACT_COLOR.r * WALL_IMPACT_FRAME_GLOW).abs() < 1e-5,
        "its frame glows at the reduced peak: {:?}",
        frame.emissive
    );
    assert!(
        frame.emissive.r < 0.5,
        "the wall read does not become a bright glare: {:?}",
        frame.emissive
    );
    let rib = world.get::<Mesh3D>(parts.ribs[0]).expect("rib");
    assert!(
        (rib.emissive.r - WALL_IMPACT_COLOR.r * WALL_IMPACT_RIB_GLOW).abs() < 1e-5,
        "the ribs stay dimmer than the frame: {:?}",
        rib.emissive
    );
    assert!(
        glass.color.b > glass.color.r,
        "the flash keeps the glass's cool blue tint: {:?}",
        glass.color
    );

    let pooled = *world.get::<Transform>(marker).expect("the impact marker");
    assert_eq!(
        pooled.translation,
        Vec3::ZERO,
        "a wall hit uses only the face and leaves the shared impact marker away"
    );
    assert_eq!(pooled.scale, Vec3::ZERO, "no separate wall impact marker");

    for (index, face) in Face::ALL.into_iter().enumerate() {
        if face == struck {
            continue;
        }
        let other = world.get::<Mesh3D>(faces[index].glass).expect("glass");
        let expected = if face == Face::NegX {
            WINDOW_GLASS_ALPHA
        } else {
            CAGE_GLASS_ALPHA
        };
        assert!(
            (other.color.a - expected).abs() < 1e-5,
            "{face:?} is not part of this impact: {:?}",
            other.color
        );
    }

    update(&mut world, IMPACT_FLASH_SECS);
    paint(&mut world);
    let glass = world.get::<Mesh3D>(parts.glass).expect("glass");
    assert!(
        (glass.color.a - CAGE_GLASS_ALPHA).abs() < 1e-5,
        "the glass returns to its dark tint: {:?}",
        glass.color
    );
    let frame = world.get::<Mesh3D>(parts.frame[0]).expect("frame");
    assert_eq!(
        (frame.emissive.r, frame.emissive.g, frame.emissive.b),
        (0.0, 0.0, 0.0),
        "and the glow goes out"
    );
}

#[test]
fn a_stale_contact_does_not_light_the_window() {
    let (mut world, faces) = world_with_faces(Face::PosX);
    let marker = give_marker_pool(&mut world);
    let hit = WallHit {
        face: Face::PosX,
        at: Vec3::new(CUBE_HALF - 0.021, 0.0, 0.0),
    };

    on_hits(&mut world, &[hit]);
    paint(&mut world);

    let glass = world
        .get::<Mesh3D>(faces[slot(Face::PosX)].glass)
        .expect("glass");
    assert!(
        (glass.color.a - WINDOW_GLASS_ALPHA).abs() < 1e-5,
        "the transparent face stays transparent: {:?}",
        glass.color
    );
    let marker = *world.get::<Transform>(marker).expect("the impact marker");
    assert_eq!(
        marker.scale,
        Vec3::ZERO,
        "and a stale window contact makes no impact flash"
    );
}
