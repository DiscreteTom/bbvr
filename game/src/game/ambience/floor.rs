//! The tiled, distance-faded circuit floor.
//!
//! One transparent square is uploaded once and every cell samples that same
//! page with `0..1` UVs. Tiling through geometry rather than a repeating UV
//! stream keeps the result identical on the desktop and every XR backend,
//! including backends that clamp material pages.

use std::sync::Arc;

use draclyn::{Color, Mesh3D, MeshVertex, RuntimeImage, RuntimeTile, Vec2};

use super::super::tuning::{
    CIRCUIT_FLOOR_FADE_END, CIRCUIT_FLOOR_FADE_START, CIRCUIT_FLOOR_FAR_LIGHT, CIRCUIT_FLOOR_SIZE,
    CIRCUIT_FLOOR_TILES_PER_EDGE,
};

pub(super) fn mesh(image: Arc<RuntimeImage>) -> Mesh3D {
    let tile_size = CIRCUIT_FLOOR_SIZE / CIRCUIT_FLOOR_TILES_PER_EDGE as f32;
    let half = CIRCUIT_FLOOR_SIZE * 0.5;
    let cells = CIRCUIT_FLOOR_TILES_PER_EDGE * CIRCUIT_FLOOR_TILES_PER_EDGE;
    let mut vertices = Vec::with_capacity(cells * 4);
    let mut indices = Vec::with_capacity(cells * 6);

    for row in 0..CIRCUIT_FLOOR_TILES_PER_EDGE {
        for column in 0..CIRCUIT_FLOOR_TILES_PER_EDGE {
            let x0 = -half + column as f32 * tile_size;
            let x1 = x0 + tile_size;
            let z0 = -half + row as f32 * tile_size;
            let z1 = z0 + tile_size;
            let base = vertices.len() as u32;
            for (x, z, u, v) in [
                (x0, z0, 0.0, 0.0),
                (x1, z0, 1.0, 0.0),
                (x0, z1, 0.0, 1.0),
                (x1, z1, 1.0, 1.0),
            ] {
                vertices.push(MeshVertex {
                    position: [x, 0.0, z],
                    normal: [0.0, 1.0, 0.0],
                    uv: [u, v],
                    tangent: [1.0, 0.0, 0.0, -1.0],
                    color: fade_at(x, z),
                    ..Default::default()
                });
            }
            // Counter-clockwise seen from +Y, matching `Mesh3D::plane`.
            indices.extend_from_slice(&[base, base + 2, base + 1]);
            indices.extend_from_slice(&[base + 1, base + 2, base + 3]);
        }
    }

    Mesh3D::new(vertices, indices, Color::WHITE)
        .textured(RuntimeTile::whole(image))
        .blended()
        .unlit()
}

fn fade_at(x: f32, z: f32) -> [f32; 4] {
    let distance = Vec2::new(x, z).length();
    let t = ((distance - CIRCUIT_FLOOR_FADE_START)
        / (CIRCUIT_FLOOR_FADE_END - CIRCUIT_FLOOR_FADE_START))
        .clamp(0.0, 1.0);
    let alpha = (1.0 - t).powf(1.35);
    let light = CIRCUIT_FLOOR_FAR_LIGHT + (1.0 - CIRCUIT_FLOOR_FAR_LIGHT) * (1.0 - t);
    [light, light, light, alpha]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faded_vertices_darken_and_become_transparent_together() {
        let near = fade_at(0.0, 0.0);
        let middle = fade_at(
            (CIRCUIT_FLOOR_FADE_START + CIRCUIT_FLOOR_FADE_END) * 0.5,
            0.0,
        );
        let far = fade_at(CIRCUIT_FLOOR_FADE_END, 0.0);
        assert_eq!(near, [1.0, 1.0, 1.0, 1.0]);
        assert!(middle[0] < near[0] && middle[0] > far[0]);
        assert!(middle[3] < near[3] && middle[3] > far[3]);
        assert_eq!(far[..3], [CIRCUIT_FLOOR_FAR_LIGHT; 3]);
        assert_eq!(far[3], 0.0);
    }
}
