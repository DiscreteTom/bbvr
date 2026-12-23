//! The player-relative VR room: a star field, circuit floor and floating motes.
//!
//! Everything here is a child of the XR origin instead of the container. The
//! game draws the cube in its own world and moves the origin around it, so this
//! parent keeps the room under the player through every menu and handover. The
//! room also stays outside the run/panel fades and is hidden as one subtree in
//! passthrough AR, where the real room should remain visible.

use draclyn::ecs::prelude::{Component, Entity, Resource, World};
use draclyn::{App, ChildOf, Transform, Visibility, XrRuntime};

/// Marks the subtree that owns the VR room.
#[derive(Component)]
pub struct AmbienceRoot;

/// The player-relative room, spawned once for the whole app.
#[derive(Resource, Clone, Copy)]
pub struct Ambience {
    pub root: Entity,
}

/// The room and all its authored children follow the XR origin.
pub fn spawn(app: &mut App, origin: Entity) -> Ambience {
    let world = &mut app.world;
    world.get_resource_or_insert_with(project_components::prefab_registry);
    let root = crate::assets::prefabs::room::try_spawn_room(world).unwrap_or_else(|error| {
        log::error!("Cannot load the VR room: {error}");
        world.spawn(Transform::default()).id()
    });
    world
        .entity_mut(root)
        .insert((AmbienceRoot, ChildOf(origin)));
    Ambience { root }
}

/// Keep the room visible in VR and hidden in AR. This never writes a modulate
/// and never touches the room's local transform: it is not part of any fade,
/// and the origin already carries every play-space coordinate change.
pub fn update(world: &mut World) {
    let Some(room) = world.get_resource::<Ambience>().copied() else {
        return;
    };
    let ar = world
        .get_resource::<XrRuntime>()
        .is_some_and(|runtime| runtime.is_ar());
    show(world, room.root, !ar);
}

fn show(world: &mut World, entity: Entity, visible: bool) {
    let shown = !matches!(world.get::<Visibility>(entity), Some(Visibility::Hidden));
    if shown == visible {
        return;
    }
    if visible {
        world.entity_mut(entity).remove::<Visibility>();
    } else {
        world.entity_mut(entity).insert(Visibility::Hidden);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::With;
    use draclyn::RenderEnvironment;
    use draclyn::{Color, EmissionShape3D, Mesh3D, Particles3D, RenderGroup, Vec3};
    use project_components::room::*;

    struct RoomEntities {
        root: Entity,
        floor: Entity,
        stars: Entity,
        motes: Entity,
    }

    fn room_world() -> (World, RoomEntities, Entity) {
        let mut app = App::new_frame_loop();
        let origin = app.world.spawn(Transform::default()).id();
        let root = spawn(&mut app, origin).root;
        let world = &mut app.world;
        let room = RoomEntities {
            root,
            floor: world
                .query_filtered::<Entity, With<CircuitFloor>>()
                .single(world)
                .unwrap(),
            stars: world
                .query_filtered::<Entity, With<StarField>>()
                .single(world)
                .unwrap(),
            motes: world
                .query_filtered::<Entity, With<Motes>>()
                .single(world)
                .unwrap(),
        };
        (app.world, room, origin)
    }

    #[test]
    fn the_room_is_anchored_to_the_play_space_not_the_container() {
        let (world, room, origin) = room_world();
        assert_eq!(world.get::<ChildOf>(room.root).expect("a parent").0, origin);
        assert_eq!(
            world.get::<ChildOf>(room.floor).expect("a parent").0,
            room.root
        );
        assert_eq!(
            world.get::<ChildOf>(room.motes).expect("a parent").0,
            room.root
        );
        assert_eq!(
            world.get::<ChildOf>(room.stars).expect("a parent").0,
            room.root
        );

        let motes = world.get::<Particles3D>(room.motes).expect("the motes");
        assert!(
            motes.local_coords,
            "the motes are simulated relative to the room"
        );
        assert_eq!(motes.amount, FLOATING_MOTE_COUNT);
        assert_eq!(
            motes.material.emission_shape,
            EmissionShape3D::Box,
            "the motes fill the player's space rather than one point"
        );
    }

    #[test]
    fn the_room_is_hidden_only_in_passthrough_and_never_faded() {
        let (mut world, room, _) = room_world();
        show(&mut world, room.root, false);
        assert_eq!(
            world.get::<Visibility>(room.root),
            Some(&Visibility::Hidden)
        );
        assert!(
            world.get::<draclyn::Modulate>(room.root).is_none(),
            "the room is never part of the interface fade"
        );

        show(&mut world, room.root, true);
        assert!(world.get::<Visibility>(room.root).is_none());
        assert!(world.get::<draclyn::Modulate>(room.root).is_none());
    }

    #[test]
    fn the_floor_is_fifty_metres_across() {
        let (world, room, _) = room_world();
        let floor = world.get::<Mesh3D>(room.floor).expect("the floor");
        let width = floor
            .vertices
            .iter()
            .map(|vertex| vertex.position[0])
            .fold((f32::MAX, f32::MIN), |(low, high), x| {
                (low.min(x), high.max(x))
            });
        let depth = floor
            .vertices
            .iter()
            .map(|vertex| vertex.position[2])
            .fold((f32::MAX, f32::MIN), |(low, high), z| {
                (low.min(z), high.max(z))
            });
        assert!((width.1 - width.0 - CIRCUIT_FLOOR_SIZE).abs() < 1e-4);
        assert!((depth.1 - depth.0 - CIRCUIT_FLOOR_SIZE).abs() < 1e-4);
        assert_eq!(CIRCUIT_FLOOR_SIZE, 50.0);
        assert_eq!(
            floor.vertices.len(),
            CIRCUIT_FLOOR_TILES_PER_EDGE * CIRCUIT_FLOOR_TILES_PER_EDGE * 4
        );
        assert_eq!(
            floor.indices.len(),
            CIRCUIT_FLOOR_TILES_PER_EDGE * CIRCUIT_FLOOR_TILES_PER_EDGE * 6
        );
    }

    #[test]
    fn the_room_preserves_the_menu_fill_light_from_before_the_prefab_migration() {
        // The OpenXR background clears to black independently of the lighting
        // that makes the sides and undersides of the title blocks visible.
        let (world, _, _) = room_world();
        let environment = world.resource::<RenderEnvironment>();
        assert_eq!(environment.sky_top, Color::rgb(0.45, 0.62, 0.85));
        assert_eq!(environment.sky_horizon, Color::rgb(0.55, 0.48, 0.42));
        assert_eq!(environment.sky_bottom, Color::rgb(0.30, 0.22, 0.18));
        assert_eq!(environment.energy, 1.0);
    }

    #[test]
    fn the_floor_is_a_non_occluding_backdrop_below_the_world() {
        let (world, room, _) = room_world();
        let floor = world.get::<Mesh3D>(room.floor).expect("the floor");
        assert_eq!(
            floor.alpha_mode,
            draclyn::AlphaMode3D::Blend,
            "a blended floor writes no depth, so it cannot crop seated content"
        );

        let sky = world
            .get::<RenderGroup>(room.stars)
            .expect("the star field's group");
        let floor = world
            .get::<RenderGroup>(room.floor)
            .expect("the floor group");
        assert_eq!(sky.order, AMBIENCE_SKY_RENDER_ORDER);
        assert_eq!(floor.order, CIRCUIT_FLOOR_RENDER_ORDER);
        assert!(
            sky.order < floor.order,
            "the sky backs the floor instead of overpainting it"
        );
        assert!(
            floor.order < RenderGroup::WORLD.order,
            "the floor composes before the game and every transparent world item"
        );
        assert_eq!(
            floor.depth,
            draclyn::RenderGroupDepth::SharedWorld,
            "the backdrop stays in the world's camera and depth composition"
        );
    }

    #[test]
    fn the_floor_repeats_one_square_tile_and_fades_away_from_the_player() {
        let (world, room, _) = room_world();
        let floor = world.get::<Mesh3D>(room.floor).expect("the floor");
        let first = &floor.vertices[..4];
        assert_eq!(
            first.iter().map(|vertex| vertex.uv).collect::<Vec<_>>(),
            vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
            "each cell samples the whole square page, without a wrap-mode dependency"
        );
        assert!(
            floor.vertices.chunks_exact(4).all(|cell| cell
                .iter()
                .map(|vertex| vertex.uv)
                .eq(first.iter().map(|vertex| vertex.uv))),
            "every floor cell is the same tile"
        );

        let nearest = floor
            .vertices
            .iter()
            .map(|vertex| (Vec3::from_array(vertex.position).length(), vertex.color[3]))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("the floor has vertices");
        let farthest = floor
            .vertices
            .iter()
            .map(|vertex| (Vec3::from_array(vertex.position).length(), vertex.color[3]))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .expect("the floor has vertices");
        assert!(nearest.1 > 0.9, "the tile under the player stays legible");
        assert_eq!(farthest.1, 0.0, "the outer floor dissolves into the room");
    }

    #[test]
    fn the_black_clear_color_leaves_one_star_mesh_for_the_vr_sky() {
        let (world, room, _) = room_world();
        let stars = world.get::<Mesh3D>(room.stars).expect("the star sky");
        assert_eq!(stars.vertices.len(), STAR_COUNT * 4);
        assert_eq!(stars.indices.len(), STAR_COUNT * 6);
    }
}
