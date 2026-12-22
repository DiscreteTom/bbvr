//! The cube, the seed core, and the blocks and devices a round scatters.

use super::super::grid::{self, blocks_per_round, Block, Entry, Field};
use super::super::tuning::*;
use super::super::Device;
use super::super::RoundGen;
use super::*;

#[test]
fn every_axis_of_the_container_is_the_same_length() {
    assert!((CUBE_SIDE - GRID_N as f32 * CELL).abs() < 1e-6);
    let field = Field::new();
    assert_eq!(field.entries().len(), (GRID_N * GRID_N * GRID_N) as usize);
    let x = grid::cell_center(GRID_N - 1, 0, 0).x;
    assert!((grid::cell_center(0, GRID_N - 1, 0).y - x).abs() < 1e-6);
    assert!((grid::cell_center(0, 0, GRID_N - 1).z - x).abs() < 1e-6);
}

/// Both modes open with the same centred eight-block lattice, with two empty
/// cells between neighbouring blocks on every axis.
#[test]
fn both_game_modes_open_with_eight_one_hit_point_blocks_two_cells_apart() {
    for mode in GameMode::ALL {
        let sim = Sim::with_mode(1, BallType::Standard, mode);
        let field = &sim.field;
        assert_eq!(
            field.count_blocks(),
            SEED_BLOCKS as usize,
            "{mode:?} starts with eight blocks"
        );
        let blocks: Vec<(i32, i32, i32)> = (0..GRID_N)
            .flat_map(|k| (0..GRID_N).flat_map(move |j| (0..GRID_N).map(move |i| (i, j, k))))
            .filter(|(i, j, k)| field.get(*i, *j, *k).block().is_some())
            .collect();

        let mut axis: Vec<i32> = blocks.iter().map(|cell| cell.0).collect();
        axis.sort_unstable();
        axis.dedup();
        assert_eq!(axis.len(), SEED_SIDE as usize);
        assert_eq!(
            axis[1] - axis[0] - 1,
            SEED_GAP,
            "there are two empty cells between the seed's rows"
        );
        let (lo, hi) = (axis[0], axis[1]);
        assert!(
            (lo + hi - (INNER_MIN + INNER_MAX)).abs() <= 1,
            "{mode:?}'s seed sits in the middle of the inner container"
        );

        let expected = SEED_BLOCKS as usize;
        let mut found = 0;
        for k in INNER_MIN..=INNER_MAX {
            for j in INNER_MIN..=INNER_MAX {
                for i in INNER_MIN..=INNER_MAX {
                    let occupied = field.get(i, j, k).block();
                    let should_exist = axis.contains(&i) && axis.contains(&j) && axis.contains(&k);
                    assert_eq!(
                        occupied.is_some(),
                        should_exist,
                        "{mode:?} has a seed block exactly on the lattice at ({i}, {j}, {k})"
                    );
                    if let Some(block) = occupied {
                        assert_eq!(block.hp, 1, "every seed block is one hit point");
                        found += 1;
                    }
                }
            }
        }
        assert_eq!(found, expected);
    }
}

/// An opening round's scatter puts [`BLOCKS_PER_ROUND`] blocks, one pickup, and
/// up to three lasers and scramblers into the container.
#[test]
fn an_opening_scatter_adds_its_blocks_a_pickup_and_up_to_three_devices() {
    let mut field = Field::new();
    let mut rng = Rng::new(11);
    field.seed_core();
    let before = field.count_blocks();

    let gen: RoundGen = field.scatter(2, &mut rng, true);

    assert_eq!(gen.blocks, BLOCKS_PER_ROUND, "the opening scatter");
    assert_eq!(
        field.count_blocks(),
        before + BLOCKS_PER_ROUND as usize,
        "and they are really standing in the container"
    );
    assert_eq!(gen.pickups, 1, "exactly one pickup a round");
    assert!(
        gen.lasers + gen.scramblers <= DEVICES_PER_ROUND_MAX as i32,
        "no more than three lasers and scramblers: {} lasers, {} scramblers",
        gen.lasers,
        gen.scramblers
    );
    let pickups = field
        .entries()
        .iter()
        .filter(|entry| matches!(entry, Entry::Device(Device::BallPickup)))
        .count();
    assert_eq!(pickups, 1, "the pickup is really standing in the container");
}

/// A batch of blocks arrives one hit point tougher for every round the run has
/// scattered, so the newest material is always the hardest.
#[test]
fn blocks_arrive_at_their_own_round_s_hit_points() {
    let mut field = Field::new();
    let mut rng = Rng::new(3);
    field.seed_core();

    for ordinal in 2..=6u32 {
        let gen = field.scatter(ordinal, &mut rng, true);
        assert_eq!(gen.blocks, blocks_per_round(ordinal));
    }

    // Every block standing holds the hit points of the batch it was scattered
    // in, and every batch of the run is present.
    let mut seen: Vec<i32> = Vec::new();
    for entry in field.entries() {
        if let Some(block) = entry.block() {
            if !seen.contains(&block.hp) {
                seen.push(block.hp);
            }
        }
    }
    seen.sort_unstable();
    assert_eq!(
        seen,
        (1..=6).collect::<Vec<i32>>(),
        "the run has material of every age, one hit point apart"
    );
}

/// The hit-point curve reaches the field's maximum at batch 99 and stays there
/// forever. Later scatters are still made, but their material is all 99.
#[test]
fn blocks_stop_getting_tougher_at_the_maximum() {
    let mut field = Field::new();
    let mut rng = Rng::new(41);

    for ordinal in [99, 100, 240] {
        field.clear();
        let gen = field.scatter(ordinal, &mut rng, true);
        assert!(gen.blocks > 0);
        assert!(
            field
                .entries()
                .iter()
                .filter_map(|entry| entry.block())
                .all(|block| block.hp == BLOCK_HP_MAX),
            "batch {ordinal} must not grow past {BLOCK_HP_MAX} hit points"
        );
    }
}

#[test]
fn a_scatter_can_leave_out_the_pickup_without_losing_the_rest_of_the_batch() {
    let mut field = Field::new();
    let mut rng = Rng::new(17);

    let gen = field.scatter(2, &mut rng, false);

    assert_eq!(gen.pickups, 0, "the capped round scatters no pickup");
    assert_eq!(gen.blocks, BLOCKS_PER_ROUND, "its blocks still arrive");
    assert_eq!(field.count_pickups(), 0);
}

#[test]
fn disabled_optional_devices_are_never_scattered() {
    for seed in 0..16 {
        let mut field = Field::new();
        let mut rng = Rng::new(seed);
        let gen = field.scatter_with(
            BLOCKS_PER_ROUND,
            2,
            &mut rng,
            true,
            super::super::EnabledDevices::NONE,
        );
        assert_eq!(gen.pickups, 1, "the +1 pickup is always part of a round");
        assert_eq!(gen.lasers, 0);
        assert_eq!(gen.scramblers, 0);
        assert_eq!(gen.golden, 0, "the rare roll did not land in this sample");
    }
}

#[test]
fn the_golden_mystery_device_is_a_one_in_ten_thousand_round_event() {
    assert_eq!(GOLDEN_DEVICE_CHANCE, 0.0001);
}

/// A scatter never lands on a cell that is already taken: it takes empty cells,
/// and the material already standing is left exactly where it is.
#[test]
fn a_scatter_only_fills_cells_that_are_empty() {
    let mut field = Field::new();
    let mut rng = Rng::new(7);
    field.seed_core();

    let gen = field.scatter(2, &mut rng, true);

    // The seed core is still whole: eight one-hit-point blocks nobody touched.
    let seed_blocks = field
        .entries()
        .iter()
        .filter(|entry| entry.block().is_some_and(|b| b.hp == 1))
        .count();
    assert_eq!(
        seed_blocks, SEED_BLOCKS as usize,
        "no seed block was overwritten"
    );
    assert_eq!(
        field.count_blocks(),
        SEED_BLOCKS as usize + gen.blocks as usize,
        "the scatter only added to what was already there"
    );
}

/// The scatter is random: over a run's worth of rounds the blocks land across
/// the whole container, not in one spot.
#[test]
fn a_run_s_scatters_spread_across_the_whole_container() {
    let mut field = Field::new();
    let mut rng = Rng::new(5);
    field.seed_core();
    for ordinal in 2..=40u32 {
        field.scatter(ordinal, &mut rng, true);
    }

    let mut lo = (i32::MAX, i32::MAX, i32::MAX);
    let mut hi = (i32::MIN, i32::MIN, i32::MIN);
    for k in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for i in INNER_MIN..=INNER_MAX {
                if field.get(i, j, k).is_empty() {
                    continue;
                }
                lo = (lo.0.min(i), lo.1.min(j), lo.2.min(k));
                hi = (hi.0.max(i), hi.1.max(j), hi.2.max(k));
            }
        }
    }
    for axis in 0..3 {
        let span = [hi.0 - lo.0, hi.1 - lo.1, hi.2 - lo.2][axis];
        assert!(
            span >= INNER_N - 2,
            "axis {axis} only spread across {span} cells of the container"
        );
    }
}

/// The point of the doubling: a run that clears nothing at all still ends in a
/// few dozen rounds, not the hundred-odd a flat eight a round would take.
#[test]
fn a_run_that_clears_nothing_ends_in_a_few_dozen_rounds() {
    let mut field = Field::new();
    let mut rng = Rng::new(29);
    field.seed_core();

    let mut rounds = 0u32;
    while !field.is_full() {
        rounds += 1;
        // The seed core is batch 1, so the round's own scatter is its number + 1.
        field.scatter(rounds + 1, &mut rng, true);
        assert!(rounds < 80, "the container never filled");
    }

    assert!(
        (25..=50).contains(&rounds),
        "a passive run is a few dozen rounds, not a hundred: it filled at {rounds}"
    );
}

#[test]
fn most_rounds_carry_no_laser_or_scrambler_at_all() {
    let mut field = Field::new();
    let mut rng = Rng::new(13);
    let mut bare = 0;
    let mut rounds = 0;
    for ordinal in 2..=200u32 {
        field.clear();
        field.seed_core();
        let gen = field.scatter(ordinal, &mut rng, true);
        rounds += 1;
        if gen.lasers + gen.scramblers == 0 {
            bare += 1;
        }
    }
    assert!(
        bare * 3 > rounds * 2,
        "a device is a find, not the shape of every round: {bare} of {rounds} \
         rounds are bare"
    );
}

#[test]
fn a_scatter_into_a_nearly_full_container_fills_it() {
    let mut field = Field::new();
    let mut rng = Rng::new(3);
    // Leave exactly two cells free, fewer than a round wants.
    for k in INNER_MIN..=INNER_MAX {
        for j in INNER_MIN..=INNER_MAX {
            for i in INNER_MIN..=INNER_MAX {
                field.set(i, j, k, Entry::Block(Block { hp: 1 }));
            }
        }
    }
    field.set(INNER_MIN, INNER_MIN, INNER_MIN, Entry::Empty);
    field.set(INNER_MIN, INNER_MIN, INNER_MIN + 1, Entry::Empty);
    assert!(!field.is_full());

    field.scatter(2, &mut rng, true);

    assert!(
        field.is_full(),
        "a scatter into a nearly full container fills what is left"
    );
}

#[test]
fn the_outer_layer_of_the_container_stays_empty_for_the_whole_run() {
    // The field sits in the inner container, and the layer around it is the ball's
    // own flight space: nothing may ever stand in it, however full the run is.
    let mut field = Field::new();
    let mut rng = Rng::new(13);
    field.seed_core();

    let mut ordinal = 1;
    while !field.is_full() {
        ordinal += 1;
        field.scatter(ordinal, &mut rng, true);
    }

    for k in 0..GRID_N {
        for j in 0..GRID_N {
            for i in 0..GRID_N {
                if grid::in_field(i, j, k) {
                    continue;
                }
                assert!(
                    field.get(i, j, k).is_empty(),
                    "({i},{j},{k}) is in the outer layer and must stay clear"
                );
            }
        }
    }
}
