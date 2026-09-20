//! The aim line: what it hits, where it reflects, and what the readout says.

use super::*;
use crate::sim::trace;

#[test]
fn the_scanner_finds_the_block_under_a_line() {
    let mut field = Field::new();
    field.set(0, 0, 7, block(12));
    let hit = (0..GRID_D).find(|k| !field.get(0, 0, *k).is_empty());
    assert_eq!(hit, Some(7));
}

#[test]
fn the_aim_line_stops_at_the_first_block_under_it() {
    let mut field = Field::new();
    field.set(6, 5, 5, block(12));
    let muzzle = Vec3::new(grid::cell_center(6, 5, 0).x, 1.65, -0.6);

    let line = trace::trace(&field, muzzle, Vec3::NEG_Z, 40.0, AIM_LINE_REFLECTIONS);

    let (cell, distance, entry) = line.hit.expect("the line lands on the block");
    assert_eq!(cell, (6, 5, 5));
    assert_eq!(entry, block(12), "the readout names what the line lands on");
    let face = grid::cell_min(6, 5, 5).z + CELL;
    assert!(
        (distance - (muzzle.z - face).abs()).abs() < 1e-3,
        "the hit sits on the near face, but it was reported {distance} m along the line"
    );
    let last = *line.points.last().expect("the line has points");
    assert!(
        (last.z - face).abs() < 1e-3,
        "the line is drawn up to the face it struck, not to {last:?}"
    );
}

#[test]
fn the_aim_line_reflects_off_the_wall_instead_of_ending_on_it() {
    // An empty room: the line has nothing to hit, so it has to bounce off the
    // side wall and keep going.
    let field = Field::new();
    let muzzle = Vec3::new(0.15, 1.65, -0.6);

    let line = trace::trace(&field, muzzle, Vec3::new(1.0, 0.0, -0.2), 40.0, 2);

    assert!(line.hit.is_none(), "an empty room has nothing to hit");
    assert_eq!(
        line.points.len(),
        4,
        "one run to the wall, one back to the other wall, and one to the wall \
         past the reflection budget: {:?}",
        line.points
    );
    let turned = line.points[1] - line.points[0];
    let after = line.points[2] - line.points[1];
    assert!(turned.x > 0.0 && after.x < 0.0, "the line turns at the wall");
    assert!(
        (line.points[1].x - X_MAX).abs() < 1e-3,
        "the reflection happens on the wall, at {:?}",
        line.points[1]
    );
}

#[test]
fn a_reflected_aim_line_reads_the_block_the_straight_line_would_miss() {
    // The room is mirrored in its walls, so a line fired up and to the right
    // comes back down and to the left: the block sits on the second half of
    // that path, where a line the player is shown as straight never reaches.
    let mut field = Field::new();
    field.set(10, 9, 0, block(9));
    let muzzle = Vec3::new(0.15, 0.45, -0.6);
    let dir = Vec3::new(1.0, 1.1, 0.0).normalize();

    let straight = trace::trace(&field, muzzle, dir, 40.0, 0);
    assert!(
        straight.hit.is_none(),
        "with no reflections the line runs into the wall and stops"
    );

    let bounced = trace::trace(&field, muzzle, dir, 40.0, AIM_LINE_REFLECTIONS);

    let (cell, _, _) = bounced.hit.expect("the reflected line finds the block");
    assert_eq!(cell, (10, 9, 0));
}

#[test]
fn the_aim_line_never_draws_more_than_its_reflection_budget() {
    let field = Field::new();
    let muzzle = Vec3::new(0.45, 1.05, -0.6);
    let line = trace::trace(
        &field,
        muzzle,
        Vec3::new(0.4, -0.6, -0.7),
        40.0,
        AIM_LINE_REFLECTIONS,
    );
    assert!(
        line.points.len() <= AIM_LINE_REFLECTIONS as usize + 2,
        "{} segments for a budget of {AIM_LINE_REFLECTIONS}",
        line.points.len() - 1
    );
}
