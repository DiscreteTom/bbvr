//! The fixed fields each tutorial lesson asks the player to solve.
//!
//! A tutorial round uses the same aim, fire, flight, device and return rules as
//! a scored run. What changes is what happens when the last ball comes home: the
//! field does not scatter, the run is not saved, and the tutorial decides whether
//! the lesson was passed before presenting its next field.

use super::devices::{AXIS_X, AXIS_Y, AXIS_Z};
use super::grid::{Block, Entry};
use super::{BallType, Device, Sim};

/// One playable lesson in the first-run tutorial.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TutorialStage {
    /// Ten balls against one ten-hit-point block.
    BreakBlock,
    /// One ball, one `+1` pickup.
    Pickup,
    /// Two balls against one two-hit-point block, after the pickup landed.
    ExtraBallBlock,
    /// Ten balls against two ten-hit-point blocks on the same plane.
    Bounce,
    /// Ten balls, a three-axis laser, and the blocks on its firing lines.
    Laser,
    /// Ten balls and one scrambler.
    Scrambler,
}

impl TutorialStage {
    pub const ALL: [Self; 6] = [
        Self::BreakBlock,
        Self::Pickup,
        Self::ExtraBallBlock,
        Self::Bounce,
        Self::Laser,
        Self::Scrambler,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::BreakBlock => "break block",
            Self::Pickup => "pickup",
            Self::ExtraBallBlock => "extra-ball block",
            Self::Bounce => "bounce",
            Self::Laser => "laser",
            Self::Scrambler => "scrambler",
        }
    }

    /// The fixed magazine the lesson opens with. The pickup lesson starts with
    /// one ball; the block that follows it is played with the two the pickup won.
    pub const fn magazine(self) -> u32 {
        match self {
            Self::Pickup => 1,
            Self::ExtraBallBlock => 2,
            Self::BreakBlock | Self::Bounce | Self::Laser | Self::Scrambler => 10,
        }
    }

    /// Whether the container's normal operation panel is part of the lesson.
    /// The first two lessons deliberately leave it out so the HUD can teach one
    /// action at a time; the turning lesson introduces the full control panel.
    pub const fn shows_controls(self) -> bool {
        matches!(self, Self::Bounce | Self::Laser | Self::Scrambler)
    }
}

impl Sim {
    /// Build one fixed tutorial round.
    pub(crate) fn tutorial_stage(seed: u64, ball: BallType, stage: TutorialStage) -> Self {
        let mut sim = Self::with_mode(seed, ball, super::GameMode::Endless);
        sim.tutorial = true;
        sim.field.clear();
        sim.magazine = stage.magazine();
        sim.devices = super::EnabledDevices::ALL;
        seed_stage(&mut sim, stage);
        sim.field_dirty = true;
        sim
    }
}

fn seed_stage(sim: &mut Sim, stage: TutorialStage) {
    match stage {
        TutorialStage::BreakBlock => {
            sim.field.set(5, 5, 5, Entry::Block(Block { hp: 10 }));
        }
        TutorialStage::Pickup => {
            sim.field.set(5, 5, 5, Entry::Device(Device::BallPickup));
        }
        TutorialStage::ExtraBallBlock => {
            sim.field.set(5, 5, 5, Entry::Block(Block { hp: 2 }));
        }
        TutorialStage::Bounce => {
            // A diagonal pair in one depth plane, about two cells apart. The
            // player turns the container until a rebound line can spend the
            // volley's ten impacts across both blocks.
            sim.field.set(3, 4, 5, Entry::Block(Block { hp: 10 }));
            sim.field.set(5, 5, 5, Entry::Block(Block { hp: 10 }));
        }
        TutorialStage::Laser => {
            let axes = AXIS_X | AXIS_Y | AXIS_Z;
            sim.field.set(
                5,
                5,
                5,
                Entry::Device(Device::Laser {
                    axes,
                    triggered: false,
                }),
            );
            for at in [(2, 5, 5), (8, 5, 5), (5, 2, 5), (5, 8, 5)] {
                sim.field
                    .set(at.0, at.1, at.2, Entry::Block(Block { hp: 10 }));
            }
        }
        TutorialStage::Scrambler => {
            sim.field.set(5, 5, 5, Entry::Device(Device::scrambler()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::grid::cell_center;
    use crate::sim::tuning::{MAGAZINE_MAX, SCATTER_CONE, TUTORIAL_SCATTER_CONE};
    use crate::sim::{devices, Ball, BallCommand, BallReport, Event, State};
    use glam::Vec3;

    fn sim_for(stage: TutorialStage) -> Sim {
        Sim::tutorial_stage(7, BallType::Standard, stage)
    }

    #[test]
    fn every_lesson_has_its_authored_ball_count_and_field() {
        for stage in TutorialStage::ALL {
            let sim = sim_for(stage);
            assert!(sim.tutorial, "{stage:?} is a tutorial round");
            assert_eq!(sim.magazine, stage.magazine(), "{stage:?} ball count");
            assert!(sim.magazine <= MAGAZINE_MAX);
        }

        let one = sim_for(TutorialStage::BreakBlock);
        assert_eq!(one.field.count_blocks(), 1);
        assert_eq!(
            one.field.get(5, 5, 5).block().map(|block| block.hp),
            Some(10)
        );
        assert_eq!(one.magazine, 10);

        let pickup = sim_for(TutorialStage::Pickup);
        assert_eq!(pickup.field.count_pickups(), 1);
        assert_eq!(pickup.magazine, 1);

        let extra = sim_for(TutorialStage::ExtraBallBlock);
        assert_eq!(extra.field.count_blocks(), 1);
        assert_eq!(
            extra.field.get(5, 5, 5).block().map(|block| block.hp),
            Some(2)
        );
        assert_eq!(extra.magazine, 2);

        let bounce = sim_for(TutorialStage::Bounce);
        assert_eq!(bounce.field.count_blocks(), 2);
        assert!(bounce
            .field
            .entries()
            .iter()
            .filter_map(|entry| entry.block())
            .all(|block| block.hp == 10));
        assert_eq!(bounce.magazine, 10);

        let laser = sim_for(TutorialStage::Laser);
        assert_eq!(laser.field.count_blocks(), 4);
        assert!(matches!(
            laser.field.get(5, 5, 5),
            Entry::Device(Device::Laser { axes, .. }) if axes == 0b111
        ));
        assert!(laser
            .field
            .entries()
            .iter()
            .filter_map(|entry| entry.block())
            .all(|block| block.hp == 10));
        assert_eq!(laser.magazine, 10);

        let scrambler = sim_for(TutorialStage::Scrambler);
        assert!(matches!(
            scrambler.field.get(5, 5, 5),
            Entry::Device(Device::Scrambler { .. })
        ));
        assert_eq!(scrambler.magazine, 10);
    }

    #[test]
    fn the_bounce_targets_share_a_plane_and_sit_about_two_cells_apart() {
        let sim = sim_for(TutorialStage::Bounce);
        let blocks: Vec<_> = sim
            .field
            .entries()
            .iter()
            .enumerate()
            .filter_map(|(at, entry)| entry.block().map(|_| crate::sim::grid::cell_of(at)))
            .collect();
        assert_eq!(blocks.len(), 2);
        assert_eq!(blocks[0].2, blocks[1].2, "both sit on one depth plane");
        let (a, b) = (blocks[0], blocks[1]);
        assert!(
            a.0 != b.0 && a.1 != b.1,
            "the pair is diagonal rather than spread along one grid row"
        );
        assert_eq!((a.0 - b.0).abs(), 2);
        assert_eq!((a.1 - b.1).abs(), 1);
    }

    #[test]
    fn only_the_turning_lesson_and_later_show_the_operation_panel() {
        assert!(!TutorialStage::BreakBlock.shows_controls());
        assert!(!TutorialStage::Pickup.shows_controls());
        assert!(!TutorialStage::ExtraBallBlock.shows_controls());
        assert!(TutorialStage::Bounce.shows_controls());
        assert!(TutorialStage::Laser.shows_controls());
        assert!(TutorialStage::Scrambler.shows_controls());
    }

    #[test]
    fn a_tutorial_round_ends_without_scattering_or_losing_the_container() {
        let mut sim = sim_for(TutorialStage::Pickup);
        sim.field.clear();
        sim.round_contact = true;
        sim.end_round(&mut Vec::new());

        assert_eq!(sim.state, State::Ready);
        assert_eq!(sim.round, 2);
        assert!(
            sim.field.entries().iter().all(Entry::is_empty),
            "the lesson owns the next field, so the round grows nothing"
        );
    }

    #[test]
    fn the_laser_lesson_fires_one_hit_down_every_block_path() {
        let mut sim = sim_for(TutorialStage::Laser);
        let shot =
            devices::trigger_laser(&mut sim.field, (5, 5, 5)).expect("the lesson's laser is ready");
        assert_eq!(shot.cells.len(), 4);
        assert_eq!(
            sim.field.count_blocks(),
            4,
            "one hit leaves ten-point blocks"
        );
    }

    #[test]
    fn a_tutorial_scramble_stays_close_to_the_entry_normal() {
        let mut rng = crate::sim::Rng::new(3);
        let incident = Vec3::Z;
        assert!(TUTORIAL_SCATTER_CONE < SCATTER_CONE);
        for _ in 0..512 {
            let scattered = devices::scattered_direction(incident, TUTORIAL_SCATTER_CONE, &mut rng);
            assert!((scattered.length() - 1.0).abs() < 1e-5);
            assert!(
                scattered.dot(incident) >= TUTORIAL_SCATTER_CONE.cos() - 1e-5,
                "the tutorial ball keeps enough travel toward the face it entered: {scattered:?}"
            );
            assert!(
                scattered.dot(incident) > SCATTER_CONE.cos(),
                "the tutorial uses a tighter cone than a normal run: {scattered:?}"
            );
        }
    }

    #[test]
    fn a_tutorial_scrambler_uses_the_narrower_cone() {
        let mut sim = sim_for(TutorialStage::Scrambler);
        let from = cell_center(5, 5, 4);
        let to = cell_center(5, 5, 5);
        sim.balls
            .push(Ball::with_ball_type(0, from, Vec3::Z, BallType::Standard));
        sim.state = State::Resolving;

        let commands = sim.update(
            1.0 / 60.0,
            &[BallReport {
                id: 0,
                pos: to,
                dir: Vec3::Z,
                hits: Vec::new(),
            }],
        );

        let scattered = sim.balls[0].dir;
        assert!(
            scattered.dot(Vec3::Z) >= TUTORIAL_SCATTER_CONE.cos() - 1e-5,
            "the live tutorial scatter stays inside its narrow cone: {scattered:?}"
        );
        assert!(
            commands.iter().any(|command| matches!(
                command,
                BallCommand::Steer { dir, .. } if (*dir - scattered).length() < 1e-5
            )),
            "the physics ball is steered along the tutorial-scattered direction"
        );
    }

    #[test]
    fn a_tutorial_round_does_not_need_a_round_ended_event_to_stay_playable() {
        let mut sim = sim_for(TutorialStage::Scrambler);
        sim.round_contact = true;
        let mut events = Vec::new();
        sim.end_round(&mut events);
        assert!(events
            .iter()
            .any(|event| matches!(event, Event::RoundEnded { .. })));
        assert!(!events
            .iter()
            .any(|event| matches!(event, Event::Grown { .. })));
    }
}
