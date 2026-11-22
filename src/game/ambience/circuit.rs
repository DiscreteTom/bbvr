//! Deterministic procedural circuit-board texture for the VR floor.

use draclyn::RuntimeImage;

/// A deep blue field, a fine processor grid, orthogonal traces with pads and
/// vias, chip outlines, and a few large concentric scan rings under the player.
pub(super) fn texture(size: u32) -> RuntimeImage {
    let size = size.max(64);
    let mut pixels = vec![0u8; (size * size * 4) as usize];
    let center = size as f32 * 0.5;

    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - center) / center;
            let dy = (y as f32 + 0.5 - center) / center;
            let radius = (dx * dx + dy * dy).sqrt().min(1.0);
            let glow = (1.0 - radius).powf(1.7);
            let color = [
                (4.0 + glow * 9.0) as u8,
                (9.0 + glow * 20.0) as u8,
                (20.0 + glow * 36.0) as u8,
                255,
            ];
            put(&mut pixels, size, x, y, color);
        }
    }

    let minor = (size / 24).max(8);
    for at in (0..size).step_by(minor as usize) {
        line(
            &mut pixels,
            size,
            at,
            0,
            at,
            size - 1,
            3.0,
            [26, 83, 117],
            62,
        );
        line(
            &mut pixels,
            size,
            0,
            at,
            size - 1,
            at,
            3.0,
            [26, 83, 117],
            62,
        );
    }
    let major = size / 8;
    for at in (0..size).step_by(major as usize) {
        line(
            &mut pixels,
            size,
            at,
            0,
            at,
            size - 1,
            8.0,
            [18, 107, 155],
            70,
        );
        line(
            &mut pixels,
            size,
            0,
            at,
            size - 1,
            at,
            8.0,
            [18, 107, 155],
            70,
        );
        line(
            &mut pixels,
            size,
            at,
            0,
            at,
            size - 1,
            1.4,
            [89, 213, 246],
            160,
        );
        line(
            &mut pixels,
            size,
            0,
            at,
            size - 1,
            at,
            1.4,
            [89, 213, 246],
            160,
        );
    }

    for (radius, width) in [
        (0.16, 1.2),
        (0.19, 3.0),
        (0.265, 1.2),
        (0.35, 3.0),
        (0.37, 1.2),
        (0.48, 1.6),
    ] {
        circle(
            &mut pixels,
            size,
            center,
            center,
            size as f32 * radius,
            width,
            [80, 201, 240],
            155,
        );
    }

    let chips = [
        (20, 18, 22, 15),
        (67, 13, 14, 20),
        (15, 70, 18, 13),
        (75, 73, 12, 12),
        (42, 38, 16, 10),
        (38, 61, 23, 8),
    ];
    for (index, (cx, cy, width, height)) in chips.into_iter().enumerate() {
        let x = cx * size / 100;
        let y = cy * size / 100;
        let width = width * size / 100;
        let height = height * size / 100;
        rect(&mut pixels, size, x, y, width, height, [7, 22, 43], 225);
        outline(
            &mut pixels,
            size,
            x,
            y,
            width,
            height,
            2.0,
            [78, 194, 225],
            205,
        );
        let pins = 6 + index % 3;
        for pin in 0..pins {
            let px = x + 5 + pin as u32 * width.saturating_sub(10) / pins.max(1) as u32;
            rect(
                &mut pixels,
                size,
                px,
                y.saturating_sub(5),
                2,
                5,
                [76, 202, 235],
                190,
            );
            rect(&mut pixels, size, px, y + height, 2, 5, [76, 202, 235], 190);
        }
    }

    for trace in 0..30u32 {
        trace_line(&mut pixels, size, trace);
    }

    RuntimeImage::new(size, size, pixels).expect("the circuit floor is RGBA8")
}

fn trace_line(pixels: &mut [u8], size: u32, trace: u32) {
    let step = (size / 32).max(4);
    let mut x = ((hash(trace * 7 + 3) % 29) + 2) * step;
    let mut y = ((hash(trace * 13 + 11) % 29) + 2) * step;
    let horizontal = trace.is_multiple_of(2);
    for segment in 0..5 {
        let length = (2 + hash(trace * 31 + segment) % 8) * step;
        let (to_x, to_y) = if (segment % 2 == 0) == horizontal {
            ((x + length).min(size - step), y)
        } else {
            (x, (y + length).min(size - step))
        };
        if trace.is_multiple_of(3) {
            line(pixels, size, x, y, to_x, to_y, 7.0, [20, 112, 164], 65);
        }
        line(pixels, size, x, y, to_x, to_y, 1.6, [87, 212, 244], 210);
        x = to_x;
        y = to_y;
        if segment % 2 == 1 {
            let next_x = (x + (hash(trace + segment) % 4 + 1) * step).min(size - step);
            let next_y = (y + (hash(trace * 5 + segment) % 4 + 1) * step).min(size - step);
            line(pixels, size, x, y, next_x, next_y, 1.2, [54, 157, 211], 145);
        }
    }
}

fn hash(mut value: u32) -> u32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^ (value >> 16)
}

#[allow(clippy::too_many_arguments)]
fn line(
    pixels: &mut [u8],
    size: u32,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    width: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let steps = x1.abs_diff(x0).max(y1.abs_diff(y0)).max(1);
    let half = (width * 0.5).max(0.5) as i32;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let x = (x0 as f32 + (x1 as f32 - x0 as f32) * t).round() as i32;
        let y = (y0 as f32 + (y1 as f32 - y0 as f32) * t).round() as i32;
        for oy in -half..=half {
            for ox in -half..=half {
                blend(pixels, size, x + ox, y + oy, color, alpha);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn rect(
    pixels: &mut [u8],
    size: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    color: [u8; 3],
    alpha: u8,
) {
    for py in y..(y + height).min(size) {
        for px in x..(x + width).min(size) {
            blend(pixels, size, px as i32, py as i32, color, alpha);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn outline(
    pixels: &mut [u8],
    size: u32,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    stroke: f32,
    color: [u8; 3],
    alpha: u8,
) {
    line(pixels, size, x, y, x + width, y, stroke, color, alpha);
    line(
        pixels,
        size,
        x,
        y + height,
        x + width,
        y + height,
        stroke,
        color,
        alpha,
    );
    line(pixels, size, x, y, x, y + height, stroke, color, alpha);
    line(
        pixels,
        size,
        x + width,
        y,
        x + width,
        y + height,
        stroke,
        color,
        alpha,
    );
}

#[allow(clippy::too_many_arguments)]
fn circle(
    pixels: &mut [u8],
    size: u32,
    cx: f32,
    cy: f32,
    radius: f32,
    width: f32,
    color: [u8; 3],
    alpha: u8,
) {
    let steps = (radius * std::f32::consts::TAU * 1.5) as usize;
    let half = (width * 0.5).max(0.5) as i32;
    for step in 0..steps {
        let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
        let x = (cx + angle.cos() * radius).round() as i32;
        let y = (cy + angle.sin() * radius).round() as i32;
        for oy in -half..=half {
            for ox in -half..=half {
                blend(pixels, size, x + ox, y + oy, color, alpha);
            }
        }
    }
}

fn put(pixels: &mut [u8], size: u32, x: u32, y: u32, color: [u8; 4]) {
    let at = (y as usize * size as usize + x as usize) * 4;
    pixels[at..at + 4].copy_from_slice(&color);
}

fn blend(pixels: &mut [u8], size: u32, x: i32, y: i32, color: [u8; 3], alpha: u8) {
    if x < 0 || y < 0 || x >= size as i32 || y >= size as i32 {
        return;
    }
    let at = (y as usize * size as usize + x as usize) * 4;
    let a = alpha as u16;
    let keep = 255 - a;
    for channel in 0..3 {
        pixels[at + channel] =
            ((pixels[at + channel] as u16 * keep + color[channel] as u16 * a) / 255) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_floor_texture_carries_circuit_stripes_and_nodes() {
        let image = texture(256);
        assert_eq!(image.width(), 256);
        assert_eq!(image.height(), 256);
        assert_eq!(image.pixel(17, 17)[3], 255, "the floor is opaque in VR");

        let major = 256 / 8;
        let on_grid = image.pixel(major, 19);
        let off_grid = image.pixel(major + major / 2, 19);
        let brightness = |pixel: [u8; 4]| pixel[0] as u32 + pixel[1] as u32 + pixel[2] as u32;
        assert!(
            brightness(on_grid) > brightness(off_grid) + 80,
            "the processor grid should be visibly brighter than the field"
        );
        assert!(
            (0..256).any(|x| {
                (0..256).any(|y| {
                    let pixel = image.pixel(x, y);
                    pixel[2] > 180 && pixel[1] > 120
                })
            }),
            "the floor should contain bright cyan traces"
        );
    }
}
