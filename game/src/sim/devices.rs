//! Devices: things on the grid that are not blocks.
//!
//! Devices cannot be destroyed, and they take up no space: a ball that reaches
//! one flies straight on through it. Crossing into the device's cell is the
//! whole trigger, so a device is something the player routes a shot *through*,
//! not around.
//!
//! A laser and a scrambler trigger for **every ball** that reaches them: a
//! volley crossing one of them gets the effect as many times as it crosses it,
//! ball by ball. The one exception is a scrambler against the ball it has just
//! thrown off: that ball gets a clear run through it first (see
//! [`SCATTER_LOCK_CELLS`](super::tuning::SCATTER_LOCK_CELLS)), because a turn
//! that arrives before the ball has got away is how a ball boxed in by blocks
//! is held rather than thrown. Both of them leave the field when the round they
//! were triggered in ends, and one that was never reached waits where it is for
//! a later round. The ball pickup is the one that is settled on the spot: it is
//! collected once, and it is gone.

use super::grid::{Entry, Field};
use super::rng::Rng;
use super::tuning::GRID_N;

/// Axis bit for the x (left–right) grid lines.
pub const AXIS_X: u8 = 0b001;
/// Axis bit for the y (up–down) grid lines.
pub const AXIS_Y: u8 = 0b010;
/// Axis bit for the z (near–far) grid lines.
pub const AXIS_Z: u8 = 0b100;

/// Which optional devices this run may generate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EnabledDevices {
    pub laser: bool,
    pub scrambler: bool,
}

impl EnabledDevices {
    pub const NONE: Self = Self {
        laser: false,
        scrambler: false,
    };
    pub const ALL: Self = Self {
        laser: true,
        scrambler: true,
    };

    pub const fn any(self) -> bool {
        self.laser || self.scrambler
    }
}

impl Default for EnabledDevices {
    fn default() -> Self {
        Self::ALL
    }
}

/// A grid object that is not a block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Device {
    /// Fires along its axes every time a ball reaches it.
    Laser { axes: u8, triggered: bool },
    /// Adds a ball to the magazine the one time it is reached.
    BallPickup,
    /// Scatters the direction of every ball that reaches it, within a cone
    /// around the line that ball entered the cube on.
    Scrambler { triggered: bool },
    /// A rare mystery ball reserved for future random unlocks.
    Golden { triggered: bool },
}

/// The gallery's device names, independent of a device's triggered state.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DeviceKind {
    Pickup,
    Laser,
    Scrambler,
    Golden,
}

impl DeviceKind {
    pub const ALL: [Self; 4] = [Self::Pickup, Self::Laser, Self::Scrambler, Self::Golden];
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

    pub fn golden() -> Self {
        Device::Golden { triggered: false }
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
                | Device::Golden { triggered: true }
        )
    }

    pub fn label(&self) -> &'static str {
        match self {
            Device::Laser { .. } => "laser",
            Device::BallPickup => "ball",
            Device::Scrambler { .. } => "scrambler",
            Device::Golden { .. } => "golden",
        }
    }

    pub fn kind(self) -> DeviceKind {
        match self {
            Device::BallPickup => DeviceKind::Pickup,
            Device::Laser { .. } => DeviceKind::Laser,
            Device::Scrambler { .. } => DeviceKind::Scrambler,
            Device::Golden { .. } => DeviceKind::Golden,
        }
    }

    /// Whether `after` is this same device carrying its trigger marker.
    ///
    /// `triggered` records what leaves the field at the end of the round; it
    /// does not change the device's model, labels, bars or sparkle. The view
    /// keeps the existing entity only for this bookkeeping transition. A
    /// triggered device replaced by a newly scattered one is a new device.
    pub fn is_trigger_transition(self, after: Self) -> bool {
        match (self, after) {
            (
                Device::Laser {
                    axes: a,
                    triggered: false,
                },
                Device::Laser {
                    axes: b,
                    triggered: true,
                },
            ) => a == b,
            (Device::Scrambler { triggered: false }, Device::Scrambler { triggered: true })
            | (Device::Golden { triggered: false }, Device::Golden { triggered: true }) => true,
            _ => false,
        }
    }
}

/// What one laser firing did, so the view can play it back.
#[derive(Clone, Default, Debug)]
pub struct LaserShot {
    /// Every cell the lines passed through.
    pub cells: Vec<(i32, i32, i32)>,
    /// The cells whose block lost its last hit point.
    pub destroyed_cells: Vec<(i32, i32, i32)>,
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
                shot.destroyed_cells.push((i, j, k));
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
/// reached, which is what makes it leave with the round. What holds a ball back
/// is its own clear run, kept on the ball — see
/// [`ScatterLock`](super::balls::ScatterLock).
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

/// Where a scrambler sends a ball that came in along `incident`: anywhere
/// inside a cone of `max_angle` around that line, with the azimuth a full
/// circle around it.
///
/// The ball's speed is not the scrambler's to change, so the turn is the whole
/// effect. Because the cone is narrower than a right angle, the ball keeps a
/// share of the speed it had along the line it entered on: a shot that came in
/// through the +X face is never sent back at +X, whatever the scramble picks.
pub fn scattered_direction(incident: glam::Vec3, max_angle: f32, rng: &mut Rng) -> glam::Vec3 {
    let axis = if incident.length_squared() > 1e-6 {
        incident.normalize()
    } else {
        // A ball with no line yet: the cube has no "forward" for it, so any
        // axis will do and the cone still keeps the result a unit vector.
        glam::Vec3::Z
    };
    // A basis across `axis`, to angle the result away from it.
    let lean = if axis.y.abs() < 0.9 {
        glam::Vec3::Y
    } else {
        glam::Vec3::X
    };
    let across = axis.cross(lean).normalize();
    let up = axis.cross(across);

    // Uniform over the cone's solid angle: the cosine of the lean is uniform
    // from the cone's edge to its axis.
    let cos_lean = 1.0 - rng.unit() * (1.0 - max_angle.cos());
    let sin_lean = (1.0 - cos_lean * cos_lean).max(0.0).sqrt();
    let azimuth = rng.unit() * core::f32::consts::TAU;

    (axis * cos_lean + (across * azimuth.cos() + up * azimuth.sin()) * sin_lean).normalize()
}
