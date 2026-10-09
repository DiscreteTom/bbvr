//! The cube, the seed core, and the planes that grow the field.

use super::super::face::Face;
use super::super::grid::{self, in_bounds, Bounds, Entry, Field};
use super::super::tuning::*;
use super::super::Device;
use super::super::LayerGen;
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

/// Every plane a run generates, over a spread of seeds: enough planes that the
/// rare parts of the generator — a bare plane, a plane with devices — are all
/// exercised rather than left to chance in one seed.
fn every_plane_over_many_seeds() -> Vec<LayerGen> {
    let mut planes = Vec::new();
    for seed in 0..16u64 {
        let mut field = Field::new();
        let mut rng = Rng::new(seed);
        field.seed_core(&mut rng);
        let mut ordinal = 1;
        while !field.is_full() {
            let face = Face::ALL
                .into_iter()
                .find(|face| field.can_extend(*face))
                .expect("a field that is not full has a face left");
            ordinal += 1;
            planes.push(field.extend(face, ordinal, &mut rng));
        }
    }
    assert!(!planes.is_empty(), "a run generates planes");
    planes
}

#[test]
fn every_generated_plane_has_at_least_one_block_and_one_pickup() {
    for (n, layer) in every_plane_over_many_seeds().iter().enumerate() {
        assert!(layer.blocks >= 1, "plane {n} arrived with no block");
        assert_eq!(layer.pickups, 1, "plane {n} did not carry its pickup");
    }
}

#[test]
fn a_plane_never_carries_more_than_three_lasers_and_scramblers() {
    let planes = every_plane_over_many_seeds();
    let mut with_devices = 0;
    for (n, layer) in planes.iter().enumerate() {
        let devices = layer.lasers + layer.scramblers;
        assert!(
            devices <= DEVICES_PER_PLANE_MAX as i32,
            "plane {n} carried {devices} lasers and scramblers"
        );
        with_devices += (devices > 0) as i32;
    }
    assert!(
        with_devices > 0,
        "the cap is untested if no plane ever carries a device"
    );
}

#[test]
fn most_planes_carry_no_device_at_all() {
    let planes = every_plane_over_many_seeds();
    let bare = planes
        .iter()
        .filter(|layer| layer.lasers + layer.scramblers == 0)
        .count();
    assert!(
        bare * 2 > planes.len(),
        "a device is a find, not the shape of every wall: only {bare} of {} \
         planes are bare",
        planes.len()
    );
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

/// The box is the tight hull of the material still standing, so its middle can
/// be hollow. A slice the player drilled right through is found on whichever
/// axis it was drilled along.
#[test]
fn a_slice_cleared_inside_the_box_is_an_empty_plane() {
    let mut rng = Rng::new(3);
    let mut field = a_full_field(&mut rng);
    let bounds = field.bounds();

    for (axis, at) in [(0, 5), (1, 7), (2, 3)] {
        for cell in field.slice_cells(axis, at) {
            field.set(cell.0, cell.1, cell.2, Entry::Empty);
        }
        assert!(
            field.empty_planes().contains(&(axis, at)),
            "a slice cleared on axis {axis} is found there"
        );
    }

    // The box's own faces hold the material the box was derived from, so they
    // are never a gap to grow back into.
    for (axis, at) in field.empty_planes() {
        let lo = match axis {
            0 => bounds.min.0,
            1 => bounds.min.1,
            _ => bounds.min.2,
        };
        let hi = match axis {
            0 => bounds.max.0,
            1 => bounds.max.1,
            _ => bounds.max.2,
        };
        assert!(lo < at && at < hi, "a gap is strictly inside the box");
    }
}

#[test]
fn filling_a_gap_inside_the_box_stocks_it_and_leaves_the_box_alone() {
    let mut rng = Rng::new(5);
    let mut field = a_full_field(&mut rng);
    let at = 5;
    for cell in field.slice_cells(1, at) {
        field.set(cell.0, cell.1, cell.2, Entry::Empty);
    }
    let before = field.bounds();

    let stats = field.fill_inside(1, at, 6, &mut rng);

    assert_eq!(
        field.bounds(),
        before,
        "filling a gap does not move the box"
    );
    assert!(stats.blocks >= 1, "the filled gap arrives as a plane");
    assert_eq!(stats.pickups, 1, "and it still carries its pickup");
    assert!(
        field.empty_planes().is_empty() || !field.empty_planes().contains(&(1, at)),
        "the gap it filled is no longer empty"
    );
}
