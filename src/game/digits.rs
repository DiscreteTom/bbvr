//! The hit-point numbers, painted by hand.
//!
//! The engine draws text through the UI stack, which is either screen space or
//! a panel aimed at the player. A block wears its hit points on its own faces
//! instead, so a number has to be part of the room: a textured quad. This
//! module paints the texture — one small page, painted once at startup,
//! holding a cell for every value a block can wear.
//!
//! The digits are seven-segment shapes drawn as round-capped strokes rather
//! than glyphs from a font: a number is one or two digits, the shape is the one
//! every player already reads off a display, and nothing here needs a font
//! rasteriser, an asset or a glyph cache.

use std::sync::Arc;

use draclyn::{RuntimeImage, RuntimeTile, SpriteTexture, Vec2};

use crate::sim::grid::layer_hit_points;
use crate::sim::tuning::GROWABLE_PLANES;

/// A digit's box, in font units, with the origin at its top-left corner.
const DIGIT: Vec2 = Vec2::new(7.0, 12.0);
/// The gap between the two digits of a two-digit number, in font units.
const GAP: f32 = 1.0;
/// The transparent margin a cell keeps around its ink, in font units.
const PAD: f32 = 2.0;
/// The mark a ball pickup wears, drawn beside the digits in the same stroke.
const PLUS: char = '+';
/// The whole marker, which is a cell of its own on every page.
const PLUS_ONE: &str = "+1";
/// One cell of the page, in font units: the widest number it holds, plus the
/// margin. Every value is drawn centred in a cell this size, so a number
/// always sits in the middle of the face that wears it.
const CELL: Vec2 = Vec2::new(DIGIT.x * 2.0 + GAP + PAD * 2.0, DIGIT.y + PAD * 2.0);
/// Pixels per font unit. The cell comes out a whole number of pixels, so a tile
/// never samples a neighbouring cell.
const PX_PER_UNIT: f32 = 8.0;
/// Half the thickness of a segment's stroke, in font units.
const STROKE: f32 = 0.85;
/// How far the dark edge around the ink reaches past the stroke, in font units.
/// A number sits on material of every colour and every brightness, so it
/// carries its own contrast rather than borrowing the block's.
const EDGE: f32 = 0.45;

const A: u8 = 1 << 0;
const B: u8 = 1 << 1;
const C: u8 = 1 << 2;
const D: u8 = 1 << 3;
const E: u8 = 1 << 4;
const F: u8 = 1 << 5;
const G: u8 = 1 << 6;

/// The seven segments, each as its two ends in the digit's own box.
const SEGMENTS: [((f32, f32), (f32, f32)); 7] = [
    ((0.5, 0.5), (DIGIT.x - 0.5, 0.5)),
    ((DIGIT.x - 0.5, 0.5), (DIGIT.x - 0.5, 6.0)),
    ((DIGIT.x - 0.5, 6.0), (DIGIT.x - 0.5, DIGIT.y - 0.5)),
    ((0.5, DIGIT.y - 0.5), (DIGIT.x - 0.5, DIGIT.y - 0.5)),
    ((0.5, 6.0), (0.5, DIGIT.y - 0.5)),
    ((0.5, 0.5), (0.5, 6.0)),
    ((0.5, 6.0), (DIGIT.x - 0.5, 6.0)),
];

/// Which of the seven segments each digit lights.
const DIGITS: [u8; 10] = [
    A | B | C | D | E | F,
    B | C,
    A | B | G | E | D,
    A | B | G | C | D,
    F | G | B | C,
    A | F | G | C | D,
    A | F | G | E | C | D,
    A | B | C,
    A | B | C | D | E | F | G,
    A | B | C | D | F | G,
];

/// Every hit-point number a block can wear, painted into one image.
///
/// The page is a grid of cells, value `n` in cell `n`, so a face showing a
/// number is one quad sampling one cell of one texture: every block in the room
/// draws from the same page, and the renderer uploads it once.
pub struct NumberPage {
    image: Arc<RuntimeImage>,
    /// One cell, in pixels.
    cell: Vec2,
    /// How many cells wide the grid is.
    columns: u32,
    /// The highest value the page holds a cell for.
    highest: i32,
}

impl NumberPage {
    /// Paint the page: one cell per value a block can be generated with, or
    /// worn down to on its way there.
    pub fn build() -> Self {
        Self::up_to(highest_hp())
    }

    /// Paint a page holding every value from zero to `highest`.
    ///
    /// The hit-point numbers want the page a block's whole life can need; a
    /// counter wants the page its own range can need. Both are the same page.
    /// One cell past the values holds the pickup's `+1`.
    pub fn up_to(highest: i32) -> Self {
        let highest = highest.max(0);
        let cells = (highest + 1) as u32 + 1;
        let columns = (cells as f32).sqrt().ceil().max(1.0) as u32;
        let rows = cells.div_ceil(columns);
        let cell = CELL * PX_PER_UNIT;
        let size = Vec2::new(columns as f32 * cell.x, rows as f32 * cell.y);
        let mut pixels = vec![0u8; (size.x * size.y) as usize * 4];
        for value in 0..=highest {
            let origin = cell_origin(value as u32, columns, cell);
            paint_cell(&mut pixels, size, origin, &value.to_string());
        }
        let plus = cell_origin(highest as u32 + 1, columns, cell);
        paint_cell(&mut pixels, size, plus, PLUS_ONE);
        let image = Arc::new(
            RuntimeImage::new(size.x as u32, size.y as u32, pixels)
                .expect("the page is sized to the pixels it was given"),
        );
        Self {
            image,
            cell,
            columns,
            highest,
        }
    }

    /// The tile a face wearing `hp` samples.
    ///
    /// A value past the page's own range is clipped to it. The page holds every
    /// value the hit-point curve can produce, so this only bounds a number
    /// written by hand somewhere else.
    pub fn tile(&self, hp: i32) -> SpriteTexture {
        self.cell_at(hp.clamp(0, self.highest) as u32)
    }

    /// The tile a ball pickup's `+1` samples.
    ///
    /// It is not a number, but it is painted by the same hand and lives on the
    /// same page, so every marker in the room comes from one texture.
    pub fn plus_one(&self) -> SpriteTexture {
        self.cell_at(self.highest as u32 + 1)
    }

    /// The tile holding the `index`th cell of the page.
    fn cell_at(&self, index: u32) -> SpriteTexture {
        let rect = cell_origin(index, self.columns, self.cell);
        SpriteTexture::Runtime(RuntimeTile {
            image: self.image.clone(),
            rect: (
                rect.x as u32,
                rect.y as u32,
                self.cell.x as u32,
                self.cell.y as u32,
            ),
        })
    }

    /// The width of one cell over its height, so a quad wearing a number can be
    /// cut to the shape the ink was drawn in.
    pub fn aspect(&self) -> f32 {
        self.cell.x / self.cell.y
    }

    /// The highest value the page holds a cell for.
    pub fn highest(&self) -> i32 {
        self.highest
    }
}

/// Where a cell's top-left corner is, in pixels into the page.
fn cell_origin(index: u32, columns: u32, cell: Vec2) -> Vec2 {
    Vec2::new(
        (index % columns) as f32 * cell.x,
        (index / columns) as f32 * cell.y,
    )
}

/// The most hit points a block can be generated with.
///
/// The plane ordinal decides a block's hit points, and a spike plane doubles
/// what its ordinal would otherwise give, so the worst case is the last plane
/// the inner room has room for. One ordinal of slack covers the seed core
/// having an ordinal of its own. A block tougher than this would have no number
/// to wear, so this bound and the room's capacity move together.
fn highest_hp() -> i32 {
    (1..=GROWABLE_PLANES + 1)
        .map(layer_hit_points)
        .max()
        .unwrap_or(1)
}

/// Paint one cell, with its top-left corner `origin` pixels into the page.
fn paint_cell(pixels: &mut [u8], page: Vec2, origin: Vec2, text: &str) {
    let cell = CELL * PX_PER_UNIT;
    let strokes = strokes_of(text);

    for y in 0..cell.y as u32 {
        for x in 0..cell.x as u32 {
            let point = (Vec2::new(x as f32, y as f32) + Vec2::splat(0.5)) / PX_PER_UNIT;
            let nearest = strokes.iter().fold(f32::MAX, |nearest, (from, to)| {
                nearest.min(segment_distance(point, *from, *to))
            });
            // One pixel of anti-aliasing on each side of the stroke, and the
            // ink's own brightness rising from the dark edge into the white.
            let ink = ((STROKE - nearest) * PX_PER_UNIT + 0.5).clamp(0.0, 1.0);
            let edge = ((STROKE + EDGE - nearest) * PX_PER_UNIT + 0.5).clamp(0.0, 1.0);
            if edge <= 0.0 {
                continue;
            }
            let level = (ink / edge * 255.0).round() as u8;
            let at = ((origin.y as u32 + y) * page.x as u32 + origin.x as u32 + x) as usize * 4;
            pixels[at] = level;
            pixels[at + 1] = level;
            pixels[at + 2] = level;
            pixels[at + 3] = (edge * 255.0).round() as u8;
        }
    }
}

/// The strokes a mark is drawn with, in its cell's own units and centred in it.
///
/// Digits are the seven-segment shapes the whole game reads numbers off; `+` is
/// the one other mark, and it is drawn in the same stroke so a pickup's `+1`
/// belongs to the same hand as the numbers around it.
fn strokes_of(text: &str) -> Vec<(Vec2, Vec2)> {
    let mut strokes = Vec::new();
    for (slot, mark) in text.chars().enumerate() {
        let left = PAD + slot as f32 * (DIGIT.x + GAP);
        if mark == PLUS {
            let middle = DIGIT.y * 0.5;
            let across = DIGIT.x * 0.5;
            strokes.push((
                Vec2::new(left + 0.5, PAD + middle),
                Vec2::new(left + DIGIT.x - 0.5, PAD + middle),
            ));
            strokes.push((
                Vec2::new(left + across, PAD + middle - across),
                Vec2::new(left + across, PAD + middle + across),
            ));
            continue;
        }
        let digit = mark.to_digit(10).unwrap_or(0) as usize;
        for (index, (from, to)) in SEGMENTS.iter().enumerate() {
            if DIGITS[digit] & (1 << index) == 0 {
                continue;
            }
            strokes.push((
                Vec2::new(left + from.0, PAD + from.1),
                Vec2::new(left + to.0, PAD + to.1),
            ));
        }
    }
    // The ink is what gets centred, not the digit's box: a lone `1` is one bar
    // at the right edge of its own box, and a number that hugged one side of a
    // face would read as a mistake.
    let (min, max) = strokes
        .iter()
        .fold((f32::MAX, f32::MIN), |(min, max), (from, to)| {
            (min.min(from.x).min(to.x), max.max(from.x).max(to.x))
        });
    let shift = CELL.x * 0.5 - (min + max) * 0.5;
    for (from, to) in &mut strokes {
        from.x += shift;
        to.x += shift;
    }
    strokes
}

/// The distance from a point to a line segment.
fn segment_distance(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let along = to - from;
    let length_squared = along.length_squared();
    if length_squared <= f32::EPSILON {
        return point.distance(from);
    }
    let t = ((point - from).dot(along) / length_squared).clamp(0.0, 1.0);
    point.distance(from + along * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::page_key;

    fn cell_of(page: &NumberPage, value: i32) -> (u32, u32, u32, u32) {
        match page.tile(value) {
            SpriteTexture::Runtime(tile) => tile.rect,
            SpriteTexture::Embedded(_) => panic!("a number comes from the page"),
        }
    }

    fn pixels_of(page: &NumberPage, value: i32) -> Vec<u8> {
        let (x, y, w, h) = cell_of(page, value);
        let width = page.image.width();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let start = ((row * width + x) * 4) as usize;
            out.extend_from_slice(&page.image.pixels()[start..start + (w * 4) as usize]);
        }
        out
    }

    #[test]
    fn the_page_holds_a_cell_for_every_value_a_block_can_wear() {
        let page = NumberPage::build();
        let worn = (1..=GROWABLE_PLANES + 1).map(layer_hit_points);
        for hp in worn {
            assert!(
                hp <= page.highest(),
                "a block generated with {hp} hit points has no number to wear"
            );
        }
    }

    #[test]
    fn every_number_has_ink_of_its_own() {
        let page = NumberPage::build();
        let cells: Vec<Vec<u8>> = (0..=page.highest()).map(|v| pixels_of(&page, v)).collect();
        for (value, cell) in cells.iter().enumerate() {
            assert!(
                cell.chunks(4).any(|pixel| pixel[3] > 0),
                "{value} was painted as a blank cell"
            );
        }
        for (value, cell) in cells.iter().enumerate() {
            for (other, candidate) in cells.iter().enumerate().skip(value + 1) {
                assert_ne!(cell, candidate, "{value} and {other} look the same");
            }
        }
    }

    /// Linear filtering samples just past a cell's edge, so ink that reached
    /// the edge would smear into the number next to it.
    #[test]
    fn the_ink_stays_clear_of_the_cell_edges() {
        let page = NumberPage::build();
        let (_, _, w, h) = cell_of(&page, 0);
        for value in 0..=page.highest() {
            let cell = pixels_of(&page, value);
            let border = |x: u32, y: u32| cell[((y * w + x) * 4 + 3) as usize];
            for x in 0..w {
                assert_eq!(border(x, 0), 0, "{value} touched its cell's top edge");
                assert_eq!(border(x, h - 1), 0, "{value} touched its cell's bottom");
            }
            for y in 0..h {
                assert_eq!(border(0, y), 0, "{value} touched its cell's left edge");
                assert_eq!(border(w - 1, y), 0, "{value} touched its cell's right");
            }
        }
    }

    #[test]
    fn every_number_is_one_tile_of_one_page() {
        let page = NumberPage::build();
        let keys: Vec<u64> = (0..=page.highest())
            .map(|value| page_key(&page.tile(value)))
            .collect();
        assert!(
            keys.iter().all(|key| *key == keys[0]),
            "the renderer would upload one texture per number: {keys:?}"
        );
        assert!(
            page.aspect() > 0.5 && page.aspect() < 2.0,
            "a number's cell should not be a sliver: {}",
            page.aspect()
        );
    }
}
