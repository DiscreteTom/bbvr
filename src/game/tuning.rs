//! View-side constants: sizes, offsets and palette.
//!
//! Gameplay numbers live in [`crate::sim::tuning`]; these are only about how
//! the simulation is drawn.

use draclyn::{Color, Vec3};

use crate::sim::tuning::{CELL, GRID_D, GRID_H, GRID_W, LAUNCH_Z, X_MIN, Y_MAX, Z_FAR};

/// How much of its cell a block cube fills.
pub const BLOCK_FILL: f32 = 0.98;
/// Thickness of the room's shell.
pub const WALL_T: f32 = 0.16;
/// How far behind the launch plane the player's end of the room extends.
pub const BACK_ROOM_Z: f32 = 1.20;
/// Length of the gun barrel in front of the hand.
pub const BARREL_LEN: f32 = 0.30;
/// How far in front of the hand the ball leaves the muzzle.
pub const MUZZLE_OFFSET: f32 = 0.40;
/// Where the gun art sits below and right of the muzzle in the desktop
/// stand-in, so it reads as a held weapon instead of a wall in front of the eye.
pub const DESKTOP_GUN_OFFSET: Vec3 = Vec3::new(0.20, -0.26, 0.0);
/// Longest aim line drawn, in meters.
pub const AIM_LINE_LEN: f32 = 40.0;
/// How many beams the reflected aim line can be drawn with: the first run plus
/// one per reflection.
pub const AIM_LINE_SEGMENTS: usize = crate::sim::tuning::AIM_LINE_REFLECTIONS as usize + 1;
/// How far the short (hardcore) aim ray reaches, in meters.
pub const SHORT_RAY_LEN: f32 = 3.0;
/// Thickness of the aim line. Thin enough that its near end, which sits close
/// to the eye, never reads as a shape of its own.
pub const AIM_LINE_RADIUS: f32 = 0.007;
/// How far in front of the muzzle the aim line starts drawing.
pub const AIM_LINE_START: f32 = 0.25;
/// Eye height used by the desktop rig, in meters.
pub const EYE_HEIGHT: f32 = 1.60;
/// Mouse look sensitivity, radians per pixel.
pub const MOUSE_SENS: f32 = 0.0032;
/// Blocks inside this radius of the player's head fade out, so walking into the
/// field never blinds them.
pub const HEAD_FADE_RADIUS: f32 = 0.5;
/// How fast the desktop rig walks, m/s.
pub const WALK_SPEED: f32 = 2.2;

/// How long a laser's beam takes to sweep its lines, and how long it takes to
/// fade out afterwards.
pub const LASER_SWEEP_SECS: f32 = 0.30;
pub const LASER_FADE_SECS: f32 = 0.20;
/// Thickness of a laser beam, in meters.
pub const LASER_BEAM_THICKNESS: f32 = 0.05;
/// How many beams exist. A laser fires along up to three axes in both
/// directions, and more than one can fire in a round.
pub const LASER_BEAM_POOL: usize = 12;
/// How much the room's light peaks while a beam is out.
pub const LASER_LIGHT_PEAK: f32 = 0.9;

/// How fast a collected pickup or coin travels to the player, and how short its
/// flight may be.
pub const COLLECT_FLIGHT_SPEED: f32 = 7.0;
pub const COLLECT_FLIGHT_MIN: f32 = 0.22;
/// Where a flight ends, relative to the player's head: in front of the body and
/// below the eye line, so the reward arrives in the hands rather than the face.
pub const COLLECT_ARRIVAL_AHEAD: f32 = 0.35;
pub const COLLECT_ARRIVAL_BELOW: f32 = -0.30;
/// How far into the flight the reward starts shrinking, and by how much.
pub const COLLECT_SHRINK_FROM: f32 = 0.35;
pub const COLLECT_SHRINK: f32 = 0.85;
pub const PICKUP_MESH_RADIUS: f32 = 0.07;
pub const COIN_MESH_RADIUS: f32 = 0.06;

/// How many trail puffs follow a ball, and how big each one is next to the ball.
pub const TRAIL_LEN: usize = 8;
pub const TRAIL_RADIUS: f32 = 0.45;
/// A jump longer than this in one frame means the slot now holds a different
/// ball, so the trail starts again instead of drawing a line across the room.
pub const TRAIL_MAX_STEP: f32 = 1.5;

/// How long a struck block and its impact light stay lit.
pub const IMPACT_FLASH_SECS: f32 = 0.14;
/// How much one impact kicks the gun back. The pulse is the player's physical
/// confirmation that the stream is still connecting.
pub const IMPACT_PULSE: f32 = 0.30;
/// How many impact lights exist. Matches the per-frame impact sound budget, so
/// a wide stream cannot light the room with hundreds of them.
pub const IMPACT_LIGHT_POOL: usize = 4;
/// Reach of an impact light, in meters. Small on purpose: it should read as a
/// hit on one cell, not as the room changing brightness.
pub const IMPACT_LIGHT_RANGE: f32 = 1.6;
/// How bright an impact light is at the moment of the hit. Above 1.0 so the
/// flash reads as a light going off rather than as a tint.
pub const IMPACT_LIGHT_ENERGY: f32 = 6.0;

/// The room's key light, and what it drops to when the run ends.
pub const KEY_LIGHT_ENERGY: f32 = 1.15;
pub const KEY_LIGHT_COLOR: Color = Color::rgb(1.0, 0.97, 0.92);
pub const LOSS_LIGHT_ENERGY: f32 = 0.18;
pub const LOSS_LIGHT_COLOR: Color = Color::rgb(0.35, 0.45, 0.65);

/// The magazine rack on the gun: how many balls it can show, and where they
/// stand in the gun's own space.
pub const MAGAZINE_VISIBLE: usize = 12;
pub const MAGAZINE_COLUMNS: i32 = 3;
/// How much of the equipped ball's own size a racked ball is.
pub const MAGAZINE_BALL_SCALE: f32 = 0.45;
/// Radius of a racked ball, and where the rack stands in the gun's own space.
pub const MAGAZINE_BALL_RADIUS: f32 = 0.025;
/// The rack stands on the inner side of the barrel, so it reads both in the
/// headset (where the gun is in the hand) and in the desktop stand-in (where
/// the art sits down and to the right of the eye).
pub const MAGAZINE_X: f32 = -0.06;
pub const MAGAZINE_Y: f32 = -0.03;
pub const MAGAZINE_Z: f32 = -0.05;
pub const MAGAZINE_SPACING: f32 = 0.055;

/// The physical readout for balls in flight: a row of small markers on the
/// launch pad, one per ball still out, so the player can count them by looking
/// down instead of reading a number.
pub const FLIGHT_MARKS: usize = 16;
pub const FLIGHT_MARK_RADIUS: f32 = 0.022;
pub const FLIGHT_MARK_SPACING: f32 = 0.075;
/// Where the row stands on the pad, relative to the launch plane.
pub const FLIGHT_MARK_Z: f32 = 0.10;
pub const FLIGHT_MARK_Y: f32 = 0.03;

pub const WALL_COLOR: Color = Color::rgb(0.10, 0.11, 0.14);
pub const FLOOR_COLOR: Color = Color::rgb(0.16, 0.17, 0.21);
pub const LAUNCH_ZONE_COLOR: Color = Color::rgb(0.16, 0.42, 0.55);
pub const BALL_COLOR: Color = Color::rgb(0.85, 0.97, 1.0);
pub const BALL_TRAIL_COLOR: Color = Color::rgb(0.45, 0.62, 0.80);
/// A ball a scrambler has taken: unmistakable from the rest of the stream.
pub const SCRAMBLED_BALL_COLOR: Color = Color::rgb(0.40, 1.0, 1.0);
pub const SCRAMBLED_TRAIL_COLOR: Color = Color::rgb(0.20, 0.62, 0.72);
pub const GUN_COLOR: Color = Color::rgb(0.09, 0.09, 0.12);
pub const AIM_LINE_COLOR: Color = Color::rgb(0.20, 0.75, 1.0);
pub const LASER_COLOR: Color = Color::rgb(1.0, 0.35, 0.95);
pub const LASER_BEAM_COLOR: Color = Color::rgb(1.0, 0.55, 0.98);
pub const PICKUP_COLOR: Color = Color::rgb(0.35, 1.0, 0.45);
pub const COIN_COLOR: Color = Color::rgb(1.0, 0.82, 0.25);
pub const SCRAMBLER_COLOR: Color = Color::rgb(0.30, 1.0, 1.0);
/// A struck block flashes toward this, so the impact is visible from across the
/// room without reading anything.
pub const IMPACT_FLASH_COLOR: Color = Color::rgb(1.0, 0.98, 0.90);
pub const IMPACT_LIGHT_COLOR: Color = Color::rgb(1.0, 0.93, 0.80);

/// Room interior corners, shared by the shell and the block placement.
pub fn room_min() -> Vec3 {
    Vec3::new(X_MIN, 0.0, Z_FAR)
}

pub fn room_max() -> Vec3 {
    Vec3::new(-X_MIN, Y_MAX, BACK_ROOM_Z)
}

/// Corner of the whole grid volume, used to draw the launch plane.
pub fn field_max_z() -> f32 {
    LAUNCH_Z
}

/// Grid extents, for iterating the field.
pub const GRID_W_I: i32 = GRID_W;
pub const GRID_H_I: i32 = GRID_H;
pub const GRID_D_I: i32 = GRID_D;

/// Tier color for a block with `hp` hit points left. Cold means expensive,
/// warm means nearly gone.
///
/// A spike block is shaded down and cooled, so a spike layer reads as one from
/// several rounds away instead of looking like material of the same grade.
pub fn block_color(hp: i32, spike: bool) -> Color {
    let tier = match hp {
        0..=3 => Color::rgb(0.98, 0.30, 0.24),
        4..=7 => Color::rgb(0.98, 0.55, 0.20),
        8..=15 => Color::rgb(0.95, 0.85, 0.25),
        16..=30 => Color::rgb(0.35, 0.85, 0.55),
        31..=59 => Color::rgb(0.30, 0.62, 0.95),
        _ => Color::rgb(0.55, 0.38, 0.95),
    };
    if spike {
        Color::rgb(tier.r * 0.55, tier.g * 0.60, tier.b * 0.80)
    } else {
        tier
    }
}

/// The look of a ball type: its colour, and the colour of its trail.
///
/// Appearance is the cheapest thing in the catalogue and the thing to give
/// away first: it says which ball is in the air without changing anything about
/// how the ball behaves.
pub fn ball_color(ball: crate::sim::BallType) -> Color {
    use crate::sim::BallType;
    match ball {
        BallType::Standard => BALL_COLOR,
        BallType::Pebble => Color::rgb(0.55, 1.0, 0.62),
        BallType::Drift => Color::rgb(1.0, 0.76, 0.35),
        BallType::Dart => Color::rgb(0.78, 0.55, 1.0),
        BallType::Cannon => Color::rgb(0.72, 0.80, 0.92),
    }
}

pub fn ball_trail_color(ball: crate::sim::BallType) -> Color {
    let body = ball_color(ball);
    Color::rgb(body.r * 0.55, body.g * 0.60, body.b * 0.85)
}

/// A block shrinks slightly as it is worn down, so damage is visible at a
/// distance without reading anything.
pub fn block_scale(hp: i32, max_hp: i32) -> f32 {
    let ratio = if max_hp <= 0 {
        1.0
    } else {
        hp as f32 / max_hp as f32
    };
    1.0 - 0.20 * (1.0 - ratio.clamp(0.0, 1.0))
}

/// Cube side length for one grid cell.
pub fn block_size() -> f32 {
    CELL * BLOCK_FILL
}
