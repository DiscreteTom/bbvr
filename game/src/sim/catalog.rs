//! The items the gallery displays, in reading order.

use super::BallType;

/// One thing the player can inspect, equip, or switch in the gallery.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GalleryItem {
    Ball(BallType),
}

impl GalleryItem {
    pub fn all() -> Vec<Self> {
        BallType::ALL.into_iter().map(Self::Ball).collect()
    }
}
