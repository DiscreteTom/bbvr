//! Devices: things on the grid that are not blocks.
//!
//! Devices cannot be destroyed, and they take up no space: a ball that reaches
//! one flies straight on through it. Crossing into the device's cell is the
//! whole trigger, so a device is something the player routes a shot *through*,
//! not around.
//!
//! A laser and a scrambler trigger for **every ball** that reaches them: a
//! volley crossing one of them gets the effect as many times as it crosses it.
//! Both of them leave the field when the round they were triggered in ends, and
//! one that was never reached waits where it is for a later round. The ball
//! pickup is the one that is settled on the spot: it is collected once, and it
//! is gone.

use super::grid::{Entry, Field};
use super::rng::Rng;
use super::tuning::GRID_N;

/// Axis bit for the x (left–right) grid lines.
pub const AXIS_X: u8 = 0b001;
/// Axis bit for the y (up–down) grid lines.
pub const AXIS_Y: u8 = 0b010;
/// Axis bit for the z (near–far) grid lines.
pub const AXIS_Z: u8 = 0b100;

/// A grid object that is not a block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Device {
    /// Fires along its axes every time a ball reaches it.
    Laser { axes: u8, triggered: bool },
    /// Adds a ball to the magazine the one time it is reached.
    BallPickup,
    /// Randomises the direction of every ball that reaches it.
    Scrambler { triggered: bool },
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
        Device::Laser {
            axes,
            triggered: false,
        }
    }

    /// A scrambler, ready to send every ball that reaches it somewhere new.
    pub fn scrambler() -> Self {
        Device::Scrambler { triggered: false }
    }

    /// A scrambler that already counts as triggered this round.
    ///
    /// The anti-loop intervention places one of these: it has already sent the
    /// stalled ball off in a new direction, so it is a device the round made
    /// and it leaves with that round like any other triggered device. Until
    /// then it behaves exactly like a scrambler the planes placed.
    pub fn triggered_scrambler() -> Self {
        Device::Scrambler { triggered: true }
    }

    /// A device that was reached during this round, and so is cleared at the
    /// end of it.
    pub fn is_triggered(&self) -> bool {
        matches!(
            self,
            Device::Laser {
                triggered: true,
                ..
            } | Device::Scrambler { triggered: true }
        )
    }

    pub fn label(&self) -> &'static str {
        match self {
            Device::Laser { .. } => "laser",
            Device::BallPickup => "ball",
            Device::Scrambler { .. } => "scrambler",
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
        if !(0..GRID_N).contains(&i) || !(0..GRID_N).contains(&j) || !(0..GRID_N).contains(&k) {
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
        for x in 0..GRID_N {
            hit(field, x, j, k, &mut shot);
        }
    }
    if axes & AXIS_Y != 0 {
        for y in 0..GRID_N {
            hit(field, i, y, k, &mut shot);
        }
    }
    if axes & AXIS_Z != 0 {
        for z in 0..GRID_N {
            hit(field, i, j, z, &mut shot);
        }
    }
    shot
}

/// Fire the laser standing at `at`.
///
/// A laser fires for every ball that reaches it, so nothing here stops a second
/// ball from firing it again. What the flag records is that it has fired at
/// all, which is what makes it leave with the round.
pub fn trigger_laser(field: &mut Field, at: (i32, i32, i32)) -> Option<LaserShot> {
    let (i, j, k) = at;
    let Entry::Device(Device::Laser { axes, .. }) = field.get(i, j, k) else {
        return None;
    };
    field.set(
        i,
        j,
        k,
        Entry::Device(Device::Laser {
            axes,
            triggered: true,
        }),
    );
    Some(fire_laser(field, at, axes))
}

/// Record that the scrambler standing at `at` has sent a ball somewhere new.
///
/// Nothing here stops a second ball from being scrambled: a scrambler does its
/// job for every ball that reaches it. What the flag records is that it was
/// reached, which is what makes it leave with the round.
pub fn mark_scrambler_triggered(field: &mut Field, at: (i32, i32, i32)) {
    let (i, j, k) = at;
    if matches!(field.get(i, j, k), Entry::Device(Device::Scrambler { .. })) {
        field.set(i, j, k, Entry::Device(Device::triggered_scrambler()));
    }
}

/// Clear every device that was reached this round. Called when a round ends, so
/// a laser that fired and a scrambler that scrambled leave with it: a device
/// that did work for the round is gone when that round is over, and one nobody
/// reached waits for a later round.
///
/// Returns how many were cleared.
pub fn sweep_triggered(field: &mut Field) -> u32 {
    let mut cleared = 0;
    for k in 0..GRID_N {
        for j in 0..GRID_N {
            for i in 0..GRID_N {
                if field
                    .get(i, j, k)
                    .device()
                    .is_some_and(|it| it.is_triggered())
                {
                    field.set(i, j, k, Entry::Empty);
                    cleared += 1;
                }
            }
        }
    }
    cleared
}

/// Directions a scrambler may send a ball: anywhere, because the cube has no
/// "forward" any more.
pub fn scrambled_direction(rng: &mut Rng) -> glam::Vec3 {
    loop {
        let x = rng.unit() * 2.0 - 1.0;
        let y = rng.unit() * 2.0 - 1.0;
        let z = rng.unit() * 2.0 - 1.0;
        let v = glam::Vec3::new(x, y, z);
        if v.length_squared() > 1e-4 {
            return v.normalize();
        }
    }
}
