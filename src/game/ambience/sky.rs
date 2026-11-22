//! A deterministic star field inside a solid black sky shell.

use draclyn::{Color, CullMode, Mesh3D, MeshVertex, Sphere3D, Vec3};

use crate::game::tuning::{
    STAR_COUNT, STAR_DIM, STAR_SIZE_MAX, STAR_SIZE_MIN, STAR_SKY_RADIUS, STAR_SKY_SHELL_RADIUS,
};

const SALT_LONGITUDE: u32 = 0x68bc_21eb;
const SALT_SIZE: u32 = 0x9e37_79b9;
const SALT_BRIGHTNESS: u32 = 0x85eb_ca6b;

/// An unlit black sphere seen from inside. This is not a lighting environment;
/// it is a geometric backdrop that guarantees the eye sees black even if the
/// renderer's sky/environment pass contributes a lifted background.
pub(super) fn shell() -> Mesh3D {
    Mesh3D::sphere_with(
        Sphere3D::new(STAR_SKY_SHELL_RADIUS).segments(32, 16),
        Color::BLACK,
    )
    .unlit()
    .cull_mode(CullMode::Front)
}

/// One mesh holds every star as a tiny sphere-facing quad. The camera stands
/// inside the mesh, so the quads read as dots at a wide range of sizes without
/// one draw or one particle slot per star.
pub(super) fn stars() -> Mesh3D {
    let mut vertices = Vec::with_capacity(STAR_COUNT * 4);
    let mut indices = Vec::with_capacity(STAR_COUNT * 6);

    for star in 0..STAR_COUNT {
        let z = unit(hash(star as u32 + SALT_LONGITUDE)) * 2.0 - 1.0;
        let angle =
            unit(hash((star as u32).wrapping_mul(37) + SALT_LONGITUDE)) * std::f32::consts::TAU;
        let ring = (1.0 - z * z).sqrt();
        let direction = Vec3::new(ring * angle.cos(), z, ring * angle.sin());
        let tangent = direction
            .cross(if direction.y.abs() < 0.9 {
                Vec3::Y
            } else {
                Vec3::X
            })
            .normalize_or_zero();
        let bitangent = direction.cross(tangent);

        // Square the random value so small stars are common and large ones are
        // occasional, like the scattered points in the reference art.
        let size_t = unit(hash((star as u32).wrapping_mul(53) + SALT_SIZE));
        let size = STAR_SIZE_MIN + (STAR_SIZE_MAX - STAR_SIZE_MIN) * size_t * size_t;
        let brightness = STAR_DIM
            + (1.0 - STAR_DIM) * unit(hash((star as u32).wrapping_mul(71) + SALT_BRIGHTNESS));
        let centre = direction * STAR_SKY_RADIUS;
        let base = vertices.len() as u32;

        for (u, v) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let position = centre + tangent * (u * size) + bitangent * (v * size);
            let mut vertex = MeshVertex::new(
                position.to_array(),
                (-direction).to_array(),
                [(u + 1.0) * 0.5, (v + 1.0) * 0.5],
                [tangent.x, tangent.y, tangent.z, 1.0],
            );
            vertex.color = [brightness, brightness, brightness, 1.0];
            vertices.push(vertex);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    Mesh3D::new(vertices, indices, Color::WHITE)
        .unlit()
        .two_sided()
}

fn hash(mut value: u32) -> u32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^ (value >> 16)
}

fn unit(value: u32) -> f32 {
    value as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shell_is_black_unlit_and_seen_from_inside() {
        let shell = shell();
        assert_eq!(shell.color, Color::BLACK);
        assert!(shell.unlit);
        assert_eq!(shell.cull_mode, CullMode::Front);
        assert!(
            shell
                .vertices
                .iter()
                .all(
                    |vertex| (Vec3::from_array(vertex.position).length() - STAR_SKY_SHELL_RADIUS)
                        .abs()
                        < 1e-4
                ),
            "the shell encloses every star without clipping the room"
        );
        assert!(STAR_SKY_SHELL_RADIUS > STAR_SKY_RADIUS);
    }

    #[test]
    fn every_star_is_a_small_quad_at_the_sky_radius() {
        let mesh = stars();
        assert_eq!(mesh.vertices.len(), STAR_COUNT * 4);
        assert_eq!(mesh.indices.len(), STAR_COUNT * 6);
        assert!(mesh.unlit);
        assert_eq!(mesh.cull_mode, CullMode::Disabled);

        for star in mesh.vertices.chunks_exact(4) {
            let distances: Vec<f32> = star
                .iter()
                .map(|vertex| Vec3::from_array(vertex.position).length())
                .collect();
            assert!(
                distances
                    .iter()
                    .all(|distance| (*distance - STAR_SKY_RADIUS).abs() <= STAR_SIZE_MAX * 2.0),
                "a star left its sky shell: {distances:?}"
            );
            assert!(
                star.iter().all(|vertex| vertex.color[0] == vertex.color[1]
                    && vertex.color[1] == vertex.color[2]
                    && vertex.color[3] == 1.0
                    && (STAR_DIM..=1.0).contains(&vertex.color[0])),
                "stars stay in the dim-to-white range"
            );
        }
    }

    #[test]
    fn the_star_sizes_are_varied() {
        let mesh = stars();
        let edge = |star: &[MeshVertex]| {
            Vec3::from_array(star[0].position).distance(Vec3::from_array(star[1].position))
        };
        let first = edge(&mesh.vertices[..4]);
        let varied = mesh
            .vertices
            .chunks_exact(4)
            .any(|star| (edge(star) - first).abs() > 1e-4);
        assert!(varied, "the stars should not share one size");
    }
}
