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
    flow::set(world, Run::Failing);
    world.insert_resource(Loss::default());
    super::audio::play_loss(world);
    log::info!("arcade failure: the final board holds while its loss sound plays");
}

/// Advance the failure beat, then open the summary through its two-layer fade.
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
    super::summary::on_run_lost(world);
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::{Camera, Time, Transform, UiEvents, UiPointers};

    use crate::game::components::Game;
    use crate::game::meta::Meta;
    use crate::sim::{Sim, State};

    fn failed_world() -> World {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.spawn((Camera::default_3d(), Transform::default()));
        world.insert_resource(super::super::summary::Summary::default());
        world.insert_resource(Meta::default());
        world.insert_resource(UiEvents::default());
        world.insert_resource(UiPointers::default());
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
        assert_eq!(flow::get(&world), Run::Over);
        assert!(
            world.resource::<super::super::summary::Summary>().is_open(),
            "the summary is ready after the hold"
        );
        assert_eq!(
            crate::game::fade::panel_alpha(&world),
            0.0,
            "but the summary is still transparent when the container starts to clear"
        );
    }
}
