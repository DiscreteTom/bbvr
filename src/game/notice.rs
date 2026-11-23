//! The short head-following HUD for ball unlocks and save actions.
//!
//! Milestones can complete at very different moments: the end of a run, round
//! thirty, the title's last block, or the third hit on the engine block in the
//! credits. Clear save and reset settings join the same queue. Every notice
//! wears the tutorial's own instruction panel, so it reads the same wherever
//! the player found it.

use std::collections::{HashSet, VecDeque};

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{despawn_recursive, RenderGroup, UiPresenter};

use crate::game::components::PanelRoot;
use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
use crate::game::tuning::ARCADE_INTRO_HOLD_SECS;
use crate::sim::{BallType, GalleryItem, Profile};

/// One notice waiting to be read, or the one currently on screen.
#[derive(Resource, Default)]
pub struct NoticeHud {
    queued: VecDeque<Notice>,
    root: Option<Entity>,
    shown_for: f32,
    /// Balls whose unlock has already happened in this profile or been shown in
    /// this session. A repeated milestone report must not replay the HUD.
    announced_balls: HashSet<BallType>,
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
    /// Start from the unlocks already in the loaded profile, so opening a saved
    /// game does not announce old progress.
    pub(crate) fn with_profile(profile: &Profile) -> Self {
        Self {
            announced_balls: BallType::ALL
                .into_iter()
                .filter(|ball| profile.ball_unlocked(*ball))
                .collect(),
            ..Self::default()
        }
    }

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
    if world.get_resource::<NoticeHud>().is_none() {
        world.insert_resource(NoticeHud::default());
    }
    let mut hud = world.resource_mut::<NoticeHud>();
    for &ball in balls {
        if hud.announced_balls.insert(ball) {
            let notice = Notice::BallUnlocked(ball);
            if !hud.queued.contains(&notice) {
                hud.queued.push_back(notice);
            }
        }
    }
}

/// Forget which balls have been announced after the save is cleared. Existing
/// unlocks on the reset profile stay known; newly earned balls can be announced.
pub(crate) fn reset_unlock_history(world: &mut World, profile: &Profile) {
    if let Some(mut hud) = world.get_resource_mut::<NoticeHud>() {
        hud.announced_balls = BallType::ALL
            .into_iter()
            .filter(|ball| profile.ball_unlocked(*ball))
            .collect();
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
    fn an_unlock_already_in_the_profile_is_not_announced() {
        let profile = Profile {
            tutorial_completed: true,
            ..Profile::default()
        };
        let mut world = draclyn::ecs::prelude::World::new();
        world.insert_resource(Run::Title);
        world.insert_resource(NoticeHud::with_profile(&profile));

        announce_unlocks(&mut world, &[BallType::Pebble]);
        update(&mut world, 0.0);

        let hud = world.resource::<NoticeHud>();
        assert!(!hud.is_open(), "old progress is not announced again");
        assert_eq!(hud.queued(), 0);
    }

    #[test]
    fn the_same_unlock_is_not_announced_twice() {
        let mut app = app();

        announce_unlocks(&mut app.world, &[BallType::Bb]);
        update(&mut app.world, 0.0);
        update(&mut app.world, ARCADE_INTRO_HOLD_SECS);
        announce_unlocks(&mut app.world, &[BallType::Bb]);
        update(&mut app.world, 0.0);

        let hud = app.world.resource::<NoticeHud>();
        assert!(!hud.is_open(), "the same unlocked ball is not shown again");
        assert_eq!(hud.queued(), 0);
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
