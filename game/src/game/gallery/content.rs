//! Gallery item state, descriptions, and actions.

use draclyn::ecs::prelude::World;
use draclyn::I18nKey;

use crate::game::components::Game;
use crate::game::i18n::{self, Key};
use crate::game::meta::{flush, Meta};
use crate::sim::options::Language;
use crate::sim::{BallType, GalleryItem, Profile};

pub(super) fn unlocked(profile: &Profile, item: GalleryItem) -> bool {
    match item {
        GalleryItem::Ball(ball) => profile.ball_unlocked(ball),
    }
}

pub(super) fn activate(world: &mut World, item: GalleryItem) {
    {
        let mut meta = world.resource_mut::<Meta>();
        let profile = &mut meta.profile;
        let changed = match item {
            GalleryItem::Ball(ball) => profile.select_ball(ball),
        };
        if changed {
            let selected_ball = profile.selected_ball;
            meta.dirty = true;
            drop(meta);
            world.resource_mut::<Game>().0.select_ball(selected_ball);
            super::super::balls::equip_live(world, selected_ball);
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
            i18n::gallery_locked_description(item)
                .tr(language)
                .into_owned(),
            status(profile, item).tr(language).into_owned(),
        ]
        .join("\n");
    }
    let name = i18n::gallery_name(item).tr(language);
    let description = i18n::gallery_description(item).tr(language);
    let mut lines = vec![name.into_owned()];
    match item {
        GalleryItem::Ball(ball) => {
            lines.push(i18n::gallery_ball_stats(ball).tr(language).into_owned())
        }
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
            _ => Key::GalleryLocked,
        };
    }
    match item {
        GalleryItem::Ball(ball) if profile.selected_ball == ball => Key::GallerySelected,
        GalleryItem::Ball(_) => Key::GalleryEnabled,
    }
}
