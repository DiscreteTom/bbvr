//! The short failure beat between a full arcade container and its summary.
//!
//! The run is frozen in `Failing`, the failure sound starts, and the final board
//! stays visible for a beat. The summary opens only after that hold, which lets
//! the existing fade clear the container before bringing the summary in.

use draclyn::ecs::prelude::{Resource, World};

use crate::game::flow::{self, Run};
use crate::game::tuning;

/// How long the failed board stays visible while its sound plays.
#[derive(Resource, Default)]
pub struct Loss {
    elapsed: f32,
}

/// Begin the arcade failure sequence.
pub(crate) fn begin(world: &mut World) {
    // The lost round's scatter can emit a growth event just before its
    // RoundEnded event, but there is no next field to grow into. Leaving that
    // animation active freezes it with the failing run and blocks the summary's
    // unlock HUD until another round starts.
    super::growth::clear(world);
    flow::set(world, Run::Failing);
    world.insert_resource(Loss::default());
    super::audio::play_loss(world);
    log::info!("arcade failure: the final board holds while its loss sound plays");
}

/// Advance the failure beat, then clear the failed board before its summary.
pub fn update(world: &mut World, dt: f32) {
    if flow::get(world) != Run::Failing {
        return;
    }
    let elapsed = {
        let Some(mut loss) = world.get_resource_mut::<Loss>() else {
            return;
        };
        loss.elapsed += dt.max(0.0);
        loss.elapsed
    };
    if elapsed < tuning::LOSS_HOLD_SECS {
        return;
    }
    if world.get_resource::<super::summary::Summary>().is_none() {
        return;
    }
    // Keep the board and its gameplay frame visible for the hold, then clear
    // them first. `fade::update` resets the play space and opens the summary at
    // the transparent seam.
    flow::begin_summary(world);
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::{Camera, I18nKey, Time, Transform, UiEvents, UiPointers, UiText, Vec3};

    use crate::game::components::{CubePose, Game};
    use crate::game::i18n::{self, Key};
    use crate::game::meta::Meta;
    use crate::sim::{BallType, GalleryItem, Sim, State};

    fn failed_world() -> World {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.spawn((Camera::default_3d(), Transform::default()));
        world.insert_resource(super::super::summary::Summary::default());
        world.insert_resource(Meta::default());
        world.insert_resource(UiEvents::default());
        world.insert_resource(UiPointers::default());
        world.insert_resource(CubePose {
            translation: Vec3::new(0.6, 1.0, -0.4),
            rotation: draclyn::Quat::from_rotation_y(1.7),
            ..Default::default()
        });
        world.insert_resource(Run::Playing);
        world.insert_resource(crate::game::fade::Fade::settled(&world));
        let mut sim = Sim::new(8);
        sim.state = State::Lost;
        world.insert_resource(Game(sim));
        world
    }

    #[test]
    fn the_failed_board_holds_before_the_summary_opens() {
        let mut world = failed_world();

        begin(&mut world);

        assert_eq!(flow::get(&world), Run::Failing);
        assert!(!flow::playing(&world), "the run can no longer be fired");
        assert!(
            !world.resource::<super::super::summary::Summary>().is_open(),
            "the summary waits for the failure sound"
        );
        assert_eq!(
            crate::game::fade::run_alpha(&world),
            1.0,
            "the failed board is still visible"
        );

        update(&mut world, tuning::LOSS_HOLD_SECS * 0.5);
        assert_eq!(flow::get(&world), Run::Failing);
        assert_eq!(crate::game::fade::run_alpha(&world), 1.0);

        update(&mut world, tuning::LOSS_HOLD_SECS);
        assert_eq!(
            flow::get(&world),
            Run::AwaitingSummary,
            "the failed board clears before the summary is built"
        );
        assert!(
            !world.resource::<super::super::summary::Summary>().is_open(),
            "the summary waits for the container fade"
        );

        let gameplay_rotation = world.resource::<CubePose>().rotation;
        let mut frames = 0;
        while crate::game::fade::run_alpha(&world) > 0.0 {
            assert!(
                !world.resource::<super::super::summary::Summary>().is_open(),
                "the summary is not built over the failed board"
            );
            assert_eq!(
                world.resource::<CubePose>().rotation,
                gameplay_rotation,
                "the failed board keeps its pose while it fades"
            );
            crate::game::fade::update(&mut world, 1.0 / 90.0);
            frames += 1;
            assert!(frames < 1000, "the failed board clears");
        }

        assert_eq!(flow::get(&world), Run::Over);
        assert!(
            world.resource::<super::super::summary::Summary>().is_open(),
            "the summary is built at the transparent seam"
        );
        assert_ne!(
            world.resource::<CubePose>().rotation,
            gameplay_rotation,
            "the play-space reset happens before the summary appears"
        );
        assert_eq!(
            crate::game::fade::panel_alpha(&world),
            0.0,
            "and the new summary starts its own fade-in from nothing"
        );
    }

    #[test]
    fn losing_the_run_cancels_the_final_scatters_growth() {
        let mut world = failed_world();
        crate::game::growth::begin(&mut world, vec![(4, 4, 4)]);
        assert!(crate::game::growth::animating(&world));

        begin(&mut world);

        assert!(
            !crate::game::growth::animating(&world),
            "the summary must not inherit a frozen growth animation"
        );
    }

    #[test]
    fn the_first_arcade_summary_presents_the_drift_unlock() {
        let mut world = failed_world();
        crate::game::growth::begin(&mut world, vec![(4, 4, 4)]);
        begin(&mut world);
        flow::set(&mut world, Run::Over);
        world.insert_resource(crate::game::notice::NoticeHud::default());

        let newly = world.resource_mut::<Meta>().profile.enter_arcade_summary();
        crate::game::notice::announce_unlocks(&mut world, &newly);
        crate::game::notice::update(&mut world, 0.0);

        let expected =
            Key::BallUnlocked(GalleryItem::Ball(BallType::Drift)).tr(i18n::language_of(&world));
        let mut texts = QueryState::<&UiText>::new(&mut world);
        assert!(
            texts
                .iter(&world)
                .any(|text| text.content == expected.as_ref()),
            "the Drift HUD is on screen at the first arcade summary"
        );
    }
}
