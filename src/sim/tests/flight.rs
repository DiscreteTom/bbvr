//! Ball flight, the devices it meets, and what each ball type fits through.

use super::*;

#[test]
fn a_ball_bounces_off_the_far_wall_and_comes_home() {
    let mut field = Field::new();
    let mut rng = super::super::Rng::new(1);
    let mut ball = Ball::new(Vec3::new(0.0, 1.5, LAUNCH_Z + 0.3), Vec3::NEG_Z, BALL_SPEED);
    let mut events = Vec::new();
    let mut steps = 0;
    loop {
        steps += 1;
        assert!(steps < 4000, "the ball never came back");
        if let balls::StepResult::Collected =
            balls::step_ball(&mut field, &mut ball, BALL_SPEED * STEP, &mut rng, &mut events)
        {
            break;
        }
    }
    assert!(ball.pos.z > LAUNCH_Z);
    assert!(events.iter().any(|e| matches!(e, Event::Collected)));
}

#[test]
fn a_ball_takes_one_hit_point_and_turns_around() {
    let mut field = Field::new();
    field.set(6, 5, 5, block(4));
    let mut rng = super::super::Rng::new(1);
    let mut ball = Ball::new(grid::cell_center(6, 5, 2), Vec3::NEG_Z, BALL_SPEED);
    let mut events = Vec::new();
    for _ in 0..40 {
        balls::step_ball(&mut field, &mut ball, BALL_SPEED * STEP, &mut rng, &mut events);
        if !events.is_empty() {
            break;
        }
    }
    assert_eq!(hp_at(&field, 6, 5, 5), 3);
    assert!(ball.dir.z > 0.0, "the ball must reflect off the face it hit");
    assert!(events
        .iter()
        .any(|e| matches!(e, Event::Hit { destroyed: false, .. })));
}

#[test]
fn a_ball_can_grind_the_same_block_with_repeated_visits() {
    let mut field = Field::new();
    field.set(6, 5, 5, block(30));
    let mut rng = super::super::Rng::new(1);
    let mut ball = Ball::new(grid::cell_center(6, 5, 2), Vec3::NEG_Z, BALL_SPEED);
    let mut events = Vec::new();
    for _ in 0..(STEP.recip() as i32 * 20) {
        balls::step_ball(&mut field, &mut ball, BALL_SPEED * STEP, &mut rng, &mut events);
    }
    let hp = field.get(6, 5, 5).block().map(|b| b.hp).unwrap_or(0);
    assert!(hp < 30, "twenty seconds of bouncing should wear the block");
}

#[test]
fn a_sliced_corner_deflects_a_ball_where_a_full_cube_would_mirror_it() {
    // Aimed at the corner a slice took off: the ball is inside the notch, so
    // the first surface it meets is the slanted face, not the cube's own face.
    // The shot comes back on an angle instead of turning around.
    let corner = Corner { x: -1, y: -1, z: 1 };
    let from = Vec3::new(0.1, 1.6, -1.5);

    let mut field = Field::new();
    field.set(
        6,
        5,
        5,
        Entry::Block(Block {
            hp: 9,
            max_hp: 9,
            shape: Shape::Cut { corner },
            spike: false,
        }),
    );
    let mut rng = super::super::Rng::new(1);
    let mut ball = Ball::new(from, Vec3::NEG_Z, BALL_SPEED);
    let mut events = Vec::new();
    balls::step_ball(&mut field, &mut ball, 1.0, &mut rng, &mut events);

    assert!(
        !events.iter().any(|e| matches!(e, Event::Hit { .. })),
        "the notch is not the block: nothing was hit"
    );
    assert!(
        ball.dir.x < -0.4 && ball.dir.y < -0.4 && ball.dir.z < 0.0,
        "the sliced face deflects the ball sideways, but it left along {:?}",
        ball.dir
    );
    assert_eq!(
        hp_at(&field, 6, 5, 5),
        9,
        "and the block is untouched by a shot that went past it"
    );

    // The same shot at a full cube: an axis-aligned mirror, pointed back out.
    let mut solid = Field::new();
    solid.set(6, 5, 5, block(9));
    let mut ball = Ball::new(from, Vec3::NEG_Z, BALL_SPEED);
    let mut events = Vec::new();
    balls::step_ball(&mut solid, &mut ball, 1.0, &mut rng, &mut events);
    assert!(events.iter().any(|e| matches!(e, Event::Hit { .. })));
    assert!(
        ball.dir.z > 0.0 && ball.dir.x.abs() < 1e-4,
        "a full cube mirrors the ball back down the line it came in on, not {:?}",
        ball.dir
    );
    assert_eq!(hp_at(&solid, 6, 5, 5), 8);
}

#[test]
fn a_laser_damages_its_whole_line_and_nothing_else() {
    let mut field = Field::new();
    field.set(6, 5, 4, block(9));
    field.set(6, 5, 9, block(9));
    field.set(7, 5, 6, block(9));
    let shot = devices::fire_laser(&mut field, (6, 5, 6), AXIS_Z);
    assert_eq!(shot.destroyed, 0);
    assert_eq!(hp_at(&field, 6, 5, 4), 8);
    assert_eq!(hp_at(&field, 6, 5, 9), 8);
    assert_eq!(hp_at(&field, 7, 5, 6), 9, "off-line blocks are untouched");
}

#[test]
fn a_cross_laser_hits_both_axes() {
    let mut field = Field::new();
    field.set(6, 0, 6, block(2));
    field.set(0, 5, 6, block(2));
    devices::fire_laser(&mut field, (6, 5, 6), AXIS_X | devices::AXIS_Y);
    assert_eq!(hp_at(&field, 6, 0, 6), 1);
    assert_eq!(hp_at(&field, 0, 5, 6), 1);
}

#[test]
fn a_ball_triggers_a_laser_once_and_only_once() {
    let mut field = Field::new();
    // Pin the axes so the assertion does not depend on the roll.
    field.set(
        6,
        5,
        6,
        Entry::Device(Device::Laser {
            axes: AXIS_Z,
            fired: false,
        }),
    );
    field.set(6, 5, 8, block(5));

    let mut rng = super::super::Rng::new(1);
    let mut ball = Ball::new(grid::cell_center(6, 5, 3), Vec3::NEG_Z, BALL_SPEED);
    let mut events = Vec::new();
    for _ in 0..200 {
        balls::step_ball(&mut field, &mut ball, BALL_SPEED * STEP, &mut rng, &mut events);
    }
    let lasers = events
        .iter()
        .filter(|e| matches!(e, Event::Laser { .. }))
        .count();
    assert_eq!(lasers, 1, "a laser fires once per round");
    assert_eq!(hp_at(&field, 6, 5, 8), 4, "its line took a hit point");
    let device = field.get(6, 5, 6);
    assert!(matches!(device, Entry::Device(d) if d.is_spent()));
}

#[test]
fn a_fired_laser_is_cleared_at_the_end_of_the_round() {
    let mut field = Field::new();
    let mut rng = super::super::Rng::new(2);
    field.set(6, 5, 6, Entry::Device(Device::laser(&mut rng)));
    assert!(devices::trigger_laser(&mut field, (6, 5, 6)).is_some());
    assert!(
        devices::trigger_laser(&mut field, (6, 5, 6)).is_none(),
        "a laser fires once per round"
    );
    field.remove_spent_devices();
    assert_eq!(field.get(6, 5, 6), Entry::Empty);
}

#[test]
fn firing_locks_the_direction_and_empties_the_magazine_into_the_air() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    assert_eq!(sim.magazine, 1);
    assert!(sim.fire(Vec3::new(0.0, 1.3, -0.35), Vec3::new(0.0, 0.0, -1.0)));
    assert_eq!(sim.state, State::Resolving);
    assert!(!sim.fire(Vec3::ZERO, Vec3::NEG_Z), "cannot fire twice in a round");

    let mut guard = 0;
    while sim.state == State::Resolving {
        sim.update(STEP);
        guard += 1;
        assert!(guard < 40_000, "the round never resolved");
    }
    assert_eq!(sim.round, 2);
    assert_eq!(sim.magazine, MAGAZINE_START + MAGAZINE_PER_ROUND);
    assert_eq!(sim.balls.len(), 0);
}

#[test]
fn the_gun_cannot_be_fired_backwards() {
    let mut sim = Sim::new(4);
    assert!(!sim.fire(Vec3::ZERO, Vec3::Z));
    assert_eq!(sim.state, State::Ready);
}

#[test]
fn a_ball_pickup_grows_the_magazine_permanently() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.field.set(0, 0, 3, Entry::Device(Device::BallPickup));
    // Aim straight at the pickup.
    let muzzle = grid::cell_center(0, 0, 3) + Vec3::new(0.0, 0.0, 1.0);
    assert!(sim.fire(muzzle, Vec3::NEG_Z));
    let mut guard = 0;
    while sim.state == State::Resolving {
        sim.update(STEP);
        guard += 1;
        assert!(guard < 40_000);
    }
    assert!(
        sim.events.iter().any(|e| matches!(e, Event::BallPickup { .. })),
        "the pickup should have been collected"
    );
    assert_eq!(
        sim.magazine,
        MAGAZINE_START + BALL_PICKUP_BONUS + MAGAZINE_PER_ROUND
    );
}

#[test]
fn content_reaching_the_launch_plane_ends_the_run() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    // Out of the shot's way, and standing on the front layer.
    sim.field.set(0, 0, 0, block(40));
    assert!(sim.fire(Vec3::new(0.0, 1.3, -0.35), Vec3::NEG_Z));
    let mut guard = 0;
    while sim.state == State::Resolving {
        sim.update(STEP);
        guard += 1;
        assert!(guard < 60_000, "the round never resolved");
    }
    assert_eq!(sim.state, State::Lost);
}

#[test]
fn a_stalled_shot_gets_a_scrambler_dropped_in_its_path() {
    let mut sim = Sim::new(4);
    sim.field.clear();
    sim.balls.push(Ball::new(
        Vec3::new(0.0, 1.5, LAUNCH_Z - 12.0 * CELL),
        Vec3::new(0.0, 0.0, -1.0),
        BALL_SPEED,
    ));
    sim.state = State::Resolving;
    sim.pending = 0;
    sim.since_impact = LOOP_TIMEOUT;
    sim.update(STEP);

    let scrambled = sim
        .events
        .iter()
        .find_map(|e| match e {
            Event::Scrambled { spawned_at, .. } => Some(*spawned_at),
            _ => None,
        })
        .expect("a stall must produce a scrambler");
    let cell = scrambled.expect("it must land in a free cell ahead of the ball");
    assert!(matches!(
        sim.field.get(cell.0, cell.1, cell.2),
        Entry::Device(Device::Scrambler)
    ));
    assert!(
        sim.balls[0].dir.z < 0.0,
        "a scrambler never sends a ball back toward the launch plane"
    );
    assert!(
        sim.balls[0].scrambled,
        "and the ball it took has to read as the one that was taken"
    );
}

#[test]
fn scrambling_always_points_into_the_room() {
    let mut rng = super::super::Rng::new(21);
    for _ in 0..2000 {
        let d = devices::scrambled_direction(&mut rng);
        assert!(d.z < 0.0, "scrambled direction {d:?} points backwards");
        assert!((d.length() - 1.0).abs() < 1e-4);
    }
}

#[test]
fn a_standard_ball_passes_through_a_single_cell_gap() {
    let reached = fly_through(5, 6, 5, 0, BallType::Standard, 40);
    assert!(
        reached > 5,
        "a ball that fits inside a cell must pass a one-cell gap, but it stopped at layer {reached}"
    );
}

#[test]
fn a_cannon_is_stopped_by_a_single_cell_gap() {
    let reached = fly_through(5, 6, 5, 0, BallType::Cannon, 40);
    assert!(
        reached <= 5,
        "the cannon is wider than a cell, so a one-cell gap must stop it, but it reached layer {reached}"
    );
}

#[test]
fn a_cannon_gets_through_an_opening_two_cells_wide() {
    let mut field = Field::new();
    let mut rng = super::super::Rng::new(3);
    // A 2x2 hole: two cells across in both directions, which is what a round
    // ball of 34 cm needs to fit through a 30 cm grid.
    wall_with_hole(&mut field, 5, &[(6, 5), (7, 5), (6, 6), (7, 6)]);
    let mut probe = Ball::with_ball_type(grid::cell_center(6, 5, 0), Vec3::NEG_Z, BallType::Cannon);
    let mut events = Vec::new();
    for _ in 0..40 {
        balls::step_ball(
            &mut field,
            &mut probe,
            BallType::Cannon.speed() * STEP,
            &mut rng,
            &mut events,
        );
    }
    assert!(
        grid::cell_at(probe.pos).2 > 5,
        "a two-cell opening is wide enough for the cannon, but it stopped at layer {}",
        grid::cell_at(probe.pos).2
    );
}
