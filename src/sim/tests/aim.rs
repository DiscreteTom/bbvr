//! The aim line: where a shot would go, and what it would land on.

use super::super::face::Face;
use super::super::grid::cell_center;
use super::super::trace;
use super::super::tuning::*;
use super::*;

#[test]
fn the_line_stops_at_the_first_block_it_reaches() {
    let mut field = Field::new();
    field.clear();
    // The ray runs along the cube's middle, which is a grid plane in an
    // even-sided grid: `MID` is the cell column it passes through.
    field.set(MID, MID, MID + 1, block(3));
    let origin = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let line = trace::trace(&field, Face::NegZ, origin, Vec3::Z, 10.0, 6);

    let (cell, _, entry) = line.hit.expect("the line found the block");
    assert_eq!(cell, (MID, MID, MID + 1));
    assert!(entry.block().is_some());
    let last = *line.points.last().expect("the line has points");
    assert!(
        (last.z - (cell_center(MID, MID, MID + 1).z - CELL * 0.5)).abs() < 1e-3,
        "and it stops on the near face of that block: {last:?}"
    );
}

#[test]
fn the_line_passes_through_a_device_to_the_block_behind_it() {
    let mut field = Field::new();
    field.clear();
    field.set(
        MID,
        MID,
        MID,
        Entry::Device(crate::sim::Device::laser(&mut Rng::new(1))),
    );
    field.set(MID, MID, MID + 2, block(3));
    let origin = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let line = trace::trace(&field, Face::NegZ, origin, Vec3::Z, 10.0, 6);

    let (cell, _, entry) = line.hit.expect("the line found the block behind the laser");
    assert_eq!(
        cell,
        (MID, MID, MID + 2),
        "the device did not stop the line"
    );
    assert!(entry.block().is_some());
}

#[test]
fn the_line_bounces_off_the_closed_faces_inside_the_cube() {
    let mut field = Field::new();
    field.clear();
    let origin = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    // Aimed into the cube, at the closed +Z face, parallel to it once inside.
    let line = trace::trace(&field, Face::NegZ, origin, Vec3::Z, 10.0, 6);
    assert!(line.hit.is_none());
    let bends_back = line
        .points
        .windows(2)
        .any(|pair| pair[1].z < pair[0].z - 1e-4);
    assert!(
        bends_back,
        "the line turned around inside the cube: {:?}",
        line.points
    );
}

#[test]
fn a_line_that_misses_the_cube_runs_its_budget_out_in_open_space() {
    let mut field = Field::new();
    field.clear();
    let origin = Vec3::new(0.0, 0.0, -3.0);
    let line = trace::trace(&field, Face::NegZ, origin, Vec3::NEG_Z, 2.0, 6);
    assert!(line.hit.is_none());
    assert_eq!(line.points.len(), 2, "nothing to bounce off out there");
    assert!((line.length() - 2.0).abs() < 1e-3);
}

#[test]
fn the_raycast_finds_the_first_block_the_line_reaches() {
    let mut field = Field::new();
    field.clear();
    field.set(MID, MID, MID, block(2));
    let origin = Face::NegZ.normal() * (CUBE_HALF + 0.3);
    let found = trace::raycast(&field, Face::NegZ, origin, Vec3::Z, 10.0);
    let (cell, distance, entry) = found.expect("the raycast found the block");
    assert_eq!(cell, (MID, MID, MID));
    assert!(distance > 0.0);
    assert_eq!(entry.block().map(|block| block.hp), Some(2));
}
