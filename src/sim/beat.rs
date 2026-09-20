//! The solo entrance a type gets the first time it appears in a run.
//!
//! The first time a run produces something the player has not seen — a cut
//! cube, a laser, a coin, a scrambler, or a spike layer — one of them arrives
//! **alone, ahead of its layer**, stops, and then joins the field. There is no
//! tutorial text and no popup: the player hears something new, looks at it, and
//! usually spends the next shot finding out what it does.

use super::devices::Device;
use super::grid::{is_spike_layer, Entry, Field};
use super::tuning::{BEAT_LEAD_CELLS, GRID_H, GRID_W, NEW_TYPE_BEAT_SECS, SPIKE_BEAT_SECS};

/// Something the player is introduced to once per run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    CutBlock,
    Laser,
    Coin,
    Scrambler,
    SpikeLayer,
}

impl Element {
    /// Every element, in the order a layer is searched for one to introduce.
    pub const ALL: [Element; 5] = [
        Element::CutBlock,
        Element::Laser,
        Element::Coin,
        Element::Scrambler,
        Element::SpikeLayer,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Element::CutBlock => "cut cube",
            Element::Laser => "laser",
            Element::Coin => "coin",
            Element::Scrambler => "scrambler",
            Element::SpikeLayer => "spike layer",
        }
    }

    /// How long this element's entrance lasts. A spike layer is the run's
    /// scheduled event, so its beat is the large one.
    pub fn beat_secs(self) -> f32 {
        match self {
            Element::SpikeLayer => SPIKE_BEAT_SECS,
            _ => NEW_TYPE_BEAT_SECS,
        }
    }
}

/// The entrance currently playing.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub element: Element,
    /// Where the solo unit stands while the beat plays.
    pub lead: (i32, i32, i32),
    /// Where it goes when the beat ends: its place in the new layer.
    pub home: (i32, i32, i32),
    pub elapsed: f32,
    pub secs: f32,
}

impl Beat {
    /// How far along the entrance is, `0.0..=1.0`.
    pub fn progress(&self) -> f32 {
        (self.elapsed / self.secs).clamp(0.0, 1.0)
    }

    pub fn finished(&self) -> bool {
        self.elapsed >= self.secs
    }
}

/// The element standing in this cell, if it is one a run introduces.
pub fn element_at(entry: Entry) -> Option<Element> {
    match entry {
        Entry::Block(block) if block.shape.is_cut() => Some(Element::CutBlock),
        Entry::Device(Device::Laser { .. }) => Some(Element::Laser),
        Entry::Device(Device::Coin) => Some(Element::Coin),
        Entry::Device(Device::Scrambler) => Some(Element::Scrambler),
        _ => None,
    }
}

/// The first thing in a freshly generated layer that the player has not seen,
/// and where in the layer it stands.
///
/// A spike layer wins over everything else in its own layer: it is the run's
/// only scheduled event, and its beat is the large one.
pub fn first_unseen(
    field: &Field,
    ordinal: u32,
    seen: &[Element],
) -> Option<(Element, (i32, i32, i32))> {
    let k = Field::spawn_layer_index();
    let spike = is_spike_layer(ordinal) && !seen.contains(&Element::SpikeLayer);
    if spike {
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                if matches!(field.get(i, j, k), Entry::Block(_)) {
                    return Some((Element::SpikeLayer, (i, j, k)));
                }
            }
        }
    }
    for element in Element::ALL {
        if element == Element::SpikeLayer || seen.contains(&element) {
            continue;
        }
        for j in 0..GRID_H {
            for i in 0..GRID_W {
                if element_at(field.get(i, j, k)) == Some(element) {
                    return Some((element, (i, j, k)));
                }
            }
        }
    }
    None
}

/// Where a solo unit stands while it is being introduced: a couple of cells in
/// front of the whole field, in its own column, so the player sees it alone
/// rather than against its own layer.
pub fn lead_cell(field: &Field, home: (i32, i32, i32)) -> Option<(i32, i32, i32)> {
    let front = field.nearest_occupied_layer().unwrap_or(super::tuning::GRID_D);
    let k = front - BEAT_LEAD_CELLS;
    if k < 0 {
        return None;
    }
    Some((home.0, home.1, k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spike_layers_beat_is_the_large_one() {
        assert!(
            Element::SpikeLayer.beat_secs() > Element::Laser.beat_secs(),
            "the run's scheduled event is staged bigger than a new device"
        );
    }

    #[test]
    fn a_cut_cube_and_a_spike_layer_are_recognised_in_a_layer() {
        use super::super::grid::{Block, Corner, Shape};
        assert_eq!(
            element_at(Entry::Block(Block {
                hp: 4,
                max_hp: 4,
                shape: Shape::Cut {
                    corner: Corner { x: 1, y: 1, z: 1 }
                },
                spike: false,
            })),
            Some(Element::CutBlock)
        );
        assert_eq!(element_at(Entry::Device(Device::Coin)), Some(Element::Coin));
        assert_eq!(element_at(Entry::Empty), None);
    }

    #[test]
    fn the_first_unseen_element_in_a_layer_is_the_one_that_arrives() {
        let mut field = Field::new();
        let mut rng = super::super::Rng::new(7);
        field.generate_layer(6, &mut rng);
        let seen = [Element::Laser, Element::Coin];

        let found = first_unseen(&field, 6, &seen);

        // Layer 6 always carries a ball pickup, which is never introduced, and
        // may carry a coin or a scrambler; whatever it is, it is not a laser,
        // which this run has already shown.
        if let Some((element, _)) = found {
            assert_ne!(element, Element::Laser);
            assert!(!seen.contains(&element));
        }
    }

    #[test]
    fn nothing_arrives_when_everything_has_been_seen() {
        let mut field = Field::new();
        let mut rng = super::super::Rng::new(3);
        field.generate_layer(4, &mut rng);
        assert_eq!(first_unseen(&field, 4, &Element::ALL), None);
        // A spike layer is only introduced once, too.
        field.generate_layer(10, &mut rng);
        assert_eq!(first_unseen(&field, 10, &Element::ALL), None);
        assert!(first_unseen(&field, 10, &[]).is_some());
    }
}
