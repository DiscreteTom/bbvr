//! What the frame draws — the aim line's shape and dressing, and which face of
//! the cube reads as the window — and what it does with the frame's own
//! moments, the end of a round included.

use super::*;
use crate::game::components::Views;
use crate::game::spawn::{CubeParts, FaceParts};
use crate::game::{flow, meta::Meta, summary};
use crate::sim::{Block, Device, Entry, Sim};
use draclyn::ecs::prelude::Entity;
use draclyn::ecs::schedule::Schedule;
use draclyn::{
    propagate_visibility, App, Camera, Children, Fs, InheritedVisibility, Time, UiEvents,
    UiPointers, Vec2,
};

mod laser_tests;

fn gun_at(origin: Vec3) -> Transform {
    Transform {
        translation: origin,
        ..Default::default()
    }
}

#[test]
fn a_line_that_hits_something_is_one_segment() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [Vec3::new(0.0, 1.6, -0.4), Vec3::new(0.0, 1.6, -5.0)];

    let segments = aim_segments(&path, &root, AIM_LINE_START, false);

    assert!(segments[0].is_some(), "the run to the block is drawn");
    assert!(
        segments[1..].iter().all(|segment| segment.is_none()),
        "a line that never bends has nothing to draw past the first run"
    );
}

/// The menu laser has no start gap: its first beam begins exactly on the drawn
/// barrel tip, rather than eight centimetres along the ray as a run's line does.
#[test]
fn a_line_with_no_start_gap_begins_at_the_muzzle() {
    let root = gun_at(Vec3::ZERO);
    let path = [Vec3::ZERO, Vec3::NEG_Z * 3.0];

    let (midpoint, rotation, length) = aim_segments(&path, &root, 0.0, false)[0].expect("one beam");
    let start = midpoint + rotation * Vec3::Z * length * 0.5;

    assert!(
        start.length() < 1e-5,
        "the beam starts on the muzzle, not {start:?}"
    );
}

fn empty_cube(entity: Entity) -> CubeParts {
    CubeParts {
        root: entity,
        faces: std::array::from_fn(|_| FaceParts {
            glass: entity,
            frame: Vec::new(),
            ribs: Vec::new(),
        }),
    }
}

/// A world with one entity standing in for every part of the view the aim line
/// needs, so the line can be drawn without a renderer.
fn world_with_one_segment() -> (World, Entity, RigRefs) {
    let mut world = World::new();
    let segment = world
        .spawn((
            Mesh3D::cuboid(
                Vec3::new(AIM_LINE_RADIUS, AIM_LINE_RADIUS, 1.0),
                AIM_LINE_COLOR,
            ),
            Transform::default(),
        ))
        .id();
    let refs = RigRefs {
        origin: segment,
        camera: segment,
        gun: segment,
        aim_line: vec![segment],
        barrel: segment,
        cube: empty_cube(segment),
        cage: crate::game::physics::ContainerCage {
            faces: [segment; 6],
        },
        light: segment,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    };
    (world, segment, refs)
}

#[test]
fn the_line_is_drawn_at_its_own_thickness_and_colour() {
    let (mut world, segment, refs) = world_with_one_segment();
    let root = gun_at(Vec3::ZERO);
    let path = [Vec3::new(0.0, 0.0, -0.4), Vec3::new(0.0, 0.0, -5.0)];

    draw_aim_line(
        &mut world,
        &refs,
        &root,
        &path,
        AIM_LINE_START,
        false,
        false,
    );

    let transform = world.get::<Transform>(segment).expect("the segment");
    assert_eq!(
        (transform.scale.x, transform.scale.y),
        (1.0, 1.0),
        "the beam is as thick as its own mesh"
    );
    assert!(
        transform.scale.z > 0.0,
        "and as long as the run between its ends: {:?}",
        transform.scale
    );
    let colour = world.get::<Mesh3D>(segment).expect("the mesh").color;
    assert_eq!(colour, AIM_LINE_COLOR, "and it keeps the line's own blue");
}

/// The aim line is the player's read on the trigger as well as on the shot: it
/// wears the container's own red while the shot would be refused.
#[test]
fn a_refused_shot_draws_the_line_red() {
    let (mut world, segment, refs) = world_with_one_segment();
    let root = gun_at(Vec3::ZERO);
    let path = [Vec3::new(0.0, 0.0, -0.4), Vec3::new(0.0, 0.0, -5.0)];
    let colour_of = |world: &World| world.get::<Mesh3D>(segment).expect("the mesh").color;

    draw_aim_line(
        &mut world,
        &refs,
        &root,
        &path,
        AIM_LINE_START,
        false,
        false,
    );
    let colour = colour_of(&world);
    assert!(
        colour.b > colour.r,
        "a shot into the container keeps the line's own blue: {colour:?}"
    );

    draw_aim_line(&mut world, &refs, &root, &path, AIM_LINE_START, false, true);
    let colour = colour_of(&world);
    assert!(colour.r > colour.b, "a refused shot reads red: {colour:?}");
    assert_eq!(
        colour, AIM_LINE_REFUSED_COLOR,
        "and it is the container's own red: {colour:?}"
    );
}

#[test]
fn every_bend_in_the_line_gets_its_own_beam() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [
        Vec3::new(0.0, 1.6, -0.4),
        Vec3::new(-1.8, 1.6, -0.4),
        Vec3::new(1.8, 1.6, -0.4),
    ];

    let segments = aim_segments(&path, &root, AIM_LINE_START, false);

    let drawn: Vec<usize> = segments
        .iter()
        .enumerate()
        .filter(|(_, segment)| segment.is_some())
        .map(|(slot, _)| slot)
        .collect();
    assert_eq!(drawn, vec![0, 1], "one beam per run of the reflected line");
    let (midpoint, _, length) = segments[0].expect("the first run is drawn");
    assert!(
        (midpoint.x + 1.8 * 0.5).abs() > 1e-3,
        "the first run stops at the wall, not at the middle of it: {midpoint:?}"
    );
    assert!((length - (1.8 - AIM_LINE_START)).abs() < 1e-3, "{length}");
}

#[test]
fn the_drawn_line_starts_where_the_design_says_it_does() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [Vec3::new(0.0, 1.6, 0.0), Vec3::new(0.0, 1.6, -4.0)];

    let segments = aim_segments(&path, &root, AIM_LINE_START, false);

    let (midpoint, _, length) = segments[0].expect("something is drawn");
    let near = midpoint - Vec3::NEG_Z * (length * 0.5);
    let far = midpoint + Vec3::NEG_Z * (length * 0.5);
    assert!(
        (near.z + AIM_LINE_START).abs() < 1e-3,
        "the line starts {AIM_LINE_START} m in front of the muzzle, at {near:?}"
    );
    assert!((far.z + 4.0).abs() < 1e-3, "and runs to what it hit");
}

#[test]
fn the_line_is_hidden_once_the_trigger_is_pulled() {
    let root = gun_at(Vec3::new(0.0, 1.6, 0.0));
    let path = [Vec3::new(0.0, 1.6, -0.4), Vec3::new(0.0, 1.6, -5.0)];

    let segments = aim_segments(&path, &root, AIM_LINE_START, true);

    assert!(segments.iter().all(|segment| segment.is_none()));
}

/// Build six faces of one glass, one rib and one frame each, so the face look
/// can be checked without a renderer.
fn world_with_faces() -> (World, Vec<(Entity, Entity, Entity)>) {
    let mut world = World::new();
    let mut pairs = Vec::new();
    let mut parts = Vec::new();
    for _ in 0..6 {
        let glass = world
            .spawn((Mesh3D::quad(Vec2::ONE, draclyn::Color::rgb(0., 0., 0.)).blended(),))
            .id();
        let rib = world.spawn((Transform::default(),)).id();
        let frame = world
            .spawn((
                Mesh3D::cuboid(Vec3::ONE, draclyn::Color::rgb(0.31, 0.67, 0.88)),
                Transform::default(),
            ))
            .id();
        pairs.push((glass, rib, frame));
        parts.push(FaceParts {
            glass,
            frame: vec![frame],
            ribs: vec![rib],
        });
    }
    let root = world.spawn(Transform::default()).id();
    let refs = RigRefs {
        origin: root,
        camera: root,
        gun: root,
        aim_line: Vec::new(),
        barrel: root,
        cube: CubeParts {
            root,
            faces: parts.try_into().expect("six faces"),
        },
        cage: crate::game::physics::ContainerCage { faces: [root; 6] },
        light: root,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    };
    world.insert_resource(refs);
    (world, pairs)
}

#[test]
fn the_window_is_the_face_that_reads_as_open() {
    let (mut world, pairs) = world_with_faces();
    let mut game = crate::sim::Sim::new(1);
    game.window = crate::sim::Face::PosY;
    world.insert_resource(Game(game));

    sync_faces(&mut world);

    let window_index = crate::sim::Face::ALL
        .iter()
        .position(|face| *face == crate::sim::Face::PosY)
        .expect("the face is in the list");
    for (index, (glass, rib, _wall)) in pairs.iter().enumerate() {
        let open = index == window_index;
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

/// A ball bouncing off the container is heard but leaves every face looking exactly
/// as it did. The container itself must not flash in the headset.
#[test]
fn a_wall_bounce_does_not_change_the_container_faces() {
    let (mut world, pairs) = world_with_faces();
    world.insert_resource(Game(crate::sim::Sim::new(1)));
    world.insert_resource(crate::game::audio::Sfx::new());
    sync_faces(&mut world);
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
    sync_faces(&mut world);

    assert_eq!(
        look(&world),
        before,
        "a wall bounce changes no glass, frame or rib"
    );
}

/// Whether the view is drawing this entity.
fn shown(world: &World, entity: Entity) -> bool {
    !matches!(
        world.get::<draclyn::Visibility>(entity),
        Some(draclyn::Visibility::Hidden)
    )
}

/// The reward a pickup sends home is one of the player's own things, like the
/// gun and the balls. It has to step aside with them when a panel is the
/// interface, or it hangs in front of the menu.
#[test]
fn a_flying_reward_steps_aside_with_the_container() {
    let mut world = crate::game::effects::test_support::world_with(1);
    let dummy = world
        .spawn((
            Mesh3D::cube(0.1, draclyn::Color::rgb(0.31, 0.67, 0.88)),
            Transform::default(),
        ))
        .id();
    world.insert_resource(RigRefs {
        origin: dummy,
        camera: dummy,
        gun: dummy,
        aim_line: Vec::new(),
        barrel: dummy,
        cube: empty_cube(dummy),
        cage: crate::game::physics::ContainerCage { faces: [dummy; 6] },
        light: dummy,
        impact_flashes: Vec::new(),
        laser_beams: Vec::new(),
    });
    crate::game::flight::start(&mut world, (4, 4, 4));
    let reward = world
        .resource::<crate::game::flight::Flights>()
        .entities()
        .first()
        .copied()
        .expect("a reward on its way home");

    world.insert_resource(crate::game::flow::Run::Playing);
    step_aside(&mut world);
    assert!(
        shown(&world, reward),
        "a reward flies in the open while the run is played"
    );

    world.insert_resource(crate::game::flow::Run::Title);
    step_aside(&mut world);
    assert!(
        !shown(&world, reward),
        "and steps aside when the title's menu is the interface"
    );
}

/// The circuit room is the player's, not the run's. It stays drawn while the
/// container, balls and run panels step aside for a menu, and it never wears
/// the interface fade.
#[test]
fn the_player_relative_room_never_steps_aside_with_the_run() {
    let mut app = App::new_frame_loop();
    crate::game::build_game(&mut app);
    let room = app.world.resource::<crate::game::ambience::Ambience>().root;
    let origin = app.world.resource::<RigRefs>().origin;
    assert_eq!(
        app.world.get::<draclyn::ChildOf>(room).expect("a parent").0,
        origin,
        "the room rides the play-space origin"
    );

    for phase in [
        crate::game::flow::Run::Title,
        crate::game::flow::Run::Paused,
        crate::game::flow::Run::Over,
    ] {
        *app.world.resource_mut::<crate::game::flow::Run>() = phase;
        step_aside(&mut app.world);
        assert!(shown(&app.world, room), "{phase:?}: the room stays visible");
        assert!(
            app.world.get::<draclyn::Modulate>(room).is_none(),
            "{phase:?}: the room stays outside the interface fade"
        );
    }
}

/// Pausing leaves the pause menu as the interface. The held run is not lost:
/// its container, field, balls, and the information and control panels attached
/// to the container step aside, and all return when the run resumes.
#[test]
fn pausing_hides_the_container_and_its_panels_until_the_run_resumes() {
    let mut app = App::new_frame_loop();
    crate::game::build_game(&mut app);
    flow::set(&mut app.world, flow::Run::Playing);
    app.world
        .insert_resource(crate::game::fade::Fade::settled(&app.world));

    flow::set(&mut app.world, flow::Run::Paused);
    crate::game::pause::update(&mut app.world);
    for _ in 0..4 {
        crate::game::fade::update(&mut app.world, crate::game::tuning::FADE_SECS);
    }
    step_aside(&mut app.world);

    let mut propagate = Schedule::default();
    propagate.add_systems(propagate_visibility);
    propagate.run(&mut app.world);

    let refs = app.world.resource::<RigRefs>().clone();
    let panels = *app
        .world
        .resource::<crate::game::container_score::ContainerScore>();
    let pause_root = app
        .world
        .resource::<crate::game::pause::Pause>()
        .root()
        .expect("the pause menu is up");
    assert!(
        !drawn(&app.world, refs.cube.root),
        "the container is hidden"
    );
    assert!(
        !drawn(&app.world, panels.hud_root),
        "the run panel above the container is hidden"
    );
    assert!(
        !drawn(&app.world, panels.prompt_root),
        "the operation panel below the container is hidden"
    );
    assert!(
        drawn(&app.world, pause_root),
        "the pause menu stays visible"
    );

    assert!(flow::resume(&mut app.world), "the held run can resume");
    crate::game::pause::update(&mut app.world);
    for _ in 0..4 {
        crate::game::fade::update(&mut app.world, crate::game::tuning::FADE_SECS);
    }
    step_aside(&mut app.world);
    propagate.run(&mut app.world);

    assert!(drawn(&app.world, refs.cube.root), "the container returns");
    assert!(
        drawn(&app.world, panels.hud_root),
        "the run panel returns above the container"
    );
    assert!(
        drawn(&app.world, panels.prompt_root),
        "the operation panel returns below the container"
    );
}

#[test]
fn the_gun_stays_drawn_in_every_phase() {
    let mut app = App::new_frame_loop();
    crate::game::build_game(&mut app);
    let mut propagate = Schedule::default();
    propagate.add_systems(propagate_visibility);

    for phase in [
        flow::Run::Title,
        flow::Run::Briefing,
        flow::Run::Playing,
        flow::Run::Paused,
        flow::Run::Failing,
        flow::Run::Over,
    ] {
        flow::set(&mut app.world, phase);
        app.world
            .insert_resource(crate::game::fade::Fade::settled(&app.world));
        step_aside(&mut app.world);
        propagate.run(&mut app.world);

        let gun = app.world.resource::<RigRefs>().gun;
        assert!(
            drawn(&app.world, gun),
            "the gun model stays visible in {phase:?}"
        );
    }
}

/// A round ends with every ball back in the gun, every block-hit score cube on the
/// run panel, and the container's next batch just landed — the one moment in a run
/// the container stands still — so that is where the run is written down, and a
/// session that ends here still has a run to continue.
#[test]
fn a_round_that_ends_writes_the_run_down() {
    let mut world = World::new();
    let mut sim = Sim::new(4);
    sim.round = 3;
    sim.score = 900;
    sim.magazine = 2;
    world.insert_resource(Game(sim));
    world.insert_resource(Meta::default());

    round_ended(&mut world, 2);

    let saved = world
        .resource::<Meta>()
        .run(crate::sim::GameMode::Arcade)
        .cloned()
        .expect("the round wrote the run down");
    assert_eq!(
        saved,
        world.resource::<Game>().0.save(),
        "the save is the run that is on the table"
    );
    assert_eq!(saved.round, 3, "the round about to be played");
    assert_eq!(saved.score, 900);
    assert_eq!(
        saved.magazine, 2,
        "with the balls the round left in the gun"
    );
}

#[test]
fn reaching_endless_round_fifty_unlocks_the_dart_during_the_run() {
    let mut world = World::new();
    let mut sim = Sim::new(4);
    sim.mode = crate::sim::GameMode::Endless;
    sim.round = crate::sim::profile::DART_ENDLESS_ROUNDS;
    world.insert_resource(Game(sim));
    world.insert_resource(Meta::default());

    round_ended(&mut world, crate::sim::profile::DART_ENDLESS_ROUNDS - 1);

    let profile = &world.resource::<Meta>().profile;
    assert_eq!(
        profile.best_endless_round,
        crate::sim::profile::DART_ENDLESS_ROUNDS
    );
    assert!(
        profile.ball_unlocked(crate::sim::BallType::Dart),
        "the milestone is banked before the run finishes"
    );
}

#[test]
fn arcade_round_fifty_does_not_unlock_the_dart() {
    let mut world = World::new();
    let mut sim = Sim::new(4);
    sim.mode = crate::sim::GameMode::Arcade;
    sim.round = crate::sim::profile::DART_ENDLESS_ROUNDS;
    world.insert_resource(Game(sim));
    world.insert_resource(Meta::default());

    round_ended(&mut world, crate::sim::profile::DART_ENDLESS_ROUNDS - 1);

    let profile = &world.resource::<Meta>().profile;
    assert_eq!(
        profile.best_arcade_round,
        crate::sim::profile::DART_ENDLESS_ROUNDS
    );
    assert!(
        !profile.ball_unlocked(crate::sim::BallType::Dart),
        "only endless progress counts toward the dart"
    );
}

/// The one round that is not written down is the round whose scatter filled the
/// container. It starts the failure beat with shooting disabled and the final
/// board still visible; only after that hold does the summary open and the save
/// go away.
#[test]
fn the_round_that_fills_the_container_starts_the_failure_sequence() {
    let mut world = World::new();
    world.init_resource::<Time>();
    world.spawn((Camera::default_3d(), Transform::default()));
    world.insert_resource(summary::Summary::default());
    world.insert_resource(Meta::default());
    world.insert_resource(UiEvents::default());
    world.insert_resource(UiPointers::default());
    world.insert_resource(flow::Run::Playing);
    let mut sim = Sim::new(8);
    sim.state = State::Lost;
    sim.score = 2400;
    world.insert_resource(Game(sim));

    round_ended(&mut world, 8);

    assert_eq!(
        flow::get(&world),
        flow::Run::Failing,
        "the final board is held for the failure sound"
    );
    assert!(!flow::playing(&world), "the player can no longer fire");
    assert!(
        !world.resource::<summary::Summary>().is_open(),
        "the summary waits for the failure beat"
    );

    crate::game::loss::update(&mut world, crate::game::tuning::LOSS_HOLD_SECS * 0.5);
    assert_eq!(flow::get(&world), flow::Run::Failing);

    crate::game::loss::update(&mut world, crate::game::tuning::LOSS_HOLD_SECS);
    assert_eq!(
        flow::get(&world),
        flow::Run::AwaitingSummary,
        "the failed board clears before the summary is built"
    );
    assert!(
        !world.resource::<summary::Summary>().is_open(),
        "the summary waits for the container fade"
    );
    assert_eq!(flow::get(&world), flow::Run::AwaitingSummary);
}

/// The container a run is picked back up in draws what the save brought back with it.
///
/// The frame that continues a run is also the frame the container it was saved with
/// is built into the scene — and the container is still off screen while that
/// happens, because the interface has been standing in front of it since the
/// title screen. The engine resolves a hidden subtree's visibility once, when
/// it is hidden, and holds the answer on every node: a cell added to the container
/// while it is away is resolved against the answer the container was wearing then,
/// and the resolve that follows the container coming back cannot correct it in time.
/// So the container came back with everything it was rebuilt with invisible: the
/// blocks, and every device — the round's `+1` ball, the lasers and the
/// scramblers, each with the marker it wears.
///
/// The devices are the ones this is caught on, and the ones the player is
/// looking for: a block is drawn by the field's own mesh, which was there
/// before the container stepped aside, while a device brings its own mesh and its
/// marker into the container with it.
#[test]
fn the_container_a_run_is_picked_back_up_in_draws_the_devices_in_it() {
    let base = std::env::temp_dir().join("bbvr-resume-visibility");
    std::fs::remove_dir_all(&base).ok();
    let fs = Fs {
        public: base.join("public"),
        user: base.join("user"),
        web_public_url: None,
    };
    let block_at = (4, 4, 4);
    let pickup_at = (5, 4, 4);
    let laser_at = (2, 3, 4);
    let scrambler_at = (7, 7, 7);

    // The session that leaves the run behind: a container with a block in it and
    // one of every device the rounds scatter.
    let mut app = App::new_frame_loop();
    app.world.insert_resource(fs.clone());
    crate::game::build_game(&mut app);
    let mut sim = Sim::new(7);
    sim.round = 3;
    sim.score = 224;
    sim.magazine = 2;
    sim.field.clear();
    sim.field.set(
        block_at.0,
        block_at.1,
        block_at.2,
        Entry::Block(Block { hp: 3 }),
    );
    sim.field.set(
        pickup_at.0,
        pickup_at.1,
        pickup_at.2,
        Entry::Device(Device::BallPickup),
    );
    sim.field.set(
        laser_at.0,
        laser_at.1,
        laser_at.2,
        Entry::Device(Device::Laser {
            axes: crate::sim::devices::AXIS_X | crate::sim::devices::AXIS_Z,
            triggered: false,
        }),
    );
    sim.field.set(
        scrambler_at.0,
        scrambler_at.1,
        scrambler_at.2,
        Entry::Device(Device::scrambler()),
    );
    app.world.insert_resource(Game(sim));
    flow::save_the_run(&mut app.world);

    // The session that opens on it. The title screen is the interface, so the
    // container has stepped aside, and the engine has resolved it hidden.
    let mut app = App::new_frame_loop();
    app.world.insert_resource(fs);
    crate::game::build_game(&mut app);
    let mut propagate = Schedule::default();
    propagate.add_systems(propagate_visibility);
    step_aside(&mut app.world);
    propagate.run(&mut app.world);
    let container = app.world.resource::<RigRefs>().cube.root;
    assert!(
        InheritedVisibility::hidden(app.world.get::<InheritedVisibility>(container)),
        "the title screen has the container off screen"
    );

    // The player presses *continue*: the run is rebuilt, and the container it is
    // built with is drawn once the fade has finished (see [`crate::game::fade`])
    // — and the container is rebuilt while the menu is still the thing on screen, so
    // every device's mesh is in it before it is shown.
    assert!(
        flow::resume(&mut app.world),
        "the save is there to continue"
    );
    // One fade takes the menu out of the frame and the next brings the run in,
    // so the frame is walked on until the run is the thing being drawn.
    let whole_fade = crate::game::tuning::FADE_SECS;
    while crate::game::fade::run_alpha(&app.world) <= 0.0 {
        crate::game::fade::update(&mut app.world, whole_fade);
    }
    crate::game::field::sync(&mut app.world);
    step_aside(&mut app.world);
    propagate.run(&mut app.world);

    // Every device the save brought back is drawn, and so is the drawing it
    // wears — the `+1` and its sparkle, the laser's bars or the scrambler's
    // arrows. The ones left hidden are collected rather than asserted one at a
    // time, so a container that comes back wrong says everything missing from it.
    let mut missing = Vec::new();
    for (at, what, marks) in [
        (pickup_at, "the `+1` ball", 2),
        (laser_at, "the laser", 3),
        (scrambler_at, "the scrambler", 2),
    ] {
        let device = app.world.resource::<Views>().cells[crate::sim::grid::idx(at.0, at.1, at.2)]
            .unwrap_or_else(|| panic!("{what} the save brought back is in the container"));
        if !drawn(&app.world, device) {
            missing.push(what);
        }
        let markers: Vec<Entity> = app
            .world
            .get::<Children>(device)
            .map(|children| children.iter().copied().collect())
            .unwrap_or_default();
        assert_eq!(
            markers.len(),
            marks,
            "{what} wears the drawing it comes with"
        );
        for marker in markers {
            if !drawn(&app.world, marker) {
                missing.push(what);
            }
        }
    }

    // And the field's own drawing — the blocks — is drawn with it.
    let field_mesh = crate::game::blocks::mesh(&mut app.world).expect("the field's mesh");
    if !drawn(&app.world, field_mesh) {
        missing.push("the field's own drawing");
    }
    assert!(
        missing.is_empty(),
        "the container the run is picked back up in is drawn, and these were left \
         hidden by the container they were added to: {missing:?}"
    );
    assert!(
        app.world
            .resource::<Game>()
            .0
            .field
            .get(block_at.0, block_at.1, block_at.2)
            .block()
            .is_some(),
        "with the block the save left standing in the container"
    );

    std::fs::remove_dir_all(&base).ok();
}

/// Whether the engine is drawing `entity`: not resolved hidden by its own or an
/// ancestor's [`Visibility`](draclyn::Visibility).
fn drawn(world: &World, entity: Entity) -> bool {
    !InheritedVisibility::hidden(world.get::<InheritedVisibility>(entity))
}
