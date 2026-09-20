//! Devices: things on the grid that are not blocks.
//!
//! Devices cannot be destroyed. A ball that reaches one triggers it and
//! bounces off it.

use super::grid::{Entry, Field};
use super::rng::Rng;
use super::tuning::{GRID_D, GRID_H, GRID_W};

/// Axis bit for the x (left–right) grid lines.
pub const AXIS_X: u8 = 0b001;
/// Axis bit for the y (up–down) grid lines.
pub const AXIS_Y: u8 = 0b010;
/// Axis bit for the z (near–far) grid lines.
pub const AXIS_Z: u8 = 0b100;

/// A grid object that is not a block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Device {
    /// Fires along its axes when struck, once per round.
    Laser { axes: u8, fired: bool },
    /// Adds a ball to the magazine, permanently.
    BallPickup,
    /// Meta currency, banked at the end of the run.
    Coin,
    /// Randomises the direction of the ball that struck it.
    Scrambler,
}

impl Device {
    /// A laser on a random axis set: one line, a cross, or all three axes.
    pub fn laser(rng: &mut Rng) -> Self {
        let axes = match rng.range(0, 9) {
            0..=5 => {
                // A single line, on a random axis.
                [AXIS_X, AXIS_Y, AXIS_Z][rng.range(0, 2) as usize]
            }
            6..=8 => {
                // A cross: two axes.
                let drop = rng.range(0, 2);
                [AXIS_X, AXIS_Y, AXIS_Z][drop as usize] ^ 0b111
            }
            // Full: every line through the laser.
            _ => 0b111,
        };
        Device::Laser { axes, fired: false }
    }

    /// A device that has done its job and is removed at the end of the round.
    pub fn is_spent(&self) -> bool {
        matches!(self, Device::Laser { fired: true, .. })
    }

    pub fn label(&self) -> &'static str {
        match self {
            Device::Laser { .. } => "laser",
            Device::BallPickup => "ball",
            Device::Coin => "coin",
            Device::Scrambler => "scrambler",
        }
    }
}

/// What one laser firing did, so the view can play it back.
#[derive(Clone, Default, Debug)]
pub struct LaserShot {
    /// Every cell the lines passed through.
    pub cells: Vec<(i32, i32, i32)>,
    /// How many blocks shattered.
    pub destroyed: u32,
    /// The axes the laser fired along.
    pub axes: u8,
}

/// Fire the laser at `(i, j, k)`.
///
/// Targeting is by grid position, not by geometry: every cell on the chosen
/// lines loses one hit point, whatever stands between the laser and that cell.
pub fn fire_laser(field: &mut Field, at: (i32, i32, i32), axes: u8) -> LaserShot {
    let (i, j, k) = at;
    let mut shot = LaserShot {
        axes,
        ..Default::default()
    };

    let hit = |field: &mut Field, i: i32, j: i32, k: i32, shot: &mut LaserShot| {
        if !(0..GRID_W).contains(&i) || !(0..GRID_H).contains(&j) || !(0..GRID_D).contains(&k) {
            return;
        }
        if matches!(field.get(i, j, k), super::grid::Entry::Block(_)) {
            shot.cells.push((i, j, k));
            if field.damage(i, j, k) {
                shot.destroyed += 1;
            }
        }
    };

    if axes & AXIS_X != 0 {
        for x in 0..GRID_W {
            hit(field, x, j, k, &mut shot);
        }
    }
    if axes & AXIS_Y != 0 {
        for y in 0..GRID_H {
            hit(field, i, y, k, &mut shot);
        }
    }
    if axes & AXIS_Z != 0 {
        for z in 0..GRID_D {
            hit(field, i, j, z, &mut shot);
        }
    }
    shot
}

/// Trigger the laser standing at `at`, if there is an unspent one there.
///
/// Marking it spent here is what makes a laser fire once per round: the device
/// is cleared at the end of the round, and a second ball reaching it does
/// nothing.
pub fn trigger_laser(field: &mut Field, at: (i32, i32, i32)) -> Option<LaserShot> {
    let (i, j, k) = at;
    let Entry::Device(Device::Laser { axes, fired: false }) = field.get(i, j, k) else {
        return None;
    };
    field.set(
        i,
        j,
        k,
        Entry::Device(Device::Laser { axes, fired: true }),
    );
    Some(fire_laser(field, at, axes))
}

/// Directions a scrambler may send a ball: always forward, never back toward
/// the launch zone.
pub fn scrambled_direction(rng: &mut Rng) -> glam::Vec3 {
    loop {
        let x = rng.unit() * 2.0 - 1.0;
        let y = rng.unit() * 2.0 - 1.0;
        let z = -(0.25 + rng.unit() * 0.75);
        let v = glam::Vec3::new(x, y, z);
        if v.length_squared() > 1e-4 {
            return v.normalize();
        }
    }
}
