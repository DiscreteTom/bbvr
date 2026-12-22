//! The six faces of the cube container.
//!
//! Exactly one face is open at a time: the window. It is the face the player
//! shot through this round. Balls pass through the window in both directions
//! and bounce off the other five, from inside and from outside alike.

use glam::Vec3;

use super::tuning::CUBE_HALF;

/// One face of the cube, named by the axis it is perpendicular to and the side
/// of the cube it lies on.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Face {
    PosX,
    NegX,
    PosY,
    NegY,
    PosZ,
    NegZ,
}

impl Face {
    /// Every face, in a fixed order so ties resolve the same way every time.
    pub const ALL: [Face; 6] = [
        Face::PosX,
        Face::NegX,
        Face::PosY,
        Face::NegY,
        Face::PosZ,
        Face::NegZ,
    ];

    pub fn axis(self) -> usize {
        match self {
            Face::PosX | Face::NegX => 0,
            Face::PosY | Face::NegY => 1,
            Face::PosZ | Face::NegZ => 2,
        }
    }

    /// `1` on the positive side of the cube, `-1` on the negative one.
    pub fn sign(self) -> i32 {
        match self {
            Face::PosX | Face::PosY | Face::PosZ => 1,
            _ => -1,
        }
    }

    pub fn normal(self) -> Vec3 {
        let mut normal = Vec3::ZERO;
        normal[self.axis()] = self.sign() as f32;
        normal
    }

    pub fn opposite(self) -> Face {
        Face::from_axis_sign(self.axis(), -self.sign())
    }

    pub fn from_axis_sign(axis: usize, sign: i32) -> Face {
        let positive = sign > 0;
        match axis {
            0 if positive => Face::PosX,
            0 => Face::NegX,
            1 if positive => Face::PosY,
            1 => Face::NegY,
            2 if positive => Face::PosZ,
            _ => Face::NegZ,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Face::PosX => "+X",
            Face::NegX => "-X",
            Face::PosY => "+Y",
            Face::NegY => "-Y",
            Face::PosZ => "+Z",
            Face::NegZ => "-Z",
        }
    }

    /// Which face a point is in front of: the one its largest offset from the
    /// cube's centre lies along.
    ///
    /// This is how the window is chosen. The gun is outside the cube, so the
    /// face it is standing in front of is the face it is shooting at, and the
    /// player turns the cube to change it.
    pub fn facing(from: Vec3) -> Face {
        let offset = from.abs();
        let axis = if offset.x >= offset.y && offset.x >= offset.z {
            0
        } else if offset.y >= offset.z {
            1
        } else {
            2
        };
        Face::from_axis_sign(axis, if from[axis] < 0.0 { -1 } else { 1 })
    }

    /// Whether a point lies inside the cube.
    pub fn contains_point(at: Vec3) -> bool {
        at.abs().max_element() <= CUBE_HALF
    }

    /// The face a ray enters the cube through, and how far along the ray that
    /// happens. `None` when the ray never reaches the cube.
    pub fn entered_by(origin: Vec3, dir: Vec3) -> Option<(Face, f32)> {
        let mut enter: f32 = f32::NEG_INFINITY;
        let mut exit: f32 = f32::INFINITY;
        let mut axis = 0usize;
        let mut sign = 1i32;
        for a in 0..3 {
            let o = origin[a];
            let d = dir[a];
            if d.abs() < 1e-6 {
                if o.abs() > CUBE_HALF {
                    return None;
                }
                continue;
            }
            let t1 = (-CUBE_HALF - o) / d;
            let t2 = (CUBE_HALF - o) / d;
            let (near, far) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
            if near > enter {
                enter = near;
                axis = a;
                // The near plane is the low one when the ray is travelling up.
                sign = if d > 0.0 { -1 } else { 1 };
            }
            exit = exit.min(far);
        }
        if enter > exit || exit <= 0.0 || enter.is_nan() {
            return None;
        }
        if enter < 0.0 {
            // The origin is already inside: there is no face to enter through.
            return None;
        }
        Some((Face::from_axis_sign(axis, sign), enter))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: f32 = CUBE_HALF;

    #[test]
    fn the_face_a_point_stands_in_front_of_is_the_one_it_aims_at() {
        assert_eq!(Face::facing(Vec3::new(2.0, 0.1, -0.1)), Face::PosX);
        assert_eq!(Face::facing(Vec3::new(-0.2, 0.0, -3.0)), Face::NegZ);
        assert_eq!(Face::facing(Vec3::new(0.1, -0.6, 0.2)), Face::NegY);
        assert_eq!(Face::facing(Vec3::ZERO), Face::PosX, "a tie is stable");
    }

    #[test]
    fn opposite_faces_face_each_other() {
        for face in Face::ALL {
            assert_eq!(face.opposite().opposite(), face);
            assert_eq!(face.normal(), -face.opposite().normal());
        }
    }

    #[test]
    fn a_ray_enters_through_the_face_it_is_heading_at() {
        let (face, t) = Face::entered_by(Vec3::new(0.0, 0.0, -H - 0.5), Vec3::Z).unwrap();
        assert_eq!(face, Face::NegZ);
        assert!((t - 0.5).abs() < 1e-5, "and it has 0.5 m to travel: {t}");

        let (face, _) = Face::entered_by(Vec3::new(-H - 0.4, 0.0, 0.0), Vec3::X).unwrap();
        assert_eq!(face, Face::NegX);

        let (face, _) = Face::entered_by(Vec3::new(2.0, 0.1, -0.1), -Vec3::X).unwrap();
        assert_eq!(face, Face::PosX);
    }

    #[test]
    fn a_ray_that_misses_or_leaves_the_cube_enters_nothing() {
        assert_eq!(
            Face::entered_by(Vec3::new(0.0, 0.0, -H - 0.5), -Vec3::Z),
            None,
            "a ray pointing away from the cube never enters it"
        );
        assert_eq!(
            Face::entered_by(Vec3::new(0.0, H + 0.4, -H - 0.5), Vec3::Z),
            None,
            "a ray that passes the cube by never enters it"
        );
        assert_eq!(
            Face::entered_by(Vec3::new(0.0, 0.0, 0.0), Vec3::Z),
            None,
            "a ray that starts inside has no face to enter through"
        );
    }
}
