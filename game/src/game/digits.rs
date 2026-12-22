//! The hit-point numbers, painted by hand.
//!
//! The engine draws text through the UI stack, which is either screen space or
//! a panel aimed at the player. A block wears its hit points on its own faces
//! instead, so a number has to be part of the container: a textured quad. This
//! module paints the texture — one small page, painted once at startup,
//! holding a cell for every value a block can wear.
//!
//! The digits are seven-segment shapes drawn as round-capped strokes rather
//! than glyphs from a font: a number is one or two digits, a value past the
//! page's range is that top value with a `+`, the shape is the one every player
//! already reads off a display, and nothing here needs a font rasteriser, an
//! asset or a glyph cache.

use std::sync::{Arc, OnceLock};

use draclyn::{RuntimeImage, RuntimeTile, SpriteTexture, TextureSampler, Vec2};

use crate::game::tuning::HP_NUMBER_CEILING;

/// A digit's box, in font units, with the origin at its top-left corner.
const DIGIT: Vec2 = Vec2::new(7.0, 12.0);
/// The gap between two marks of one number, in font units.
///
/// The ink of a stroke fades out a little over a unit past the stroke's own
/// centre, so a narrower gap lets the dark edge of one digit reach into the next
/// and a two-digit number reads as one smudge.
const GAP: f32 = 2.0;
/// How many marks a cell can hold: a two-digit value with the `+` a value past
/// the page's range wears after it.
const MARKS: usize = 3;
/// The transparent margin a cell keeps around its ink, in font units.
///
/// The vertical margin is the wider of the two: a cell is three marks across and
/// only one mark tall, so the margin at the sides has to give the digits their
/// container back without letting ink reach the edge of the cell a quad samples.
const PAD: f32 = 2.0;
const PAD_X: f32 = 1.5;
/// The mark a ball pickup wears, drawn beside the digits in the same stroke.
const PLUS: char = '+';
/// The whole marker, which is a cell of its own on every page.
const PLUS_ONE: &str = "+1";
/// The step from the pickup marker's `+` to its `1`, in font units.
///
/// The `1` is a single bar on the right of its own seven-segment box. Using
/// the ordinary two-digit advance leaves the gap between the two visible marks
/// much wider than it looks in a normal pair, so this marker gets its own tight
/// kerning while every number keeps [`GAP`].
const PLUS_ONE_STEP: f32 = 4.0;
/// One cell of the page, in font units: the widest number it holds, plus the
/// margin. Every value is drawn centred in a cell this size, so a number
/// always sits in the middle of the face that wears it.
const CELL: Vec2 = Vec2::new(
    DIGIT.x * MARKS as f32 + GAP * (MARKS - 1) as f32 + PAD_X * 2.0,
    DIGIT.y + PAD * 2.0,
);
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
/// number is one quad sampling one cell of one texture: every block in the container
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

/// The `1` worn by every menu control, painted the first time a menu needs it
/// and shared by every later screen.
static MENU_PAGE: OnceLock<NumberPage> = OnceLock::new();

/// The shared `1` tile used by floating controls.
pub fn menu_tile() -> SpriteTexture {
    MENU_PAGE.get_or_init(|| NumberPage::up_to(1)).tile(1)
}

/// The sampler every authored number page uses: level 0 only. The page already
/// anti-aliases its strokes; mip filtering a small oblique quad turns that clean
/// edge into softness.
pub fn texture_sampler() -> TextureSampler {
    TextureSampler::REPEAT_LINEAR.with_max_mip_level(0)
}

/// A number page's width over height. The page's geometry is independent of
/// the highest value it paints, so callers that only need the tile's shape do
/// not have to build a page to ask.
pub fn tile_aspect() -> f32 {
    CELL.x / CELL.y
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
    /// Two cells past the values hold the marks that are not numbers: the
    /// overflow `+` (see [`NumberPage::tile`]) and the pickup's `+1`.
    pub fn up_to(highest: i32) -> Self {
        let highest = highest.max(0);
        let cells = (highest + 1) as u32 + 2;
        let columns = (cells as f32).sqrt().ceil().max(1.0) as u32;
        let rows = cells.div_ceil(columns);
        let cell = CELL * PX_PER_UNIT;
        let size = Vec2::new(columns as f32 * cell.x, rows as f32 * cell.y);
        let mut pixels = vec![0u8; (size.x * size.y) as usize * 4];
        for value in 0..=highest {
            let origin = cell_origin(value as u32, columns, cell);
            paint_cell(&mut pixels, size, origin, &value.to_string());
        }
        let overflow = cell_origin(highest as u32 + 1, columns, cell);
        paint_cell(&mut pixels, size, overflow, &overflow_text(highest));
        let plus = cell_origin(highest as u32 + 2, columns, cell);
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
    /// A value past the page's own range wears the page's overflow mark — the
    /// top value with a `+` after it — rather than the top value itself, so a
    /// block that has outgrown the page says so instead of reading as one that
    /// has exactly the top value. The field and the page share the same ceiling.
    pub fn tile(&self, hp: i32) -> SpriteTexture {
        if hp > self.highest {
            return self.overflow();
        }
        self.cell_at(hp.clamp(0, self.highest) as u32)
    }

    /// The tile a ball pickup's `+1` samples.
    ///
    /// It is not a number, but it is painted by the same hand and lives on the
    /// same page, so every marker in the container comes from one texture.
    pub fn plus_one(&self) -> SpriteTexture {
        self.cell_at(self.highest as u32 + 2)
    }

    /// The whole page, as one tile: the texture a mesh wearing **several**
    /// numbers samples, with each number's own cell baked into its vertices.
    ///
    /// A mesh's texture transform is one per mesh, not one per face, so a mesh
    /// holding two numbers cannot ask the map for two cells — it has none to
    /// ask; the cells have to be in the vertices (see
    /// [`HpText`](crate::game::hp_text)).
    pub fn page(&self) -> SpriteTexture {
        SpriteTexture::Runtime(RuntimeTile {
            image: self.image.clone(),
            rect: (0, 0, self.image.width(), self.image.height()),
        })
    }

    /// The cell `hp` samples, as the `[min_u, min_v, max_u, max_v]` rect it
    /// covers in the page — the same rect [`NumberPage::tile`]'s texture is
    /// mapped through, ready to be baked into a vertex instead.
    pub fn tile_uvs(&self, hp: i32) -> [f32; 4] {
        let index = if hp > self.highest {
            self.highest as u32 + 1
        } else {
            hp.clamp(0, self.highest) as u32
        };
        let origin = cell_origin(index, self.columns, self.cell);
        let (width, height) = (self.image.width() as f32, self.image.height() as f32);
        [
            origin.x / width,
            origin.y / height,
            (origin.x + self.cell.x) / width,
            (origin.y + self.cell.y) / height,
        ]
    }

    /// The tile a value past the page's range wears: the top value with a `+`.
    fn overflow(&self) -> SpriteTexture {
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

/// The most hit points a block's number states.
///
/// A round's blocks arrive one hit point tougher than the round before, with no
/// ceiling, so a page holding every value the curve can produce could never be
/// finished. The read tops out instead: past this many hit points a block wears
/// this number with a `+` after it, telling the player it has outgrown the page
/// the way the colour ramp has already run out of colours.
fn highest_hp() -> i32 {
    HP_NUMBER_CEILING
}

/// The mark a value past the page's range wears: the top value with a `+`.
///
/// It is one mark wider than any value on the page, which is why a cell holds
/// space for three of them.
fn overflow_text(highest: i32) -> String {
    format!("{highest}+")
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
        let step = if text == PLUS_ONE {
            PLUS_ONE_STEP
        } else {
            DIGIT.x + GAP
        };
        let left = PAD_X + slot as f32 * step;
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
        rect_of(page.tile(value))
    }

    fn rect_of(texture: SpriteTexture) -> (u32, u32, u32, u32) {
        match texture {
            SpriteTexture::Runtime(tile) => tile.rect,
            SpriteTexture::Embedded(_) => panic!("a number comes from the page"),
        }
    }

    fn pixels_of(page: &NumberPage, value: i32) -> Vec<u8> {
        let (x, y, w, h) = cell_of(page, value);
        pixels_of_rect(page, (x, y, w, h))
    }

    fn pixels_of_rect(page: &NumberPage, (x, y, w, h): (u32, u32, u32, u32)) -> Vec<u8> {
        let width = page.image.width();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let start = ((row * width + x) * 4) as usize;
            out.extend_from_slice(&page.image.pixels()[start..start + (w * 4) as usize]);
        }
        out
    }

    #[test]
    fn the_page_holds_every_number_a_block_can_wear() {
        let page = NumberPage::build();
        assert_eq!(page.highest(), HP_NUMBER_CEILING);
        assert_ne!(
            cell_of(&page, HP_NUMBER_CEILING),
            cell_of(&page, HP_NUMBER_CEILING + 500),
            "a block past the page's top does not wear the top number itself"
        );
        assert_eq!(
            cell_of(&page, HP_NUMBER_CEILING + 500),
            cell_of(&page, HP_NUMBER_CEILING + 1),
            "every value past the page wears the same mark"
        );
    }

    /// A value past the page says so: it wears the page's `+` mark, which is its
    /// own mark — not the top number, and not the pickup's `+1` either.
    #[test]
    fn a_value_past_the_page_wears_the_top_value_with_a_plus() {
        let page = NumberPage::build();
        let overflow = cell_of(&page, page.highest() + 1);
        assert_ne!(overflow, cell_of(&page, page.highest()));
        assert_eq!(
            overflow,
            cell_of(&page, page.highest() + 500),
            "the mark is the same for every value past the page"
        );
        assert!(pixels_of(&page, page.highest() + 1)
            .chunks(4)
            .any(|p| p[3] > 0));
    }

    /// Two digits have to read as two. A stroke's ink fades out a little over a
    /// unit past its own centre, so the gap between digits must leave a clear
    /// band down the middle of the cell: without one, the dark edges of the two
    /// digits meet and the number reads as one smudge.
    #[test]
    fn two_digits_do_not_run_together() {
        let page = NumberPage::build();
        let (x, y, w, h) = cell_of(&page, 88);
        let alpha = |column: u32| -> u8 {
            (0..h)
                .map(|row| {
                    let at = ((y + row) * page.image.width() + x + column) as usize * 4 + 3;
                    page.image.pixels()[at]
                })
                .max()
                .unwrap_or(0)
        };

        let first = (0..w).find(|column| alpha(*column) > 0).expect("ink");
        let last = (0..w).rev().find(|column| alpha(*column) > 0).expect("ink");
        let clear = (first..=last).filter(|column| alpha(*column) == 0).count();
        assert!(
            clear >= 2,
            "the two digits of `88` leave only {clear} clear columns between them"
        );
    }

    /// The pickup marker is deliberately tighter than two ordinary digits:
    /// `1` is only the right-hand bar of its component box, so the general
    /// advance leaves a large visual hole after the `+`.
    #[test]
    fn the_pickup_marker_keeps_the_plus_and_one_compact_but_distinct() {
        let page = NumberPage::build();
        let (x, y, w, h) = rect_of(page.plus_one());
        let alpha = |column: u32| -> u8 {
            (0..h)
                .map(|row| {
                    let at = ((y + row) * page.image.width() + x + column) as usize * 4 + 3;
                    page.image.pixels()[at]
                })
                .max()
                .unwrap_or(0)
        };
        let first = (0..w).find(|column| alpha(*column) > 0).expect("ink");
        let last = (0..w).rev().find(|column| alpha(*column) > 0).expect("ink");
        let clear = (first..=last).filter(|column| alpha(*column) == 0).count();
        let half_unit = PX_PER_UNIT as usize / 2;
        let unit_and_a_half = PX_PER_UNIT as usize * 3 / 2;
        assert!(
            (half_unit..=unit_and_a_half).contains(&clear),
            "the pickup's `+1` leaves {clear} clear columns, which is either too tight or too wide"
        );
    }

    #[test]
    fn every_cell_has_ink_of_its_own() {
        let page = NumberPage::build();
        let mut cells: Vec<Vec<u8>> = (0..=page.highest()).map(|v| pixels_of(&page, v)).collect();
        // The marks that are not numbers: the overflow `+` and the pickup's
        // `+1`.
        cells.push(pixels_of_rect(
            &page,
            rect_of(page.tile(page.highest() + 1)),
        ));
        cells.push(pixels_of_rect(&page, rect_of(page.plus_one())));
        for (value, cell) in cells.iter().enumerate() {
            assert!(
                cell.chunks(4).any(|pixel| pixel[3] > 0),
                "cell {value} was painted as a blank cell"
            );
        }
        for (value, cell) in cells.iter().enumerate() {
            for (other, candidate) in cells.iter().enumerate().skip(value + 1) {
                assert_ne!(cell, candidate, "cells {value} and {other} look the same");
            }
        }
    }

    /// Linear filtering samples just past a cell's edge, so ink that reached
    /// the edge would smear into the number next to it.
    #[test]
    fn the_ink_stays_clear_of_the_cell_edges() {
        let page = NumberPage::build();
        let (_, _, w, h) = cell_of(&page, 0);
        // Every cell of the page: the values, the overflow `+`, and the `+1`.
        let mut rects: Vec<(u32, u32, u32, u32)> = (0..=page.highest())
            .map(|value| cell_of(&page, value))
            .collect();
        rects.push(rect_of(page.tile(page.highest() + 1)));
        rects.push(rect_of(page.plus_one()));
        for (value, rect) in rects.into_iter().enumerate() {
            let cell = pixels_of_rect(&page, rect);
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

    #[test]
    fn every_menu_reuses_one_prebuilt_number_page() {
        let first = menu_tile();
        let second = menu_tile();
        assert_eq!(
            page_key(&first),
            page_key(&second),
            "opening another menu must not paint its own number page"
        );
        assert_eq!(tile_aspect(), NumberPage::build().aspect());
    }

    #[test]
    fn authored_numbers_do_not_fall_to_a_blurred_mip() {
        assert_eq!(texture_sampler().max_mip_level, 0);
    }
}
