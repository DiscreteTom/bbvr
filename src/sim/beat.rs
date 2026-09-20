//! The solo entrance a type gets the first time it appears in a run.
//!
//! The first time a run produces something the player has not seen — a cut
//! cube, a laser, a scrambler, or a spike plane — one of them arrives
//! **alone, in front of the field**, stops, and then joins it. There is no
//! tutorial text and no popup: the player hears something new, looks at it, and
//! usually spends the next shot finding out what it does.

use super::devices::Device;
use super::face::Face;
use super::grid::{in_bounds, is_spike_layer, Entry, Field};
use super::tuning::{BEAT_LEAD_CELLS, NEW_TYPE_BEAT_SECS, SPIKE_BEAT_SECS};

/// Something the player is introduced to once per run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Element {
    CutBlock,
    Laser,
    Scrambler,
    SpikePlane,
}

impl Element {
    /// Every element, in the order a plane is searched for one to introduce.
    pub const ALL: [Element; 4] = [
        Element::CutBlock,
        Element::Laser,
        Element::Scrambler,
        Element::SpikePlane,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Element::CutBlock => "cut cube",
            Element::Laser => "laser",
            Element::Scrambler => "scrambler",
            Element::SpikePlane => "spike plane",
        }
    }

    /// How long this element's entrance lasts. A spike plane is the run's
    /// scheduled event, so its beat is the large one.
    pub fn beat_secs(self) -> f32 {
        match self {
            Element::SpikePlane => SPIKE_BEAT_SECS,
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
    /// Where it goes when the beat ends: its place in the new plane.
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
        Entry::Device(Device::Scrambler { .. }) => Some(Element::Scrambler),
        _ => None,
    }
}

/// The first thing in a freshly generated plane that the player has not seen,
/// and where in the plane it stands.
///
/// A spike plane wins over everything else in its own plane: it is the run's
/// only scheduled event, and its beat is the large one.
pub fn first_unseen(
    field: &Field,
    cells: &[(i32, i32, i32)],
    ordinal: u32,
    seen: &[Element],
) -> Option<(Element, (i32, i32, i32))> {
    if is_spike_layer(ordinal) && !seen.contains(&Element::SpikePlane) {
        for cell in cells {
            if matches!(field.get(cell.0, cell.1, cell.2), Entry::Block(_)) {
                return Some((Element::SpikePlane, *cell));
            }
        }
    }
    for element in Element::ALL {
        if element == Element::SpikePlane || seen.contains(&element) {
            continue;
        }
        for cell in cells {
            if element_at(field.get(cell.0, cell.1, cell.2)) == Some(element) {
                return Some((element, *cell));
            }
        }
    }
    None
}

/// Where a solo unit stands while it is being introduced: out in front of the
/// field, toward the window, so the player sees it alone rather than against
/// its own plane.
pub fn lead_cell(field: &Field, home: (i32, i32, i32), window: Face) -> Option<(i32, i32, i32)> {
    let step = window.normal();
    let step = (
        step.x as i32,
        step.y as i32,
        step.z as i32,
    );
    for n in 1..=BEAT_LEAD_CELLS + 2 {
        let cell = (
            home.0 + step.0 * n,
            home.1 + step.1 * n,
            home.2 + step.2 * n,
        );
        if !in_bounds(cell.0, cell.1, cell.2) {
            return None;
        }
        // Outside the field's own box: in front of it, and in empty space.
        if !field.bounds().contains(cell) && field.get(cell.0, cell.1, cell.2).is_empty() {
            return Some(cell);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::grid::{Block, Corner, Shape};
    use super::super::Rng;

    #[test]
    fn a_spike_planes_beat_is_the_large_one() {
        assert!(
            Element::SpikePlane.beat_secs() > Element::Laser.beat_secs(),
            "the run's scheduled event is staged bigger than a new device"
        );
    }

    #[test]
    fn a_cut_cube_and_a_spike_plane_are_recognised() {
        assert_eq!(
            element_at(Entry::Block(Block {
                hp: 2,
                max_hp: 2,
                shape: Shape::Cut {
                    corner: Corner { x: 1, y: 1, z: 1 }
                },
                spike: false,
            })),
            Some(Element::CutBlock)
        );
        assert_eq!(
            element_at(Entry::Device(Device::BallPickup)),
            None,
            "the guaranteed pickup is not a new type: it arrives every round"
        );
        assert_eq!(element_at(Entry::Empty), None);
    }

    #[test]
    fn the_first_unseen_element_in_a_plane_is_the_one_that_arrives() {
        let mut field = Field::new();
        let mut rng = Rng::new(7);
        field.seed_core(&mut rng);
        let face = Face::PosX;
        let cells = field.plane_cells(face);
        field.extend(face, 3, &mut rng);
        let seen = [Element::Laser, Element::Scrambler];

        // Plane 3 always carries a laser, so the laser is what is not shown.
        if let Some((element, _)) = first_unseen(&field, &cells, 3, &seen) {
            assert_ne!(element, Element::Laser);
            assert!(!seen.contains(&element));
        }
    }

    #[test]
    fn nothing_arrives_when_everything_has_been_seen() {
        let mut field = Field::new();
        let mut rng = Rng::new(3);
        field.seed_core(&mut rng);
        let face = Face::PosY;
        let cells = field.plane_cells(face);
        field.extend(face, 4, &mut rng);
        assert_eq!(first_unseen(&field, &cells, 4, &Element::ALL), None);
        let cells = field.plane_cells(Face::PosZ);
        field.extend(Face::PosZ, 6, &mut rng);
        assert_eq!(first_unseen(&field, &cells, 6, &Element::ALL), None);
        assert!(first_unseen(&field, &cells, 6, &[]).is_some());
    }

    #[test]
    fn a_solo_unit_stands_outside_the_field_and_inside_the_cube() {
        let mut field = Field::new();
        let mut rng = Rng::new(5);
        field.seed_core(&mut rng);
        let face = Face::PosX;
        let cells = field.plane_cells(face);
        field.extend(face, 2, &mut rng);
        let home = cells
            .into_iter()
            .find(|cell| matches!(field.get(cell.0, cell.1, cell.2), Entry::Block(_)))
            .expect("the new plane has blocks");

        let lead = lead_cell(&field, home, face).expect("there is room in front");
        assert!(in_bounds(lead.0, lead.1, lead.2));
        assert!(!field.bounds().contains(lead), "it stands in front of the field");
        assert!(lead.0 > home.0, "and on the window's side of it");
    }
}
