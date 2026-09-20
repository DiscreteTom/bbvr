//! Components and resources the view layer owns.

use draclyn::ecs::prelude::{Component, Entity, Resource};
use draclyn::{Vec3};

use crate::sim::{Entry, Sim};

/// The running simulation. The whole game state lives here.
#[derive(Resource)]
pub struct Game(pub Sim);

/// Which entity draws which cell, and what that cell held last time we looked.
///
/// Keeping the previous contents means one linear pass re-syncs the whole room,
/// which also covers the field advancing (content simply appears one cell
/// nearer) without any special case.
#[derive(Resource, Default)]
pub struct Views {
    pub cells: Vec<Option<Entity>>,
    pub snapshot: Vec<Entry>,
    pub initialized: bool,
}

impl Views {
    pub fn resize(&mut self, len: usize) {
        self.cells = vec![None; len];
        self.snapshot = vec![Entry::Empty; len];
    }
}

impl Views {
    /// Forget every tracked entity. The caller despawns them.
    pub fn forget(&mut self) {
        self.cells.clear();
        self.snapshot.clear();
        self.initialized = false;
    }
}

/// Where the player is aiming, and whether they are allowed to fire.
#[derive(Resource)]
pub struct Aim {
    /// World position the stream leaves from.
    pub muzzle: Vec3,
    /// Locked-in direction, normalized.
    pub dir: Vec3,
    /// True while the player stands in the launch zone.
    pub in_zone: bool,
    /// True when a real headset or controller is driving the view.
    pub tracked: bool,
    /// Where the player's head is this frame, in world space.
    pub head: Vec3,
}

impl Default for Aim {
    fn default() -> Self {
        Self {
            muzzle: Vec3::new(0.0, 1.30, -0.20),
            dir: Vec3::NEG_Z,
            in_zone: true,
            tracked: false,
            head: Vec3::new(0.0, super::tuning::EYE_HEIGHT, 0.0),
        }
    }
}

/// The size a node wants to be when nothing is hiding it.
///
/// Blocks shrink as they are worn down and everything near the player's head
/// fades to nothing, so the two effects have to be kept apart.
#[derive(Component)]
pub struct BaseScale(pub f32);

/// The desktop-only stand-in for a tracked head and hand.
///
/// Used when no OpenXR session is running, so the game is playable and
/// inspectable in the preview window without a headset.
#[derive(Resource)]
pub struct DesktopRig {
    pub yaw: f32,
    pub pitch: f32,
    pub pos: Vec3,
}

impl Default for DesktopRig {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: -0.10,
            pos: Vec3::new(0.0, super::tuning::EYE_HEIGHT, 0.0),
        }
    }
}

/// The camera the engine drives when a headset is present.
#[derive(Component)]
pub struct HeadCamera;

/// Root of the gun, positioned from [`Aim`] every frame.
#[derive(Component)]
pub struct GunRoot;

/// The barrel that recoils a little each time the stream fires.
#[derive(Component)]
pub struct GunBarrel;

/// The screen-space HUD label.
#[derive(Component)]
pub struct HudLabel;

/// The HUD's backdrop.
#[derive(Component)]
pub struct HudBack;

/// How much time the barrel spends pushed back after a shot.
#[derive(Resource, Default)]
pub struct Recoil(pub f32);

/// Blocks currently flashing from an impact, and how long each has left.
///
/// An impact has to be visible in a part of the room the player is not looking
/// at, so the block itself lights up for a moment rather than only changing the
/// number the HUD is showing.
#[derive(Resource, Default)]
pub struct Impacts {
    /// Block entities mid-flash, and the seconds each has left.
    pub flashes: Vec<(Entity, f32)>,
    /// Impact lights in use, and the seconds each has left.
    pub lights: Vec<(Entity, f32)>,
    /// Which light of the pool the next impact takes.
    pub next_light: usize,
}

/// Everything the view spawns once and then drives by entity.
#[derive(Resource, Clone)]
pub struct RigRefs {
    pub origin: Entity,
    pub camera: Entity,
    pub gun: Entity,
    pub hud: Entity,
    /// The aim line's drawn segments, in order from the muzzle out.
    pub aim_line: Vec<Entity>,
    pub barrel: Entity,
    /// The balls standing on the gun, one mesh each, drained as the stream
    /// fires and filled again when the round ends.
    pub magazine: Vec<Entity>,
    /// The markers on the launch pad, one per ball in flight.
    pub flight_marks: Vec<Entity>,
    /// The room's key light, dimmed when the run ends.
    pub light: Entity,
    /// A small pool of lights the impact flashes borrow from.
    pub impact_lights: Vec<Entity>,
    /// A pool the laser beams are drawn with.
    pub laser_beams: Vec<Entity>,
}
