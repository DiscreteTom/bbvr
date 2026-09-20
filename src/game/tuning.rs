//! View-side constants: sizes, offsets and palette.
//!
//! Gameplay numbers live in [`crate::sim::tuning`]; these are only about how
//! the simulation is drawn.

use draclyn::{Color, Vec3};

use crate::sim::tuning::CELL;

/// How much of its cell a block cube fills.
pub const BLOCK_FILL: f32 = 0.96;
/// Thickness of the bars that draw a cube face.
pub const FACE_BAR: f32 = 0.012;
/// How many ribs subdivide a closed face, in each direction.
pub const FACE_RIBS: i32 = 2;
/// Alpha of a closed face's glass, and of the window's own.
pub const CAGE_GLASS_ALPHA: f32 = 0.30;
pub const WINDOW_GLASS_ALPHA: f32 = 0.08;

/// Where the cube sits when nobody is holding it: in front of the player and
/// below eye height, close enough to reach with a hand.
pub const CUBE_HOME: Vec3 = Vec3::new(0.0, 1.22, -0.92);
/// How far outside the cube a hand can be and still take hold of it.
pub const GRAB_MARGIN: f32 = 0.16;
/// How far the desktop stand-in may take the camera from the cube's centre.
pub const DESKTOP_REACH: f32 = 3.5;

/// Length of the gun barrel, and how far in front of the hand it reaches.
///
/// The gun's root stands at the muzzle (0.30 m out: see [`MUZZLE_OFFSET`]), and
/// the barrel's tip is at that root: the art hangs back from the muzzle so the
/// barrel runs from it into the hand, rather than floating out in front.
pub const BARREL_LEN: f32 = 0.26;
/// How far in front of the hand the ball leaves the muzzle.
pub const MUZZLE_OFFSET: f32 = 0.30;
/// Where the barrel's centre sits along the gun's own axis, in meters behind the
/// muzzle.
///
/// The gun points along -Z of its own root, so this is a positive z: half a
/// barrel back from the muzzle puts the barrel's tip on the muzzle and its
/// breech against the hand that holds it.
pub const BARREL_Z: f32 = BARREL_LEN * 0.5;
/// Where the gun art sits below and right of the muzzle in the desktop
/// stand-in, so it reads as a held weapon instead of a wall in front of the eye.
pub const DESKTOP_GUN_OFFSET: Vec3 = Vec3::new(0.16, -0.20, 0.0);
/// Longest aim line drawn, in meters.
pub const AIM_LINE_LEN: f32 = 6.0;
/// How many beams the reflected aim line can be drawn with: the first run plus
/// one per reflection.
pub const AIM_LINE_SEGMENTS: usize = crate::sim::tuning::AIM_LINE_REFLECTIONS as usize + 1;
/// How far the short (hardcore) aim ray reaches, in meters.
pub const SHORT_RAY_LEN: f32 = 0.8;
/// Thickness of the aim line.
pub const AIM_LINE_RADIUS: f32 = 0.0035;
/// How far in front of the muzzle the aim line starts drawing.
pub const AIM_LINE_START: f32 = 0.08;
/// Eye height used by the desktop rig, in meters.
pub const EYE_HEIGHT: f32 = 1.60;
/// Mouse look sensitivity, radians per pixel.
pub const MOUSE_SENS: f32 = 0.0032;
/// How fast the desktop stand-in turns the cube, radians per pixel of drag.
pub const DESKTOP_SPIN: f32 = 0.008;
/// How fast the desktop rig walks, m/s.
pub const WALK_SPEED: f32 = 2.2;

/// How long a laser's beam takes to sweep its lines, and how long it takes to
/// fade out afterwards.
pub const LASER_SWEEP_SECS: f32 = 0.24;
pub const LASER_FADE_SECS: f32 = 0.18;
/// Thickness of a laser beam, in meters.
pub const LASER_BEAM_THICKNESS: f32 = 0.012;
/// How many beams exist. A laser fires along up to three axes in both
/// directions, and more than one can fire in a round.
pub const LASER_BEAM_POOL: usize = 12;
/// How much the room's light peaks while a beam is out.
pub const LASER_LIGHT_PEAK: f32 = 0.9;

/// How fast a collected pickup travels to the player, and how short its flight
/// may be.
pub const COLLECT_FLIGHT_SPEED: f32 = 1.6;
pub const COLLECT_FLIGHT_MIN: f32 = 0.22;
/// Where a flight ends, relative to the player's head: in front of the body and
/// below the eye line, so the reward arrives in the hands rather than the face.
pub const COLLECT_ARRIVAL_AHEAD: f32 = 0.35;
pub const COLLECT_ARRIVAL_BELOW: f32 = -0.30;
/// How far into the flight the reward starts shrinking, and by how much.
pub const COLLECT_SHRINK_FROM: f32 = 0.35;
pub const COLLECT_SHRINK: f32 = 0.85;
pub const PICKUP_MESH_RADIUS: f32 = 0.024;

/// How many trail puffs follow a ball, and how big each one is next to the ball.
pub const TRAIL_LEN: usize = 8;
pub const TRAIL_RADIUS: f32 = 0.45;
/// A jump longer than this in one frame means the slot now holds a different
/// ball, so the trail starts again instead of drawing a line across the cube.
pub const TRAIL_MAX_STEP: f32 = 0.5;

/// How long a struck block and its impact light stay lit.
pub const IMPACT_FLASH_SECS: f32 = 0.14;
/// How much one impact kicks the gun back. The pulse is the player's physical
/// confirmation that the shot is still connecting.
pub const IMPACT_PULSE: f32 = 0.30;
/// How many impact lights exist. Matches the per-frame impact sound budget, so
/// a shot cannot light the cube with hundreds of them.
pub const IMPACT_LIGHT_POOL: usize = 4;
/// Reach of an impact light, in meters. Small on purpose: it should read as a
/// hit on one cell, not as the room changing brightness.
pub const IMPACT_LIGHT_RANGE: f32 = 0.7;
/// How bright an impact light is at the moment of the hit.
pub const IMPACT_LIGHT_ENERGY: f32 = 1.1;

/// The room's key light, and what it drops to when the run ends.
pub const KEY_LIGHT_ENERGY: f32 = 1.25;
pub const KEY_LIGHT_COLOR: Color = Color::rgb(1.0, 0.97, 0.92);
pub const LOSS_LIGHT_ENERGY: f32 = 0.25;
pub const LOSS_LIGHT_COLOR: Color = Color::rgb(0.35, 0.45, 0.65);

/// The cube: the five closed faces are a dark cage, the window is bright.
pub const CUBE_FRAME_COLOR: Color = Color::rgb(0.42, 0.48, 0.60);
pub const CUBE_RIB_COLOR: Color = Color::rgb(0.30, 0.35, 0.45);
pub const CAGE_GLASS_COLOR: Color = Color::rgba(0.16, 0.20, 0.28, CAGE_GLASS_ALPHA);
pub const WINDOW_FRAME_COLOR: Color = Color::rgb(0.35, 0.95, 1.0);
pub const WINDOW_GLASS_COLOR: Color = Color::rgba(0.45, 0.95, 1.0, WINDOW_GLASS_ALPHA);

pub const BALL_COLOR: Color = Color::rgb(0.85, 0.97, 1.0);
pub const BALL_TRAIL_COLOR: Color = Color::rgb(0.45, 0.62, 0.80);
/// A ball a scrambler has taken: unmistakable from the rest of the shot.
pub const SCRAMBLED_BALL_COLOR: Color = Color::rgb(0.40, 1.0, 1.0);
pub const SCRAMBLED_TRAIL_COLOR: Color = Color::rgb(0.20, 0.62, 0.72);
pub const GUN_COLOR: Color = Color::rgb(0.09, 0.09, 0.12);
pub const AIM_LINE_COLOR: Color = Color::rgb(0.20, 0.75, 1.0);
pub const LASER_COLOR: Color = Color::rgb(1.0, 0.35, 0.95);
pub const LASER_BEAM_COLOR: Color = Color::rgb(1.0, 0.55, 0.98);
pub const PICKUP_COLOR: Color = Color::rgb(0.35, 1.0, 0.45);
pub const SCRAMBLER_COLOR: Color = Color::rgb(0.30, 1.0, 1.0);
/// A struck block flashes toward this, so the impact is visible through the
/// window from across the play space without reading anything.
pub const IMPACT_FLASH_COLOR: Color = Color::rgb(1.0, 0.98, 0.90);
pub const IMPACT_LIGHT_COLOR: Color = Color::rgb(1.0, 0.93, 0.80);

/// Tier colour for a block with `hp` hit points left. Cold means expensive,
/// warm means nearly gone.
///
/// A spike block is shaded down and cooled, so a spike plane reads as one
/// through the window instead of looking like material of the same grade.
pub fn block_color(hp: i32, spike: bool) -> Color {
    let tier = match hp {
        ..=1 => Color::rgb(0.98, 0.30, 0.24),
        2..=3 => Color::rgb(0.98, 0.58, 0.20),
        4..=6 => Color::rgb(0.72, 0.90, 0.30),
        7..=12 => Color::rgb(0.30, 0.72, 0.95),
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

/// A block shrinks slightly as it is worn down, so damage is visible through
/// the window without reading anything.
pub fn block_scale(hp: i32, max_hp: i32) -> f32 {
    let ratio = if max_hp <= 0 {
        1.0
    } else {
        hp as f32 / max_hp as f32
    };
    1.0 - 0.22 * (1.0 - ratio.clamp(0.0, 1.0))
}

/// Cube side length for one grid cell.
pub fn block_size() -> f32 {
    CELL * BLOCK_FILL
}
