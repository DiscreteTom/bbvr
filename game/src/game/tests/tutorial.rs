use super::*;
use crate::sim::TutorialStage;

/// The fixed tutorial fields are not only state-machine fixtures: their obvious
/// aim lines solve the lessons through the real physics and round code.
#[test]
fn tutorial_lessons_are_playable_through_the_physics_world() {
    for stage in [
        TutorialStage::BreakBlock,
        TutorialStage::Pickup,
        TutorialStage::ExtraBallBlock,
        TutorialStage::Laser,
        TutorialStage::Scrambler,
    ] {
        let mut table = Table::new(31);
        {
            let game = &mut table.game_mut().0;
            *game = Sim::tutorial_stage(31, BallType::Standard, stage);
        }
        table.sync_views();
        let muzzle = Vec3::new(
            cell_center(5, 5, 0).x,
            cell_center(5, 5, 0).y,
            CUBE_HALF + 0.4,
        );
        table.fire(muzzle, Vec3::NEG_Z);
        table.play_round();

        let sim = table.sim();
        assert_eq!(sim.round, 2, "{stage:?} completed a round");
        assert_eq!(sim.state, State::Ready, "{stage:?} stayed playable");
        match stage {
            TutorialStage::BreakBlock | TutorialStage::ExtraBallBlock | TutorialStage::Laser => {
                assert_eq!(
                    sim.field.count_blocks(),
                    0,
                    "{stage:?}'s highlighted targets all broke"
                );
            }
            TutorialStage::Pickup => {
                assert_eq!(sim.field.count_pickups(), 0, "the +1 was collected");
                assert_eq!(sim.magazine, 2, "the pickup paid one extra ball");
            }
            TutorialStage::Scrambler => assert!(
                table
                    .events()
                    .iter()
                    .any(|event| matches!(event, Event::Scrambled { .. })),
                "the lesson fired a ball through the scrambler"
            ),
            TutorialStage::Bounce => unreachable!("the bounce lesson needs its own line"),
        }
    }
}

#[test]
fn the_bounce_lesson_can_break_both_blocks_in_one_volley() {
    let a = cell_center(3, 4, 5);
    let mut table = Table::new(37);
    {
        let game = &mut table.game_mut().0;
        *game = Sim::tutorial_stage(37, BallType::Standard, TutorialStage::Bounce);
    }
    table.sync_views();
    // A steep side-face shot enters above the near block and ricochets back
    // through both separated targets.
    let muzzle = Vec3::new(CUBE_HALF + 0.4, a.y - 0.40, a.z);
    table.fire(muzzle, (a - muzzle).normalize());
    table.play_round();

    let sim = table.sim();
    assert_eq!(sim.round, 2, "the volley came home");
    assert_eq!(
        sim.field.count_blocks(),
        0,
        "the side rebound breaks both ten-hit-point blocks: {} damage",
        sim.best_round_damage
    );
}
