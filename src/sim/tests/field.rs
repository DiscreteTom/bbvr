//! The grid, the layers that fill it, and how the field advances.

use super::super::grid::{cell_min, slice_depth, Corner, Material, Shape};
use super::*;

#[test]
fn material_is_read_from_the_hit_points_a_block_was_generated_with() {
    use super::super::grid::Material;
    assert_eq!(Material::of(1), Material::Cheap);
    assert_eq!(Material::of(7), Material::Cheap);
    assert_eq!(Material::of(8), Material::Mid);
    assert_eq!(Material::of(15), Material::Mid);
    assert_eq!(Material::of(16), Material::Dense);
    assert_eq!(Material::of(30), Material::Dense);
    assert_eq!(Material::of(31), Material::Heavy);
    assert_eq!(Material::of(60), Material::Heavy);
}

#[test]
fn a_block_from_a_spike_layer_stays_spike_material_as_it_is_worn_down() {
    let mut field = Field::new();
    field.generate_layer(10, &mut super::super::Rng::new(2));
    let k = Field::spawn_layer_index();
    let (i, j) = (0..GRID_W)
        .flat_map(|i| (0..GRID_H).map(move |j| (i, j)))
        .find(|(i, j)| field.get(*i, *j, k).block().is_some())
        .expect("a spike layer has blocks");

    let block = field.get(i, j, k).block().expect("it is a block");
    assert!(block.spike, "the layer is a spike layer");
    assert_eq!(block.material(), Material::Dense, "20 hit points is dense");

    assert!(!field.damage(i, j, k));

    let worn = field.get(i, j, k).block().expect("it survived");
    assert!(worn.spike, "and it is still spike material");
    assert_eq!(worn.material(), Material::Dense);
}

#[test]
fn cell_indices_round_trip_through_world_space() {
    for k in 0..GRID_D {
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                let c = grid::cell_center(i, j, k);
                assert_eq!(grid::cell_at(c), (i, j, k), "center of ({i},{j},{k})");
            }
        }
    }
}

#[test]
fn a_cell_face_resolves_to_the_cell_further_from_the_player() {
    // Layer 1's face toward the player is layer 0's far face. The index at the
    // plane itself must be stable so the stepper never flip-flops across it.
    let face = grid::cell_center(3, 4, 1).z + CELL * 0.5;
    assert_eq!(grid::cell_at(Vec3::new(0.0, 0.0, face)).2, 1);
    assert_eq!(grid::cell_at(Vec3::new(0.0, 0.0, face - 1e-3)).2, 1);
    assert_eq!(grid::cell_at(Vec3::new(0.0, 0.0, face + 1e-3)).2, 0);
}

#[test]
fn hit_points_follow_the_layer_ordinal_and_double_every_tenth() {
    for n in 1..=9 {
        assert_eq!(grid::layer_hit_points(n), n as i32);
    }
    assert_eq!(grid::layer_hit_points(10), 20);
    assert_eq!(grid::layer_hit_points(11), 11);
    assert_eq!(grid::layer_hit_points(19), 19);
    assert_eq!(grid::layer_hit_points(20), 40);
    assert_eq!(grid::layer_hit_points(30), 60);
    assert!(grid::is_spike_layer(10));
    assert!(!grid::is_spike_layer(11));
}

#[test]
fn advance_moves_everything_one_cell_toward_the_player() {
    let mut field = Field::new();
    field.set(1, 2, 5, block(3));
    assert!(!field.advance());
    assert_eq!(field.get(1, 2, 4), block(3));
    assert_eq!(field.get(1, 2, 5), Entry::Empty);
}

#[test]
fn advance_reports_content_crossing_the_launch_plane() {
    let mut field = Field::new();
    assert!(!field.advance());
    field.set(0, 0, 0, block(9));
    assert!(field.advance(), "content in the front layer must end the run");
}

#[test]
fn a_generated_layer_always_has_gaps_and_an_empty_far_plane() {
    let mut rng = super::super::Rng::new(5);
    let mut field = Field::new();
    for ordinal in 1..40 {
        let stats = field.generate_layer(ordinal, &mut rng);
        assert!(
            stats.blocks > 0,
            "layer {ordinal} has no blocks, so it is not content"
        );
        assert!(
            stats.blocks < GRID_W * GRID_H,
            "layer {ordinal} is a solid wall"
        );
        assert_eq!(stats.pickups, 1, "every layer has one ball pickup");
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                assert!(
                    field.get(i, j, GRID_D - 1).is_empty(),
                    "the plane against the far wall must stay empty"
                );
            }
        }
        field.clear();
    }
}

#[test]
fn every_generated_layer_below_the_room_has_at_least_one_open_corridor() {
    let mut rng = super::super::Rng::new(17);
    let mut field = Field::new();
    for ordinal in 1..30 {
        field.generate_layer(ordinal, &mut rng);
        let mut best_run = 0;
        for j in 0..GRID_H {
            let mut run = 0;
            for i in 0..GRID_W {
                let k = Field::spawn_layer_index();
                run = if field.get(i, j, k).is_empty() { run + 1 } else { 0 };
                best_run = best_run.max(run);
            }
        }
        assert!(best_run >= 1, "layer {ordinal} has no open row");
        field.clear();
    }
}

#[test]
fn the_opening_field_is_the_configured_depth() {
    let sim = Sim::new(1);
    let mut layers = 0;
    for k in 0..GRID_D {
        let mut occupied = false;
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                occupied |= !sim.field.get(i, j, k).is_empty();
            }
        }
        if occupied {
            layers += 1;
        }
    }
    assert_eq!(layers, FIELD_DEPTH as i32);
}

#[test]
fn the_same_seed_builds_the_same_field() {
    let a = Sim::new(99);
    let b = Sim::new(99);
    for k in 0..GRID_D {
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                assert_eq!(a.field.get(i, j, k), b.field.get(i, j, k));
            }
        }
    }
}
#[test]
fn a_slice_takes_one_corner_of_a_cell_and_leaves_the_rest_of_it() {
    let corner = Corner { x: -1, y: -1, z: 1 };
    let min = cell_min(6, 5, 5);

    let at_corner = min + CELL * corner.local();
    assert!(
        slice_depth(at_corner, min, corner).abs() < 1e-4,
        "the corner itself is the deepest point of the slice"
    );

    let opposite = min + CELL * Vec3::ONE - CELL * corner.local();
    assert!(
        (slice_depth(opposite, min, corner) - 3.0).abs() < 1e-4,
        "and the corner across the cell is untouched"
    );

    let cell_center = min + Vec3::splat(CELL * 0.5);
    assert!(
        (slice_depth(cell_center, min, corner) - 1.5).abs() < 1e-4,
        "the middle of the cell is well inside the block"
    );
}

#[test]
fn cut_blocks_arrive_when_the_design_says_they_do() {
    let mut rng = super::super::Rng::new(31);
    let mut field = Field::new();
    let mut early_cuts = 0;
    let mut late_cuts = 0;

    for ordinal in 1..=CUT_CUBE_FROM + 8 {
        field.clear();
        field.generate_layer(ordinal, &mut rng);
        let k = Field::spawn_layer_index();
        let cuts = (0..GRID_W)
            .flat_map(|i| (0..GRID_H).map(move |j| (i, j)))
            .filter(|(i, j)| field.get(*i, *j, k).block().is_some_and(|b| b.shape.is_cut()))
            .count();
        if ordinal < CUT_CUBE_FROM {
            early_cuts += cuts;
        } else {
            late_cuts += cuts;
        }
    }

    assert_eq!(
        early_cuts, 0,
        "layers before round {CUT_CUBE_FROM} must be plain cubes"
    );
    assert!(
        late_cuts > 0,
        "layers from round {CUT_CUBE_FROM} on have to contain some cut blocks"
    );
}

#[test]
fn every_cut_block_keeps_its_shape_when_it_is_worn_down() {
    let mut field = Field::new();
    let corner = Corner { x: 1, y: -1, z: -1 };
    field.set(6, 5, 5, cut_block(4, corner));
    assert!(!field.damage(6, 5, 5));
    assert_eq!(
        field.get(6, 5, 5).block().map(|b| b.shape),
        Some(Shape::Cut { corner })
    );
}
