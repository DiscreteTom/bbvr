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
/// which also covers a whole round of new blocks arriving without any special
/// case.
#[derive(Resource, Default)]
pub struct Views {
    pub cells: Vec<Option<Entity>>,
    pub snapshot: Vec<Entry>,
    pub initialized: bool,
    /// How many times the field's own drawing has been brought up to date. The
    /// view's readers that draw *from* the field — the hit-point numbers — watch
    /// this to know when the blocks they read have changed, which is one number
    /// rather than a walk of the container.
    pub version: u64,
}

impl Views {
    pub fn resize(&mut self, len: usize) {
        self.cells = vec![None; len];
        self.snapshot = vec![Entry::Empty; len];
        self.version = self.version.wrapping_add(1);
    }

    /// Forget every tracked entity. The caller despawns them.
    pub fn forget(&mut self) {
        self.cells.clear();
        self.snapshot.clear();
        self.initialized = false;
        self.version = self.version.wrapping_add(1);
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
            armed: true,
            head: Vec3::new(0.0, super::tuning::EYE_HEIGHT, 0.0),
        }
    }
}

/// Which hand the player keeps the gun in.
///
/// The gun stays in this hand through runs and menus, whether or not the hand is
/// holding the cube. The other hand's trigger takes it, so a player who wants
/// the gun on the other side pulls that trigger once and acts on the next pull.
#[derive(Resource)]
pub struct PreferredHand(pub XrHand);

impl Default for PreferredHand {
    fn default() -> Self {
        Self(XrHand::Right)
    }
}

/// The small cube that marks where the hand not holding the gun is.
///
/// It is drawn from the controller's grip pose and carries no collider: it is a
/// position cue, not something a ball, laser or menu ray can strike.
#[derive(Resource, Clone, Copy)]
pub struct OffHandMarker(pub Entity);

/// Where the cube container is, and whether a hand is holding it.
#[derive(Resource, Clone, Copy)]
pub struct CubePose {
    /// Where the cube's centre is, in play space.
    pub translation: Vec3,
    /// How the cube is turned. The grid inside stays axis-aligned: this is the
    /// whole of "the player can turn the container".
    pub rotation: Quat,
    /// Where the cube goes back to when it is recentred and there is no head to
    /// put it in front of: the play space's own default spot.
    pub home: Vec3,
    /// The hand holding the cube, if one is.
    pub grab: Option<Grab>,
}

/// A hand's hold on the cube: where the cube was relative to the hand when it
/// was taken. Only the hand's translation carries the cube; its rotation is
/// ignored while the container is held.
#[derive(Clone, Copy, Debug)]
pub struct Grab {
    pub hand: XrHand,
    pub offset_translation: Vec3,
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

/// How the container's own space is being moved through the play space, this frame.
///
/// A ball flying home has left the container, and the flight back to the gun is
/// measured in the play space, not the container's own: the player works the container
/// with a hand or a stick, and a container that slides and turns under a ball would
/// drag it off its line — a player spinning the container can outrun a ball, and a
/// ball that cannot catch up never comes home. Taking that motion out of the
/// flight (see the game's `rules::fly_home`) needs where the container is now and
/// where it was the frame before, which is what this keeps.
#[derive(Resource, Clone, Copy, Default)]
pub struct ContainerMotion {
    /// Where the container sat this frame and the frame before it, and the seconds
    /// between the two. The first frame has nothing to compare against, so its
    /// motion reads as standing still.
    prev: Option<CubePose>,
    now: Option<CubePose>,
    dt: f32,
}

impl ContainerMotion {
    /// Note where the container is this frame, once a frame, from the system that
    /// places it.
    pub fn record(&mut self, pose: CubePose, dt: f32) {
        self.prev = self.now;
        self.now = Some(pose);
        self.dt = dt;
    }

    /// Note that the container jumped here rather than moved. A recentre puts the
    /// container back in front of the player without the player ever working it, and
    /// an instant jump must not read as the container flying through the play space.
    pub fn settle(&mut self, pose: CubePose) {
        self.prev = Some(pose);
        self.now = Some(pose);
    }

    /// How fast the container's space is moving, in the play space, at the local
    /// point `at`: metres per second. Zero while the container stands still, and
    /// until two frames have been recorded.
    pub fn velocity_at(&self, at: Vec3) -> Vec3 {
        let (Some(now), Some(prev)) = (self.now, self.prev) else {
            return Vec3::ZERO;
        };
        if self.dt <= 0.0 {
            return Vec3::ZERO;
        }
        ((now.rotation * at + now.translation) - (prev.rotation * at + prev.translation)) / self.dt
    }
}

/// The tracked head pose the XR renderer and game systems read.
///
/// The host preview has its own [`PreviewCamera`](PreviewCamera) so it can
/// follow one eye without moving the head pose XR composes its eye views from.
#[derive(Component)]
pub struct HeadCamera;

/// The host renderer's camera for the desktop preview window.
#[derive(Component)]
pub struct PreviewCamera;

/// Root of the cube container: everything the simulation owns is parented to it.
#[derive(Component)]
pub struct CubeRoot;

/// Root of the gun, positioned from [`Aim`] every frame.
#[derive(Component)]
pub struct GunRoot;

/// A panel standing in for the run: the main menu, a screen opened from it, or
/// the summary at the end of a run.
///
/// It is what the fade calls the *panel* view (see [`super::fade`]): the
/// panel's share of the frame is put on every one of these as a subtree, and the
/// run wears what is left of it.
#[derive(Component)]
pub struct PanelRoot;

/// The barrel that recoils when the gun hand is struck.
#[derive(Component)]
pub struct GunBarrel {
    pub rest: Vec3,
    pub tip_z: f32,
}

/// How far the barrel is pushed back, where `0..=1` is its whole travel. The
/// moments the gun hand feels — each ball leaving the muzzle, a ball coming
/// home and a collected pickup — set it, and it decays back to nothing (see
/// [`super::haptics`], which owns those moments).
#[derive(Resource, Default)]
pub struct Recoil(pub f32);

/// Everything the view spawns once and then drives by entity.
#[derive(Resource, Clone)]
pub struct RigRefs {
    pub origin: Entity,
    /// The tracked head anchor. Game systems read this as the player's eye
    /// centre; the desktop window has a separate [`PreviewCamera`] entity.
    pub camera: Entity,
    pub gun: Entity,
    /// The aim line's drawn segments, in order from the muzzle out.
    pub aim_line: Vec<Entity>,
    pub barrel: Entity,
    /// The cube container: its root, and the parts of each of its six faces.
    pub cube: super::spawn::CubeParts,
    /// The container's own collision: the six slabs the physics world bounces balls
    /// off, one per face.
    pub cage: super::physics::ContainerCage,
    /// The cube's key light, dimmed when the run ends.
    pub light: Entity,
    /// A small pool the impact flashes are drawn from.
    pub impact_flashes: Vec<Entity>,
    /// A pool the laser beams are drawn with.
    pub laser_beams: Vec<Entity>,
}
