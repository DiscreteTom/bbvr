//! The items the gallery displays, in reading order.

use super::{BallType, DeviceKind, GunType};

/// The horizontal bays of the gallery.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GallerySection {
    Balls,
    Guns,
    Devices,
}

/// One thing the player can inspect, equip, or switch in the gallery.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GalleryItem {
    Ball(BallType),
    Gun(GunType),
    Device(DeviceKind),
}

impl GalleryItem {
    pub fn all() -> Vec<Self> {
        BallType::ALL
            .into_iter()
            .map(Self::Ball)
            .chain(GunType::ALL.into_iter().map(Self::Gun))
            .chain(DeviceKind::ALL.into_iter().map(Self::Device))
            .collect()
    }

    pub const fn section(self) -> GallerySection {
        match self {
            Self::Ball(_) => GallerySection::Balls,
            Self::Gun(_) => GallerySection::Guns,
            Self::Device(_) => GallerySection::Devices,
        }
    }
}
