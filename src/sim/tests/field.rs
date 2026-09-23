//! The cube, the seed core, and the planes that grow the field.

use super::super::face::Face;
use super::super::grid::{self, in_bounds, Bounds, Entry, Field};
use super::super::tuning::*;
use super::super::Device;
use super::*;

#[test]
fn every_axis_of_the_room_is_the_same_length() {
    assert!((CUBE_SIDE - GRID_N as f32 * CELL).abs() < 1e-6);
    let field = Field::new();
    assert_eq!(field.entries().len(), (GRID_N * GRID_N * GRID_N) as usize);
    let x = grid::cell_center(GRID_N - 1, 0, 0).x;
    assert!((grid::cell_center(0, GRID_N - 1, 0).y - x).abs() < 1e-6);
    assert!((grid::cell_center(0, 0, GRID_N - 1).z - x).abs() < 1e-6);
}

#[test]
fn the_seed_core_is_a_small_cluster_in_the_middle_of_the_cube() {
    let mut field = Field::new();
    let mut rng = Rng::new(3);
    field.seed_core(&mut rng);

    assert!(
        field.count_blocks() > 0,
        "the run starts with something to shoot"
    );
    let bounds = field.bounds();
    assert_eq!(bounds.max.0 - bounds.min.0 + 1, SEED_SIDE);
    for k in 0..GRID_N {
        for j in 0..GRID_N {
            for i in 0..GRID_N {
                if !bounds.contains((i, j, k)) {
                    assert!(
                        field.get(i, j, k).is_empty(),
                        "nothing stands outside the seed core"
                    );
                }
            }
        }
    }
}

#[test]
fn a_generated_plane_is_a_wall_with_holes_and_never_a_full_wall() {
    let mut field = Field::new();
    let mut rng = Rng::new(11);
    field.seed_core(&mut rng);
    for (n, face) in Face::ALL.into_iter().enumerate() {
        let cells = field.plane_cells(face);
        let stats = field.extend(face, n as u32 + 2, &mut rng);
        let standing = cells
            .iter()
            .filter(|cell| matches!(field.get(cell.0, cell.1, cell.2), Entry::Block(_)))
            .count();
        assert_eq!(
            stats.blocks as usize, standing,
            "the count is what is really standing there"
        );
        assert!(
            stats.blocks as usize > 0,
            "a plane arrives with something in it"
        );
        assert!(
            (stats.blocks as usize) < cells.len(),
            "a plane is a wall with holes, never a solid wall"
        );
    }
}

#[test]
fn every_generated_plane_carries_exactly_one_ball_pickup() {
    let mut field = Field::new();
    let mut rng = Rng::new(17);
    field.seed_core(&mut rng);
    for (n, face) in Face::ALL.into_iter().enumerate() {
        let cells = field.plane_cells(face);
        let stats = field.extend(face, n as u32 + 2, &mut rng);
        assert_eq!(stats.pickups, 1, "plane {} has one pickup", n + 2);
        let pickups = cells
            .iter()
            .filter(|cell| {
                matches!(
                    field.get(cell.0, cell.1, cell.2),
                    Entry::Device(Device::BallPickup)
                )
            })
            .count();
        assert_eq!(pickups, 1, "and it is really standing in the plane");
    }
}

#[test]
fn growing_a_plane_moves_the_fields_bounds_one_cell() {
    let mut field = Field::new();
    let mut rng = Rng::new(7);
    field.seed_core(&mut rng);
    let before = field.bounds();

    let cells = field.plane_cells(Face::PosX);
    assert!(
        cells
            .iter()
            .all(|cell| !in_bounds(cell.0, cell.1, cell.2) || cell.0 > before.max.0),
        "the new plane stands outside the field"
    );
    field.extend(Face::PosX, 2, &mut rng);

    let after = field.bounds();
    assert_eq!(after.max.0, before.max.0 + 1);
    assert_eq!(after.min, before.min);
    assert_eq!(after.max.1, before.max.1);
    assert_eq!(after.max.2, before.max.2);
}

#[test]
fn the_field_grows_until_every_face_of_its_own_room_is_reached() {
    let mut field = Field::new();
    let mut rng = Rng::new(5);
    field.seed_core(&mut rng);

    let mut grown = 0;
    while !field.is_full() {
        let face = Face::ALL
            .into_iter()
            .find(|face| field.can_extend(*face))
            .expect("a field that is not full has a face left");
        field.extend(face, grown + 2, &mut rng);
        grown += 1;
        assert!(grown < 100, "the field never fills its own room");
    }
    assert_eq!(
        grown, GROWABLE_PLANES,
        "the field's own room has room for exactly this many planes"
    );
    assert!(!Face::ALL.iter().any(|face| field.can_extend(*face)));
    assert_eq!(
        field.bounds(),
        grid::Bounds {
            min: (INNER_MIN, INNER_MIN, INNER_MIN),
            max: (INNER_MAX, INNER_MAX, INNER_MAX),
        },
        "and the box it filled is the inner room, one layer inside the room"
    );
}

#[test]
fn the_outer_layer_of_the_room_stays_empty_for_the_whole_run() {
    // The field grows in the inner room, and the layer around it is the ball's
    // own flight space: nothing may ever stand in it, however full the run is.
    let mut field = Field::new();
    let mut rng = Rng::new(13);
    field.seed_core(&mut rng);

    let mut ordinal = 1;
    while !field.is_full() {
        let face = Face::ALL
            .into_iter()
            .find(|face| field.can_extend(*face))
            .expect("a field that is not full has a face left");
        ordinal += 1;
        field.extend(face, ordinal, &mut rng);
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

/// A field grown out to every wall of the inner room, with material standing
/// in all six of its outer planes.
fn a_full_field(rng: &mut Rng) -> Field {
    let mut field = Field::new();
    field.seed_core(rng);
    let mut ordinal = 1;
    while !field.is_full() {
        let face = Face::ALL
            .into_iter()
            .find(|face| field.can_extend(*face))
            .expect("a field that is not full has a face left");
        ordinal += 1;
        field.extend(face, ordinal, rng);
    }
    field
}

#[test]
fn a_face_the_player_cleared_is_room_again() {
    let mut rng = Rng::new(21);
    let mut field = a_full_field(&mut rng);
    assert!(!field.can_extend(Face::PosX), "the box is against the wall");

    // The player clears the whole plane standing at that wall.
    for j in INNER_MIN..=INNER_MAX {
        for k in INNER_MIN..=INNER_MAX {
            field.set(INNER_MAX, j, k, Entry::Empty);
        }
    }

    assert!(field.reclaim(), "the box pulls in on the cleared face");
    assert_eq!(
        field.bounds().max.0,
        INNER_MAX - 1,
        "one cleared plane is one cell of room"
    );
    assert!(field.can_extend(Face::PosX), "and the face can grow again");
    assert!(
        !field.can_extend(Face::NegX),
        "the faces that still hold material are untouched"
    );
    assert!(
        !field.reclaim(),
        "reclaiming an unchanged field moves nothing"
    );
}

#[test]
fn an_empty_field_grows_again_from_the_seed_box() {
    let mut rng = Rng::new(3);
    let mut field = a_full_field(&mut rng);
    field.clear();

    assert!(field.reclaim(), "the box comes back from an empty field");
    assert_eq!(
        field.bounds(),
        Bounds::seed(),
        "and it comes back to where the run started"
    );
    assert!(
        Face::ALL.into_iter().all(|face| field.can_extend(face)),
        "so the field can grow in any direction again"
    );
}
