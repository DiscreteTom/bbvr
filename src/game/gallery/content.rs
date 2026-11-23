//! Gallery item state, descriptions, and actions.

use draclyn::ecs::prelude::World;
use draclyn::I18nKey;

use crate::game::components::Game;
use crate::game::i18n::Key;
use crate::game::meta::{flush, Meta};
use crate::sim::options::Language;
use crate::sim::{BallType, DeviceKind, GalleryItem, GunType, Profile};

pub(super) fn unlocked(profile: &Profile, item: GalleryItem) -> bool {
    match item {
        GalleryItem::Ball(ball) => profile.ball_unlocked(ball),
        GalleryItem::Gun(gun) => profile.gun_unlocked(gun),
        GalleryItem::Device(DeviceKind::Pickup) => true,
        GalleryItem::Device(DeviceKind::Laser) => profile.laser_unlocked(),
        GalleryItem::Device(DeviceKind::Scrambler) => profile.scrambler_unlocked(),
        GalleryItem::Device(DeviceKind::Golden) => false,
    }
}

pub(super) fn activate(world: &mut World, item: GalleryItem) {
    let mut changed = false;
    {
        let mut meta = world.resource_mut::<Meta>();
        let profile = &mut meta.profile;
        match item {
            GalleryItem::Ball(ball) => changed = profile.select_ball(ball),
            GalleryItem::Gun(gun) => changed = profile.select_gun(gun),
            GalleryItem::Device(DeviceKind::Laser) if profile.laser_unlocked() => {
                profile.laser_enabled = !profile.laser_enabled;
                changed = true;
            }
            GalleryItem::Device(DeviceKind::Scrambler) if profile.scrambler_unlocked() => {
                profile.scrambler_enabled = !profile.scrambler_enabled;
                changed = true;
            }
            _ => {}
        }
        if changed {
            let selected_gun = profile.selected_gun;
            let selected_ball = profile.selected_ball;
            let devices = profile.enabled_devices();
            meta.dirty = true;
            drop(meta);
            world.resource_mut::<Game>().0.select_ball(selected_ball);
            super::super::balls::equip_live(world, selected_ball);
            world.resource_mut::<Game>().0.devices = devices;
            super::super::spawn::apply_gun_type(world, selected_gun);
            flush(world);
            log::debug!("gallery selection: {item:?}");
            return;
        }
    }
    if world.resource::<Meta>().dirty {
        flush(world);
    }
}

pub(super) fn describe(world: &World, item: GalleryItem, language: Language) -> String {
    let profile = &world.resource::<Meta>().profile;
    if !unlocked(profile, item) {
        return [
            Key::GalleryLocked.tr(language).into_owned(),
            Key::GalleryLockedDescription(item)
                .tr(language)
                .into_owned(),
            status(profile, item).tr(language).into_owned(),
        ]
        .join("\n");
    }
    let name = Key::GalleryName(item).tr(language);
    let description = Key::GalleryDescription(item).tr(language);
    let mut lines = vec![name.into_owned()];
    match item {
        GalleryItem::Ball(ball) => lines.push(
            Key::GalleryBallStats {
                diameter_mm: (ball.diameter() * 1000.0).round() as u32,
                speed_x10: (ball.speed() * 10.0).round() as u32,
                weight_x10: (ball.weight() * 10.0).round() as u32,
            }
            .tr(language)
            .into_owned(),
        ),
        GalleryItem::Gun(_) | GalleryItem::Device(_) => {}
    }
    lines.push(description.into_owned());
    let status = status(profile, item);
    if !matches!((item, status), (GalleryItem::Ball(_), Key::GalleryEnabled)) {
        lines.push(status.tr(language).into_owned());
    }
    lines.join("\n")
}

fn status(profile: &Profile, item: GalleryItem) -> Key {
    if !unlocked(profile, item) {
        return match item {
            GalleryItem::Ball(BallType::Pebble) => Key::GalleryUnlockTutorial,
            GalleryItem::Ball(BallType::Drift) => Key::GalleryUnlockArcadeSummary,
            GalleryItem::Ball(BallType::Dart) => {
                Key::GalleryUnlockAfterEndlessRounds { rounds: 50 }
            }
            GalleryItem::Ball(BallType::Bb | BallType::Draclyn) => Key::GalleryUnknown,
            GalleryItem::Gun(GunType::Draclyn) => Key::GalleryUnlockTitle,
            GalleryItem::Device(DeviceKind::Laser) => {
                Key::GalleryUnlockAfterFinishes { finishes: 1 }
            }
            GalleryItem::Device(DeviceKind::Scrambler) => {
                Key::GalleryUnlockAfterFinishes { finishes: 2 }
            }
            GalleryItem::Device(DeviceKind::Golden) => Key::GalleryFuture,
            _ => Key::GalleryLocked,
        };
    }
    match item {
        GalleryItem::Ball(ball) if profile.selected_ball == ball => Key::GallerySelected,
        GalleryItem::Gun(gun) if profile.selected_gun == gun => Key::GalleryEquipped,
        GalleryItem::Device(DeviceKind::Pickup) => Key::GalleryEnabled,
        GalleryItem::Device(DeviceKind::Laser) if profile.laser_enabled => Key::GalleryEnabled,
        GalleryItem::Device(DeviceKind::Laser) => Key::GalleryDisabled,
        GalleryItem::Device(DeviceKind::Scrambler) if profile.scrambler_enabled => {
            Key::GalleryEnabled
        }
        GalleryItem::Device(DeviceKind::Scrambler) => Key::GalleryDisabled,
        GalleryItem::Device(DeviceKind::Golden) => Key::GalleryFuture,
        _ => Key::GalleryEnabled,
    }
}
