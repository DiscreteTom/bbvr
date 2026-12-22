//! Deterministic transparent circuit-board tile for the VR floor.

use draclyn::RuntimeImage;

/// One square circuit cell. The background is transparent; the geometry tiles
/// this page and supplies the distance fade, so the pattern never repeats its
/// brightness falloff with the texture.
pub(super) fn texture(size: u32) -> RuntimeImage {
    let size = size.max(64);
    let mut pixels = vec![0u8; (size * size * 4) as usize];

    draw_grid(&mut pixels, size);
    draw_chips(&mut pixels, size);
    for trace in 0..14u32 {
        draw_trace(&mut pixels, size, trace);
    }

    RuntimeImage::new(size, size, pixels).expect("the circuit tile is RGBA8")
}

fn draw_grid(pixels: &mut [u8], size: u32) {
    let minor = (size / 8).max(2);
    for at in (0..size).step_by(minor as usize) {
        line(pixels, size, at, 0, at, size - 1, 1.0, [24, 96, 140], 82);
        line(pixels, size, 0, at, size - 1, at, 1.0, [24, 96, 140], 82);
    }

    let quarter = size / 4;
    for at in (0..size).step_by(quarter as usize) {
        line(pixels, size, at, 0, at, size - 1, 2.0, [55, 188, 232], 170);
        line(pixels, size, 0, at, size - 1, at, 2.0, [55, 188, 232], 170);
    }

    // Every cell closes cleanly against its neighbour without making its edge
    // the brightest thing in the pattern.
    rect(pixels, size, 0, 0, size, 1, [30, 110, 155], 74);
    rect(pixels, size, 0, size - 1, size, 1, [30, 110, 155], 74);
    rect(pixels, size, 0, 0, 1, size, [30, 110, 155], 74);
    rect(pixels, size, size - 1, 0, 1, size, [30, 110, 155], 74);
}

fn draw_chips(pixels: &mut [u8], size: u32) {
    let chips = [
        (9, 9, 18, 13),
        (66, 12, 18, 14),
        (13, 67, 16, 16),
        (68, 68, 15, 13),
    ];
    for (index, (cx, cy, width, height)) in chips.into_iter().enumerate() {
        let x = cx * size / 100;
        let y = cy * size / 100;
        let width = width * size / 100;
        let height = height * size / 100;
        rect(pixels, size, x, y, width, height, [8, 36, 62], 105);
        outline(pixels, size, x, y, width, height, 1.4, [68, 196, 232], 185);

        let pins = 4 + index % 3;
        for pin in 0..pins {
            let px = x + 3 + pin as u32 * width.saturating_sub(6) / pins.max(1) as u32;
            rect(
                pixels,
                size,
                px,
                y.saturating_sub(3),
                1,
                3,
                [98, 225, 250],
                180,
            );
            rect(pixels, size, px, y + height, 1, 3, [98, 225, 250], 180);
        }
    }
}

fn draw_trace(pixels: &mut [u8], size: u32, trace: u32) {
    let step = (size / 32).max(4);
    let mut x = ((hash(trace * 7 + 3) % 27) + 2) * step;
    let mut y = ((hash(trace * 13 + 11) % 27) + 2) * step;
    let horizontal = trace.is_multiple_of(2);

    for segment in 0..4 {
        let length = (2 + hash(trace * 31 + segment) % 6) * step;
        let (to_x, to_y) = if (segment % 2 == 0) == horizontal {
            ((x + length).min(size - step), y)
        } else {
            (x, (y + length).min(size - step))
        };
        if trace.is_multiple_of(3) {
            line(pixels, size, x, y, to_x, to_y, 4.0, [22, 126, 174], 55);
        }
        line(pixels, size, x, y, to_x, to_y, 1.25, [88, 211, 244], 190);
        pad(pixels, size, to_x, to_y, [130, 239, 255], 205);
        x = to_x;
        y = to_y;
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

fn pad(pixels: &mut [u8], size: u32, x: u32, y: u32, color: [u8; 3], alpha: u8) {
    let radius = (size / 256).max(1);
    for oy in -(radius as i32)..=radius as i32 {
        for ox in -(radius as i32)..=radius as i32 {
            blend(pixels, size, x as i32 + ox, y as i32 + oy, color, alpha);
        }
    }
}

fn blend(pixels: &mut [u8], size: u32, x: i32, y: i32, color: [u8; 3], alpha: u8) {
    if x < 0 || y < 0 || x >= size as i32 || y >= size as i32 {
        return;
    }
    let at = (y as usize * size as usize + x as usize) * 4;
    let source_alpha = alpha as f32 / 255.0;
    let destination_alpha = pixels[at + 3] as f32 / 255.0;
    let output_alpha = source_alpha + destination_alpha * (1.0 - source_alpha);
    if output_alpha > 0.0 {
        for channel in 0..3 {
            let source = color[channel] as f32;
            let destination = pixels[at + channel] as f32;
            pixels[at + channel] = ((source * source_alpha
                + destination * destination_alpha * (1.0 - source_alpha))
                / output_alpha)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    pixels[at + 3] = (output_alpha * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_floor_page_is_a_transparent_square_circuit_tile() {
        let image = texture(256);
        assert_eq!((image.width(), image.height()), (256, 256));
        assert_eq!(
            image.pixel(3, 3)[3],
            0,
            "empty board space lets the black room through"
        );

        let transparent = (0..256)
            .flat_map(|y| (0..256).map(move |x| (x, y)))
            .filter(|(x, y)| image.pixel(*x, *y)[3] == 0)
            .count();
        assert!(
            transparent > 256 * 256 / 2,
            "the circuit should be sparse detail, not an opaque blue sheet"
        );
        assert!(
            image
                .pixels()
                .chunks_exact(4)
                .any(|pixel| pixel[3] > 150 && pixel[2] > 180),
            "the tile should still carry bright cyan traces"
        );
    }

    #[test]
    fn the_tile_edges_are_drawn_for_a_seamless_grid() {
        let image = texture(128);
        assert!(image.pixel(0, 64)[3] > 0);
        assert!(image.pixel(127, 64)[3] > 0);
        assert!(image.pixel(64, 0)[3] > 0);
        assert!(image.pixel(64, 127)[3] > 0);
    }
}
