//! Block meshes: a plain cube, and a cube with one corner sliced off.
//!
//! Shape is a gameplay property, so it has to be readable before the player can
//! read anything else about a block. A sliced block is drawn as what it is — a
//! cube missing a corner, with a flat slanted face where the corner was — so
//! the silhouette says that this line will not come back the way the player
//! expects it to.

use draclyn::{Color, Mesh3D, MeshVertex, Vec3};

use crate::sim::grid::{Corner, Shape};

/// The mesh for a block of this shape, centred on its cell.
pub fn block_mesh(side: f32, color: Color, shape: Shape) -> Mesh3D {
    match shape {
        Shape::Full => Mesh3D::cube(side, color),
        Shape::Cut { corner } => sliced_cube(side, color, corner),
    }
}

/// A cube with one corner cut away by a plane through the three corners next to
/// it: three faces still meet at right angles, and one flat face cuts across
/// them.
fn sliced_cube(side: f32, color: Color, corner: Corner) -> Mesh3D {
    let half = side * 0.5;
    let cut = [corner.x, corner.y, corner.z];
    let point = |signs: [i8; 3]| {
        Vec3::new(
            signs[0] as f32 * half,
            signs[1] as f32 * half,
            signs[2] as f32 * half,
        )
    };

    let mut faces: Vec<Vec<[i8; 3]>> = Vec::new();
    for axis in 0..3 {
        for side_sign in [-1i8, 1] {
            // The four corners of this face, in the order they run around it.
            let quad: Vec<[i8; 3]> = match axis {
                0 => vec![
                    [side_sign, -1, -1],
                    [side_sign, 1, -1],
                    [side_sign, 1, 1],
                    [side_sign, -1, 1],
                ],
                1 => vec![
                    [-1, side_sign, -1],
                    [1, side_sign, -1],
                    [1, side_sign, 1],
                    [-1, side_sign, 1],
                ],
                _ => vec![
                    [-1, -1, side_sign],
                    [1, -1, side_sign],
                    [1, 1, side_sign],
                    [-1, 1, side_sign],
                ],
            };
            if side_sign == cut[axis] {
                // The slice took this face's own corner with it, so what is
                // left of the face is the triangle through the other three.
                faces.push(quad.into_iter().filter(|at| *at != cut).collect());
            } else {
                faces.push(quad);
            }
        }
    }
    // The face the slice left behind.
    let mut slant = Vec::new();
    for axis in 0..3 {
        let mut neighbour = cut;
        neighbour[axis] = -neighbour[axis];
        slant.push(neighbour);
    }
    faces.push(slant);

    let mut mesh = Mesh3D::new(Vec::new(), Vec::new(), color);
    for face in faces {
        let corners: Vec<Vec3> = face.iter().map(|signs| point(*signs)).collect();
        for step in 1..corners.len() - 1 {
            push_triangle(&mut mesh, corners[0], corners[step], corners[step + 1]);
        }
    }
    mesh
}

/// Add one triangle, wound so its normal faces away from the block's centre.
///
/// The block is convex and sits on the origin, so a face's outward direction is
/// simply the direction its own centre lies in.
fn push_triangle(mesh: &mut Mesh3D, a: Vec3, b: Vec3, c: Vec3) {
    let centre = (a + b + c) / 3.0;
    let (b, c) = if (b - a).cross(c - a).dot(centre) < 0.0 {
        (c, b)
    } else {
        (b, c)
    };
    let normal = (b - a).cross(c - a).normalize_or_zero();
    let base = mesh.vertices.len() as u32;
    for corner in [a, b, c] {
        mesh.vertices.push(MeshVertex::new(
            corner.to_array(),
            normal.to_array(),
            [0.0, 0.0],
            [1.0, 0.0, 0.0, 1.0],
        ));
    }
    mesh.indices.extend([base, base + 1, base + 2]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertices(mesh: &Mesh3D) -> Vec<Vec3> {
        mesh.vertices
            .iter()
            .map(|vertex| Vec3::from(vertex.position))
            .collect()
    }

    fn every_corner() -> Vec<Corner> {
        let mut corners = Vec::new();
        for x in [-1i8, 1] {
            for y in [-1i8, 1] {
                for z in [-1i8, 1] {
                    corners.push(Corner { x, y, z });
                }
            }
        }
        corners
    }

    #[test]
    fn a_full_cube_is_still_a_cube() {
        let mesh = block_mesh(0.3, Color::WHITE, Shape::Full);
        assert_eq!(mesh.vertices.len(), 24);
        assert_eq!(mesh.indices.len(), 36);
    }

    #[test]
    fn a_sliced_cube_loses_the_corner_it_was_cut_at() {
        let corner = Corner { x: 1, y: -1, z: 1 };
        let side = 0.3;
        let mesh = block_mesh(side, Color::WHITE, Shape::Cut { corner });

        // Three whole faces, three turned into triangles, and the slant.
        assert_eq!(mesh.indices.len() / 3, 10, "ten triangles");

        let away = Vec3::new(corner.x as f32, corner.y as f32, corner.z as f32) * (side * 0.5);
        assert!(
            !vertices(&mesh).iter().any(|v| v.distance(away) < 1e-4),
            "the corner the slice took is gone from the mesh"
        );
    }

    #[test]
    fn a_sliced_cube_wears_the_slanted_face_it_was_given() {
        for corner in every_corner() {
            let mesh = block_mesh(0.3, Color::WHITE, Shape::Cut { corner });
            // `slant_normal` points into the block; a mesh's face points out of
            // it, which is the same direction the cut corner lies in.
            let wanted = -corner.slant_normal();
            let facing = mesh
                .vertices
                .iter()
                .filter(|vertex| Vec3::from(vertex.normal).dot(wanted) > 0.999)
                .count();
            assert_eq!(
                facing, 3,
                "the slanted triangle's own three vertices face the way it was cut ({corner:?})"
            );
        }
    }

    #[test]
    fn every_sliced_mesh_stays_inside_its_own_cell() {
        let side = 0.3;
        for corner in every_corner() {
            let mesh = block_mesh(side, Color::WHITE, Shape::Cut { corner });
            for vertex in vertices(&mesh) {
                assert!(
                    vertex.abs().max_element() <= side * 0.5 + 1e-4,
                    "a sliced block pokes out of its cell at {vertex:?}"
                );
            }
        }
    }
}
