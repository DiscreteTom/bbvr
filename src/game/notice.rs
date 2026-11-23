//! The short head-following HUD for ball unlocks and save actions.
//!
//! Milestones can complete at very different moments: the end of a run, round
//! thirty, the title's last block, or the third strike on the engine name in the
//! credits. Clear save and reset settings join the same queue. Every notice
//! wears the tutorial's own instruction panel, so it reads the same wherever
//! the player found it.

use std::collections::VecDeque;

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{despawn_recursive, RenderGroup, UiPresenter};

use crate::game::components::PanelRoot;
use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
use crate::game::tuning::ARCADE_INTRO_HOLD_SECS;
use crate::sim::{BallType, GalleryItem};

/// One notice waiting to be read, or the one currently on screen.
#[derive(Resource, Default)]
pub struct NoticeHud {
    queued: VecDeque<Notice>,
    root: Option<Entity>,
    shown_for: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Notice {
    BallUnlocked(BallType),
    SaveCleared,
    SettingsReset,
}

impl Notice {
    fn key(self) -> Key {
        match self {
            Notice::BallUnlocked(ball) => Key::BallUnlocked(GalleryItem::Ball(ball)),
            Notice::SaveCleared => Key::SaveCleared,
            Notice::SettingsReset => Key::SettingsReset,
        }
    }
}

impl NoticeHud {
    #[cfg(test)]
    fn is_open(&self) -> bool {
        self.root.is_some()
    }

    #[cfg(test)]
    pub(crate) fn queued(&self) -> usize {
        self.queued.len()
    }
}

/// Queue every ball unlocked by the milestone that just completed.
pub fn announce_unlocks(world: &mut World, balls: &[BallType]) {
    for &ball in balls {
        push(world, Notice::BallUnlocked(ball));
    }
}

/// Say that the player's progress and run saves were cleared.
pub fn announce_save_cleared(world: &mut World) {
    push(world, Notice::SaveCleared);
}

/// Say that the player's presentation settings were reset.
pub fn announce_settings_reset(world: &mut World) {
    push(world, Notice::SettingsReset);
}

fn push(world: &mut World, notice: Notice) {
    if world.get_resource::<NoticeHud>().is_none() {
        world.insert_resource(NoticeHud::default());
    }
    let mut hud = world.resource_mut::<NoticeHud>();
    if !hud.queued.contains(&notice) {
        hud.queued.push_back(notice);
    }
}

/// Show one queued notice for the same three seconds as a tutorial instruction,
/// then move to the next.
pub fn update(world: &mut World, dt: f32) {
    let Some((root, shown_for)) = world
        .get_resource::<NoticeHud>()
        .map(|hud| (hud.root, hud.shown_for))
    else {
        return;
    };
    if let Some(root) = root {
        let shown_for = shown_for + dt.max(0.0);
        if shown_for < ARCADE_INTRO_HOLD_SECS {
            world.resource_mut::<NoticeHud>().shown_for = shown_for;
            return;
        }
        despawn_recursive(world, root);
        let mut hud = world.resource_mut::<NoticeHud>();
        hud.root = None;
        hud.shown_for = 0.0;
        return;
    }
    if !can_present(world) {
        return;
    }
    let Some(notice) = world.resource_mut::<NoticeHud>().queued.pop_front() else {
        return;
    };
    let root = super::arcade_intro::message_panel(world, notice.key());
    // The announcement floats over whichever screen unlocked it. It is not a
    // replacement panel: the fade must never hide it, and the underlying screen
    // remains interactive while it is read.
    world.entity_mut(root).remove::<PanelRoot>();
    if let Some(mut presenter) = world.get_mut::<UiPresenter>(root) {
        presenter.group = RenderGroup::overlay(60);
    }
    let mut hud = world.resource_mut::<NoticeHud>();
    hud.root = Some(root);
    hud.shown_for = 0.0;
    log::info!("notice: {notice:?}");
}

fn can_present(world: &World) -> bool {
    matches!(flow::get(world), Run::Playing | Run::Title | Run::Over)
        && !super::tutorial::is_open(world)
        && !super::fade::switching(world)
        && !super::growth::animating(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::{I18nKey, UiText};

    fn app() -> draclyn::App {
        let mut app = draclyn::App::new_frame_loop();
        crate::game::build_game(&mut app);
        app.world.insert_resource(flow::Run::Title);
        app
    }

    #[test]
    fn an_unlocked_ball_is_announced_on_the_tutorial_hud() {
        let mut app = app();

        announce_unlocks(&mut app.world, &[BallType::Bb]);
        update(&mut app.world, 0.0);

        let expected = Key::BallUnlocked(GalleryItem::Ball(BallType::Bb))
            .tr(crate::game::i18n::language_of(&app.world));
        let mut texts = QueryState::<&UiText>::new(&mut app.world);
        assert!(
            texts
                .iter(&app.world)
                .any(|text| text.content == expected.as_ref()),
            "the HUD says the BB ball unlocked"
        );
        assert!(app.world.resource::<NoticeHud>().is_open());
    }

    #[test]
    fn several_unlocks_are_read_one_at_a_time_then_the_hud_goes_away() {
        let mut app = app();
        announce_unlocks(&mut app.world, &[BallType::Drift, BallType::Bb]);
        update(&mut app.world, 0.0);

        update(&mut app.world, ARCADE_INTRO_HOLD_SECS);
        assert!(!app.world.resource::<NoticeHud>().is_open());
        assert_eq!(app.world.resource::<NoticeHud>().queued(), 1);

        update(&mut app.world, 0.0);
        assert!(app.world.resource::<NoticeHud>().is_open());
        update(&mut app.world, ARCADE_INTRO_HOLD_SECS);
        assert!(!app.world.resource::<NoticeHud>().is_open());
        assert_eq!(app.world.resource::<NoticeHud>().queued(), 0);
    }

    #[test]
    fn save_actions_are_explained_on_the_same_hud() {
        let mut app = app();
        announce_save_cleared(&mut app.world);
        announce_settings_reset(&mut app.world);

        for expected in [Key::SaveCleared, Key::SettingsReset] {
            update(&mut app.world, 0.0);
            let spoken = expected
                .tr(crate::game::i18n::language_of(&app.world))
                .into_owned();
            let mut texts = QueryState::<&UiText>::new(&mut app.world);
            assert!(
                texts.iter(&app.world).any(|text| text.content == spoken),
                "the HUD says {spoken:?}"
            );
            drop(texts);
            update(&mut app.world, ARCADE_INTRO_HOLD_SECS);
        }
    }
}
