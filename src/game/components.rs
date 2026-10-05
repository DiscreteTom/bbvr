//! Components and resources the view layer owns.

use draclyn::ecs::prelude::{Component, Entity, Resource};
use draclyn::{Quat, Vec3, XrHand};

use crate::sim::{Entry, Sim};

/// The running simulation. The whole game state lives here.
#[derive(Resource)]
pub struct Game(pub Sim);

/// Which entity draws which cell, and what that cell held last time we looked.
///
/// Keeping the previous contents means one linear pass re-syncs the whole cube,
/// which also covers a whole new plane arriving without any special case.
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

    /// Forget every tracked entity. The caller despawns them.
    pub fn forget(&mut self) {
        self.cells.clear();
        self.snapshot.clear();
        self.initialized = false;
    }
}

/// Where the gun is and what it is pointing at, in both spaces.
///
/// The gun lives in the player's hand, so its pose is a world one; the
/// simulation only ever thinks in the cube's own space, so the same shot is
/// kept here twice.
#[derive(Resource)]
pub struct Aim {
    /// World position the ball leaves from.
    pub muzzle: Vec3,
    /// World direction the gun is pointing, normalized.
    pub dir: Vec3,
    /// The same muzzle in the cube's own space.
    pub local_muzzle: Vec3,
    /// The same direction in the cube's own space.
    pub local_dir: Vec3,
    /// True when a real headset or controller is driving the view.
    pub tracked: bool,
    /// True when the gun is in the player's hand and can fire.
    pub armed: bool,
    /// Where the player's head is this frame, in world space.
    pub head: Vec3,
}

impl Default for Aim {
    fn default() -> Self {
        let muzzle = Vec3::new(0.0, 1.50, -0.35);
        Self {
            muzzle,
            dir: Vec3::NEG_Z,
            local_muzzle: muzzle - super::tuning::CUBE_HOME,
            local_dir: Vec3::NEG_Z,
            tracked: false,
            armed: true,
            head: Vec3::new(0.0, super::tuning::EYE_HEIGHT, 0.0),
        }
    }
}

/// Which hand the player keeps the gun in.
///
/// The gun is in this hand unless the hand is busy holding the cube, in which
/// case it passes to the other one. The A / X button swaps it, so a player who
/// wants the gun on the other side is one press away from it.
#[derive(Resource)]
pub struct PreferredHand(pub XrHand);

impl Default for PreferredHand {
    fn default() -> Self {
        Self(XrHand::Right)
    }
}

/// Where the cube room is, and whether a hand is holding it.
#[derive(Resource, Clone, Copy)]
pub struct CubePose {
    /// Where the cube's centre is, in play space.
    pub translation: Vec3,
    /// How the cube is turned. The grid inside stays axis-aligned: this is the
    /// whole of "the player can turn the room".
    pub rotation: Quat,
    /// Where the cube goes back to when it is put down and recentred.
    pub home: Vec3,
    /// The hand holding the cube, if one is.
    pub grab: Option<Grab>,
}

/// A hand's hold on the cube: where the cube was, expressed in the hand's own
/// frame, so the cube turns and moves exactly as the hand does.
#[derive(Clone, Copy, Debug)]
pub struct Grab {
    pub hand: XrHand,
    pub offset_translation: Vec3,
    pub offset_rotation: Quat,
}

impl Default for CubePose {
    fn default() -> Self {
        Self {
            translation: super::tuning::CUBE_HOME,
            rotation: Quat::from_rotation_y(0.35),
            home: super::tuning::CUBE_HOME,
            grab: None,
        }
    }
}

impl CubePose {
    /// A point in the cube's own space, in the player's play space.
    pub fn to_world(&self, local: Vec3) -> Vec3 {
        self.translation + self.rotation * local
    }

    /// A point in the play space, in the cube's own space.
    pub fn to_local(&self, world: Vec3) -> Vec3 {
        self.rotation.inverse() * (world - self.translation)
    }

    /// The pose the play-space **rig** wears when the cube is kept in its own
    /// space: the inverse of where the cube would sit in the play space.
    ///
    /// The game keeps the cube at the origin and hands the player's frame this
    /// pose instead of moving the physical world into the play space. A base
    /// that moves makes every static body's world pose stale, and the sync
    /// rewrite that follows is O(static bodies) every frame; moving the rig
    /// leaves the whole field untouched and costs one `Transform`.
    pub fn rig(&self) -> (Vec3, Quat) {
        let rotation = self.rotation.inverse();
        (rotation * -self.translation, rotation)
    }
}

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
            pitch: -0.22,
            pos: Vec3::new(0.0, super::tuning::EYE_HEIGHT, 0.0),
        }
    }
}

/// The camera the engine drives when a headset is present.
#[derive(Component)]
pub struct HeadCamera;

/// Root of the cube room: everything the simulation owns is parented to it.
#[derive(Component)]
pub struct CubeRoot;

/// Root of the gun, positioned from [`Aim`] every frame.
#[derive(Component)]
pub struct GunRoot;

/// The barrel that recoils a little each time the ball connects.
#[derive(Component)]
pub struct GunBarrel;

/// How much time the barrel spends pushed back after a shot.
#[derive(Resource, Default)]
pub struct Recoil(pub f32);

/// Everything the view spawns once and then drives by entity.
#[derive(Resource, Clone)]
pub struct RigRefs {
    pub origin: Entity,
    pub camera: Entity,
    pub gun: Entity,
    /// The aim line's drawn segments, in order from the muzzle out.
    pub aim_line: Vec<Entity>,
    pub barrel: Entity,
    /// The cube room: its root, and the parts of each of its six faces.
    pub cube: super::spawn::CubeParts,
    /// The room's own collision: the six slabs the physics world bounces balls
    /// off, one per face.
    pub cage: super::physics::RoomCage,
    /// The cube's key light, dimmed when the run ends.
    pub light: Entity,
    /// A small pool of lights the impact flashes borrow from.
    pub impact_lights: Vec<Entity>,
    /// A pool the laser beams are drawn with.
    pub laser_beams: Vec<Entity>,
}
