//! Typed, build-time translations.
//!
//! `assets/strings.i18n.csv` is the source of truth. `draclyn assets` generates
//! [`Key`] and its exhaustive locale match into `crate::assets::strings`; this
//! module adds only the game-specific choices that a CSV cell cannot express,
//! such as selecting an item-specific key or splitting a clock into fields.

use draclyn::ecs::prelude::World;
use draclyn::{I18n, I18nKey};

pub use crate::assets::strings::Key;
use crate::sim::options::{Foveation, Language};
use crate::sim::{BallType, DeviceKind, GalleryItem, GunType};

/// The language the interface is speaking: the resource the engine keeps, or the
/// default until one is set.
pub fn language_of(world: &World) -> Language {
    world
        .get_resource::<I18n<Language>>()
        .map(|i18n| i18n.locale())
        .unwrap_or_default()
}

/// A key's text in the world's current language.
///
/// Labels that wear a [`Translated`](draclyn::Translated) key are spawned with
/// this, so a panel is right the frame it appears rather than the frame after;
/// the engine then keeps it right from there.
pub fn tr(world: &World, key: Key) -> String {
    key.tr(language_of(world)).into_owned()
}

/// The run line's round and clock, with the seconds split for stable
/// zero-padding without requiring a formatter in the generated CSV module.
pub fn readout(round: u32, secs: u32) -> Key {
    Key::Readout {
        round,
        minutes: secs / 60,
        second_tens: (secs % 60) / 10,
        second_ones: secs % 10,
    }
}

/// A score total, with a round gain when the current round has one.
pub fn score_stat(standing: u64, gain: u64, round: bool) -> Key {
    if round {
        Key::ScoreGain { standing, gain }
    } else {
        Key::ScoreTotal { standing }
    }
}

/// A smashed-block total, with a round gain when the current round has one.
pub fn smashed_stat(standing: u64, gain: u64, round: bool) -> Key {
    if round {
        Key::SmashedGain { standing, gain }
    } else {
        Key::SmashedTotal { standing }
    }
}

/// A ball's diameter, speed and weight as the gallery reads them.
pub fn gallery_ball_stats(ball: BallType) -> Key {
    let speed_x10 = (ball.speed() * 10.0).round() as u32;
    let weight_x10 = (ball.weight() * 10.0).round() as u32;
    Key::GalleryBallStats {
        diameter_mm: (ball.diameter() * 1000.0).round() as u32,
        speed_whole: speed_x10 / 10,
        speed_tenth: speed_x10 % 10,
        weight_whole: weight_x10 / 10,
        weight_tenth: weight_x10 % 10,
    }
}

pub fn ball_unlocked(ball: BallType) -> Key {
    match ball {
        BallType::Standard => Key::BallUnlockedWhiteBall,
        BallType::Pebble => Key::BallUnlockedPebble,
        BallType::Drift => Key::BallUnlockedDrift,
        BallType::Dart => Key::BallUnlockedDart,
        BallType::Bb => Key::BallUnlockedBb,
        BallType::Draclyn => Key::BallUnlockedDraclyn,
    }
}

pub fn gallery_name(item: GalleryItem) -> Key {
    match item {
        GalleryItem::Ball(BallType::Standard) => Key::GalleryNameWhiteBall,
        GalleryItem::Ball(BallType::Pebble) => Key::GalleryNamePebble,
        GalleryItem::Ball(BallType::Drift) => Key::GalleryNameDrift,
        GalleryItem::Ball(BallType::Dart) => Key::GalleryNameDart,
        GalleryItem::Ball(BallType::Bb) => Key::GalleryNameBb,
        GalleryItem::Ball(BallType::Draclyn) => Key::GalleryNameDraclynBall,
        GalleryItem::Gun(GunType::Standard) => Key::GalleryNameStandardGun,
        GalleryItem::Gun(GunType::Draclyn) => Key::GalleryNameDraclynGun,
        GalleryItem::Device(DeviceKind::Pickup) => Key::GalleryNamePickup,
        GalleryItem::Device(DeviceKind::Laser) => Key::GalleryNameLaser,
        GalleryItem::Device(DeviceKind::Scrambler) => Key::GalleryNameScrambler,
        GalleryItem::Device(DeviceKind::Golden) => Key::GalleryNameGolden,
    }
}

pub fn gallery_description(item: GalleryItem) -> Key {
    match item {
        GalleryItem::Ball(BallType::Standard) => Key::GalleryDescriptionWhiteBall,
        GalleryItem::Ball(BallType::Pebble) => Key::GalleryDescriptionPebble,
        GalleryItem::Ball(BallType::Drift) => Key::GalleryDescriptionDrift,
        GalleryItem::Ball(BallType::Dart) => Key::GalleryDescriptionDart,
        GalleryItem::Ball(BallType::Bb) => Key::GalleryDescriptionBb,
        GalleryItem::Ball(BallType::Draclyn) => Key::GalleryDescriptionDraclynBall,
        GalleryItem::Gun(GunType::Standard) => Key::GalleryDescriptionStandardGun,
        GalleryItem::Gun(GunType::Draclyn) => Key::GalleryDescriptionDraclynGun,
        GalleryItem::Device(DeviceKind::Pickup) => Key::GalleryDescriptionPickup,
        GalleryItem::Device(DeviceKind::Laser) => Key::GalleryDescriptionLaser,
        GalleryItem::Device(DeviceKind::Scrambler) => Key::GalleryDescriptionScrambler,
        GalleryItem::Device(DeviceKind::Golden) => Key::GalleryDescriptionGolden,
    }
}

pub fn gallery_locked_description(item: GalleryItem) -> Key {
    match item {
        GalleryItem::Ball(BallType::Standard) => Key::GalleryLockedWhiteBall,
        GalleryItem::Ball(BallType::Pebble) => Key::GalleryLockedPebble,
        GalleryItem::Ball(BallType::Drift) => Key::GalleryLockedDrift,
        GalleryItem::Ball(BallType::Dart) => Key::GalleryLockedDart,
        GalleryItem::Ball(BallType::Bb) => Key::GalleryLockedBb,
        GalleryItem::Ball(BallType::Draclyn) => Key::GalleryLockedDraclynBall,
        GalleryItem::Gun(GunType::Standard) => Key::GalleryLockedStandardGun,
        GalleryItem::Gun(GunType::Draclyn) => Key::GalleryLockedDraclynGun,
        GalleryItem::Device(DeviceKind::Pickup) => Key::GalleryLockedPickup,
        GalleryItem::Device(DeviceKind::Laser) => Key::GalleryLockedLaser,
        GalleryItem::Device(DeviceKind::Scrambler) => Key::GalleryLockedScrambler,
        GalleryItem::Device(DeviceKind::Golden) => Key::GalleryLockedGolden,
    }
}

pub fn language_name(language: Language) -> Key {
    match language {
        Language::En => Key::LanguageEnglish,
        Language::Zh => Key::LanguageChinese,
        Language::Ru => Key::LanguageRussian,
        Language::Es => Key::LanguageSpanish,
        Language::Pt => Key::LanguagePortuguese,
        Language::Ja => Key::LanguageJapanese,
        Language::Ko => Key::LanguageKorean,
        Language::De => Key::LanguageGerman,
        Language::It => Key::LanguageItalian,
    }
}

pub fn foveation_name(value: Foveation) -> Key {
    match value {
        Foveation::Disabled => Key::FoveationDisabled,
        Foveation::Low => Key::FoveationLow,
        Foveation::Medium => Key::FoveationMedium,
        Foveation::High => Key::FoveationHigh,
    }
}

#[cfg(test)]
mod tests;
