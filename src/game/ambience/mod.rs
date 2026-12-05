//! The player-relative VR room: a star field, circuit floor and floating motes.
//!
//! Everything here is a child of the XR origin instead of the container. The
//! game draws the cube in its own world and moves the origin around it, so this
//! parent keeps the room under the player through every menu and handover. The
//! room also stays outside the run/panel fades and is hidden as one subtree in
//! passthrough AR, where the real room should remain visible.

use std::sync::Arc;

use draclyn::ecs::prelude::{Component, Entity, Resource, World};
use draclyn::{
    App, ChildOf, EmissionShape3D, ParticleProcessMaterial3D, Particles3D, RenderEnvironment,
    RenderGroup, Transform, Vec2, Vec3, Visibility, XrRuntime,
};

use super::tuning::*;

mod circuit;
mod floor;
mod sky;

/// Marks the subtree that owns the VR room.
#[derive(Component)]
pub struct AmbienceRoot;

/// The player-relative room, spawned once for the whole app.
#[derive(Resource, Clone, Copy)]
pub struct Ambience {
    pub root: Entity,
    pub floor: Entity,
    pub motes: Entity,
    pub stars: Entity,
    pub sky_shell: Entity,
}

/// Spawn the room under the player's play-space origin.
pub fn spawn(app: &mut App, origin: Entity) -> Ambience {
    apply_environment(&mut app.world);

    let root = app
        .world
        .spawn((AmbienceRoot, Transform::default(), ChildOf(origin)))
        .id();

    let tile = Arc::new(circuit::texture(CIRCUIT_FLOOR_TEXTURE_PX));
    let floor = app
        .world
        .spawn((
            floor::mesh(tile)
                // The room is scenery, never a depth occluder. Blending keeps
                // the floor out of the depth buffer; its background group also
                // puts it before every transparent item in the game's world.
                .blended()
                .unlit(),
            RenderGroup::world(CIRCUIT_FLOOR_RENDER_ORDER),
            Transform::from_xyz(0.0, CIRCUIT_FLOOR_Y, 0.0),
            ChildOf(root),
        ))
        .id();

    let material = ParticleProcessMaterial3D {
        direction: Vec3::Y,
        spread_deg: 180.0,
        initial_velocity_min: FLOATING_MOTE_VELOCITY_MIN,
        initial_velocity_max: FLOATING_MOTE_VELOCITY_MAX,
        linear_accel_min: 0.006,
        linear_accel_max: 0.022,
        damping_min: 0.015,
        damping_max: 0.04,
        scale_min: 0.55,
        scale_max: 1.25,
        scale_end_factor: 0.30,
        color: FLOATING_MOTE_COLOR,
        color_end: Some(FLOATING_MOTE_END_COLOR),
        emission_shape: EmissionShape3D::Box,
        emission_box_extents: FLOATING_MOTE_AREA,
        emission_shape_offset: Vec3::new(0.0, FLOATING_MOTE_CENTER_Y, 0.0),
        ..Default::default()
    };
    let mut motes = Particles3D::new(FLOATING_MOTE_COUNT)
        .with_lifetime(FLOATING_MOTE_LIFETIME)
        .with_size(Vec2::splat(FLOATING_MOTE_SIZE))
        .with_material(material)
        .with_seed(0x0BB0_5EED)
        .local_coords();
    motes.randomness_ratio = 1.0;
    motes.lifetime_randomness = 0.62;
    let motes = app
        .world
        .spawn((motes, Transform::default(), ChildOf(root)))
        .id();

    let sky_transform = Transform::from_xyz(0.0, STAR_SKY_CENTER_Y, 0.0);
    let sky_shell = app
        .world
        .spawn((
            sky::shell(),
            RenderGroup::world(AMBIENCE_SKY_RENDER_ORDER),
            sky_transform,
            ChildOf(root),
        ))
        .id();
    let stars = app
        .world
        .spawn((
            sky::stars(),
            RenderGroup::world(AMBIENCE_SKY_RENDER_ORDER),
            sky_transform,
            ChildOf(root),
        ))
        .id();

    Ambience {
        root,
        floor,
        motes,
        stars,
        sky_shell,
    }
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

fn apply_environment(world: &mut World) {
    if let Some(mut environment) = world.get_resource_mut::<RenderEnvironment>() {
        environment.sky_top = VR_SKY_TOP;
        environment.sky_horizon = VR_SKY_HORIZON;
        environment.sky_bottom = VR_SKY_BOTTOM;
        environment.energy = VR_AMBIENT_ENERGY;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{Color, Mesh3D};

    fn room_world() -> (World, Ambience, Entity) {
        let mut app = App::new_frame_loop();
        app.world.insert_resource(RenderEnvironment::default());
        let origin = app.world.spawn(Transform::default()).id();
        let room = spawn(&mut app, origin);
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
        assert_eq!(
            world.get::<ChildOf>(room.sky_shell).expect("a parent").0,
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
    fn the_floor_is_fifty_metres_across_in_a_pure_black_room() {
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

        let environment = world
            .get_resource::<RenderEnvironment>()
            .expect("the VR environment");
        assert_eq!(environment.sky_top, Color::BLACK);
        assert_eq!(environment.sky_horizon, Color::BLACK);
        assert_eq!(environment.sky_bottom, Color::BLACK);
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
            .get::<RenderGroup>(room.sky_shell)
            .expect("the sky group");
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
    fn the_vr_sky_has_a_black_shell_and_a_single_star_mesh() {
        let (world, room, _) = room_world();
        let shell = world.get::<Mesh3D>(room.sky_shell).expect("the black sky");
        assert_eq!(shell.color, Color::BLACK);
        assert!(shell.unlit);
        let stars = world.get::<Mesh3D>(room.stars).expect("the star sky");
        assert_eq!(stars.vertices.len(), STAR_COUNT * 4);
        assert_eq!(stars.indices.len(), STAR_COUNT * 6);
    }
}
