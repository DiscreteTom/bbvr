//! The run's save: the run as it stood at the end of its last round.
//!
//! A run is written down the moment a round ends — every ball is back in the
//! gun and the field has just scattered its next batch into the container — so
//! what the file holds is a round about to be played: the field the last scatter
//! left standing, the magazine the next trigger pull fires, and the numbers the
//! run has made so far.
//!
//! The format is the profile's own: `key=value` lines, one per thing, that a
//! person can read. Text that does not name this build's format version and mode
//! is not a save at all — an empty file, or one a hand has broken — so there is
//! nothing to continue rather than a run that cannot be trusted.
//!
//! What is *not* here is the player: where they were holding the container,
//! where the gun was, and how the container was turned. A save is a round about
//! to start, and a round starts with the container in front of the player.

use super::ball_types::BallType;
use super::devices::Device;
use super::grid::{cell_of, in_bounds, Block, Entry};
use super::rng::Rng;
use super::tuning::{BLOCK_HP_MAX, MAGAZINE_MAX, MAGAZINE_START};
use super::{GameMode, Sim, State};

/// The save file for one mode. Each mode has its own slot.
pub const fn run_key(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Arcade => "run-arcade.txt",
        GameMode::Endless => "run-endless.txt",
    }
}

/// The version of the save format this build writes, on the first line of every
/// save it writes.
///
/// A file that does not name this version is turned away rather than guessed
/// at: a run read back wrong is worse than no run at all.
pub const RUN_VERSION: u32 = 3;

/// One run, as the end of its last round left it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct RunSave {
    pub mode: GameMode,
    /// The round the run is on, counting from 1: the round the player plays
    /// next.
    pub round: u32,
    pub score: u64,
    /// Blocks destroyed during the run so far.
    pub blocks_smashed: u64,
    /// The balls in the gun: what the next trigger pull fires. The pickup the
    /// last round won is already in it.
    pub magazine: u32,
    pub best_round_damage: u32,
    /// Wall-clock seconds the run had been going. Whole seconds, which is the
    /// resolution the readout shows it at.
    pub run_secs: u32,
    /// The generator's own state, so the rounds that follow a save scatter the
    /// way they would have rather than starting the seed's sequence over.
    pub rng: u64,
    /// Every cell of the container that holds something, in grid order: blocks with
    /// the hit points they have left, and the devices standing around them.
    /// They are all untriggered — the round that reached a device took it with
    /// it (see [`super::devices::sweep_triggered`]) — so nothing here carries
    /// the flag.
    pub cells: Vec<((i32, i32, i32), Entry)>,
}

impl RunSave {
    /// A fresh save, before any line has been read into it: a run at its
    /// opening numbers, standing in an empty container. A save's cells are all the
    /// file says the field holds — a restored run is not seeded with the core,
    /// it is built from what the save names — so a file that names none of them
    /// opens on an empty container.
    fn opening() -> Self {
        Self {
            mode: GameMode::Arcade,
            round: 1,
            score: 0,
            blocks_smashed: 0,
            magazine: MAGAZINE_START,
            best_round_damage: 0,
            run_secs: 0,
            rng: 0,
            cells: Vec::new(),
        }
    }

    /// The save's own lines: the version first, then the run's numbers, then
    /// every cell that holds something.
    pub fn to_text(&self) -> String {
        let mut text = format!(
            "run={RUN_VERSION}\nmode={}\nround={}\nscore={}\nblocks_smashed={}\nmagazine={}\nbest_round_damage={}\nrun_secs={}\nrng={}\n",
            self.mode.name(),
            self.round,
            self.score,
            self.blocks_smashed,
            self.magazine,
            self.best_round_damage,
            self.run_secs,
            self.rng
        );
        for ((i, j, k), entry) in &self.cells {
            match entry {
                Entry::Block(Block { hp }) => {
                    text.push_str(&format!("block={i},{j},{k},{hp}\n"));
                }
                Entry::Device(Device::Laser { axes, .. }) => {
                    text.push_str(&format!("device={i},{j},{k},laser,{axes}\n"));
                }
                Entry::Device(Device::BallPickup) => {
                    text.push_str(&format!("device={i},{j},{k},pickup\n"));
                }
                Entry::Device(Device::Scrambler { .. }) => {
                    text.push_str(&format!("device={i},{j},{k},scrambler\n"));
                }
                Entry::Device(Device::Golden { .. }) => {
                    text.push_str(&format!("device={i},{j},{k},golden\n"));
                }
                Entry::Empty => {}
            }
        }
        text
    }

    /// Read a save back, or `None` when the text is not one: no version line,
    /// another version, or no mode.
    ///
    /// A line that makes no sense is dropped rather than thrown at the player:
    /// a save with a broken line in it still opens, a cell short of what it
    /// said.
    pub fn from_text(text: &str) -> Option<Self> {
        let mut save = Self::opening();
        let mut version = None;
        let mut mode = None;
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "run" => version = value.parse().ok(),
                "mode" => mode = GameMode::from_name(value),
                "round" => save.round = value.parse().unwrap_or(save.round),
                "score" => save.score = value.parse().unwrap_or(save.score),
                "blocks_smashed" => {
                    save.blocks_smashed = value.parse().unwrap_or(save.blocks_smashed)
                }
                "magazine" => save.magazine = value.parse().unwrap_or(save.magazine),
                "best_round_damage" => {
                    save.best_round_damage = value.parse().unwrap_or(save.best_round_damage)
                }
                "run_secs" => save.run_secs = value.parse().unwrap_or(save.run_secs),
                "rng" => save.rng = value.parse().unwrap_or(save.rng),
                "block" => {
                    let Some((cell, rest)) = cell_line(value) else {
                        continue;
                    };
                    let Some(hp) = rest.trim().parse::<i32>().ok() else {
                        continue;
                    };
                    if hp >= 1 {
                        save.cells.push((
                            cell,
                            Entry::Block(Block {
                                hp: hp.min(BLOCK_HP_MAX),
                            }),
                        ));
                    }
                }
                "device" => {
                    let Some((cell, rest)) = cell_line(value) else {
                        continue;
                    };
                    let Some(device) = device_line(rest) else {
                        continue;
                    };
                    save.cells.push((cell, Entry::Device(device)));
                }
                _ => {}
            }
        }
        if !matches!(version, Some(RUN_VERSION)) {
            return None;
        }
        save.mode = mode?;
        Some(save)
    }
}

/// Split a cell line: the three grid indices, and the rest of the line behind
/// them. `None` when an index is missing or the cell is off the grid.
fn cell_line(value: &str) -> Option<((i32, i32, i32), &str)> {
    let mut parts = value.splitn(4, ',');
    let cell = (
        parts.next()?.trim().parse().ok()?,
        parts.next()?.trim().parse().ok()?,
        parts.next()?.trim().parse().ok()?,
    );
    if !in_bounds(cell.0, cell.1, cell.2) {
        return None;
    }
    Some((cell, parts.next().unwrap_or("")))
}

/// The device a line names, or `None` when it names something this build does
/// not know. A laser's axes are read back as they were, within the three the
/// container has.
fn device_line(value: &str) -> Option<Device> {
    let mut fields = value.split(',').map(str::trim);
    match fields.next()? {
        "laser" => {
            let axes = fields
                .next()
                .and_then(|axes| axes.parse::<u8>().ok())
                .unwrap_or(0b111);
            (1..=0b111).contains(&axes).then_some(Device::Laser {
                axes,
                triggered: false,
            })
        }
        "pickup" => Some(Device::BallPickup),
        "scrambler" => Some(Device::Scrambler { triggered: false }),
        "golden" => Some(Device::Golden { triggered: false }),
        _ => None,
    }
}

impl Sim {
    /// Everything about this run that outlives the session.
    ///
    /// It is called at the end of a round, which is the one moment the container
    /// stands still: nothing is in flight, the field is the one the round grew,
    /// and the magazine is the one the next trigger pull fires.
    pub fn save(&self) -> RunSave {
        let cells = self
            .field
            .entries()
            .iter()
            .enumerate()
            .filter(|(_, entry)| !entry.is_empty())
            .map(|(at, entry)| (cell_of(at), *entry))
            .collect();
        RunSave {
            mode: self.mode,
            round: self.round,
            score: self.score,
            blocks_smashed: self.blocks_smashed,
            magazine: self.magazine,
            best_round_damage: self.best_round_damage,
            run_secs: self.run_secs.max(0.0) as u32,
            rng: self.rng.state(),
            cells,
        }
    }

    /// Rebuild a run from its save, ready to be aimed and fired again.
    ///
    /// A save is a round about to start, so the run comes back at one: the container
    /// with the field the last round grew, the gun with the balls it had, and
    /// the generator where it left off, so the rounds from here are the rounds
    /// this run would have played.
    pub fn restore(save: &RunSave, ball: BallType) -> Self {
        let mut sim = Self::with_mode(0, ball, save.mode);
        sim.field.clear();
        for (cell, entry) in &save.cells {
            let entry = match entry {
                Entry::Block(block) => Entry::Block(Block {
                    hp: block.hp.min(BLOCK_HP_MAX),
                }),
                other => *other,
            };
            sim.field.set(cell.0, cell.1, cell.2, entry);
        }
        sim.round = save.round.max(1);
        sim.score = save.score;
        sim.blocks_smashed = save.blocks_smashed;
        // A save is written between rounds, so all of its score is the
        // standing total and the next round starts with no gain yet.
        sim.score_at_round_start = save.score;
        sim.smashed_at_round_start = save.blocks_smashed;
        // A run always has at least one ball and never more than the cap: a
        // save that has lost the magazine — or that a hand has set beyond the
        // rule — comes back playable and legal.
        sim.magazine = save.magazine.clamp(MAGAZINE_START, MAGAZINE_MAX);
        sim.best_round_damage = save.best_round_damage;
        sim.run_secs = save.run_secs as f32;
        // The field's own ordinal is the round's: the seed core is batch 1 and
        // every round after it scatters one batch tougher, so a run about to
        // play round n stands on batch n.
        sim.batches = sim.round;
        sim.rng = Rng::from_state(save.rng);
        // A run whose container comes back full was over when it was written.
        sim.state = match save.mode {
            GameMode::Arcade if sim.field.is_full() => State::Lost,
            _ => State::Ready,
        };
        sim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn current_save(body: &str) -> String {
        format!("run={RUN_VERSION}\nmode=arcade\n{body}")
    }

    /// A run a few rounds in, with blocks of different vintages and all three
    /// devices standing in its container.
    fn run_in_progress() -> Sim {
        let mut sim = Sim::new(31);
        sim.field.clear();
        sim.field.set(4, 4, 4, Entry::Block(Block { hp: 6 }));
        sim.field.set(5, 4, 4, Entry::Block(Block { hp: 1 }));
        sim.field.set(6, 6, 6, Entry::Device(Device::BallPickup));
        sim.field
            .set(2, 3, 4, Entry::Device(Device::laser(&mut Rng::new(2))));
        sim.field.set(7, 7, 7, Entry::Device(Device::scrambler()));
        sim.round = 5;
        sim.score = 1234;
        sim.blocks_smashed = 40;
        sim.magazine = 7;
        sim.best_round_damage = 41;
        sim.run_secs = 93.6;
        // Spend part of the generator's sequence, so a save that carried the
        // seed rather than the state would be caught starting over.
        for _ in 0..9 {
            sim.rng.next_u64();
        }
        sim
    }

    #[test]
    fn a_run_survives_a_round_trip_through_its_save() {
        let sim = run_in_progress();
        let text = sim.save().to_text();
        let save = RunSave::from_text(&text).expect("the save opens");
        let restored = Sim::restore(&save, BallType::Standard);

        assert_eq!(restored.round, sim.round);
        assert_eq!(restored.score, sim.score);
        assert_eq!(restored.blocks_smashed, sim.blocks_smashed);
        assert_eq!(restored.smashed_before_round(), restored.blocks_smashed);
        assert_eq!(restored.smashed_this_round(), 0);
        assert_eq!(
            restored.score_before_round(),
            restored.score,
            "a restored run starts its next round with the saved score standing"
        );
        assert_eq!(restored.score_this_round(), 0);
        assert_eq!(restored.magazine, sim.magazine);
        assert_eq!(restored.best_round_damage, sim.best_round_damage);
        assert_eq!(restored.run_secs as u32, sim.run_secs as u32);
        assert_eq!(
            restored.field.entries(),
            sim.field.entries(),
            "every block and device is back where it stood"
        );
        assert_eq!(restored.state, State::Ready, "and the run is playable");
        assert!(restored.balls.is_empty() && restored.pending == 0);
    }

    /// The generator carries on rather than starting the seed's sequence over:
    /// a save is the middle of a run, not a rerun of its first scatter.
    #[test]
    fn the_save_carries_the_generator_on_instead_of_starting_it_over() {
        let mut sim = run_in_progress();
        let save = sim.save();
        let mut restored = Sim::restore(&save, BallType::Standard);

        assert_eq!(
            restored.rng.next_u64(),
            sim.rng.next_u64(),
            "the next draw is the one the run would have made"
        );
    }

    /// A file with no version line in it is not a save: an empty file, or one
    /// some other build wrote, leaves nothing to continue.
    #[test]
    fn text_that_names_no_save_is_no_save() {
        assert!(RunSave::from_text("").is_none());
        assert!(RunSave::from_text("\n\n").is_none());
        assert!(
            RunSave::from_text("round=3\nscore=900\nmagazine=4\n").is_none(),
            "a file that names no version is not a save"
        );
        assert!(
            RunSave::from_text("run=1\nmode=arcade\nround=3\n").is_none(),
            "an older version is not migrated"
        );
        assert!(
            RunSave::from_text("run=2\nmode=arcade\nround=3\n").is_none(),
            "no historical version is accepted"
        );
        assert!(
            RunSave::from_text(&format!("run={RUN_VERSION}\nround=3\n")).is_none(),
            "a current save must name its mode"
        );
        assert!(
            RunSave::from_text("run=4\nmode=arcade\nround=3\n").is_none(),
            "and neither is one from a version this build does not write"
        );
    }

    #[test]
    fn a_save_carries_its_game_mode() {
        let mut sim = Sim::with_mode(7, BallType::Standard, GameMode::Endless);
        sim.round = 12;
        let text = sim.save().to_text();
        assert!(text.contains("mode=endless"), "{text}");

        let restored = Sim::restore(
            &RunSave::from_text(&text).expect("the save opens"),
            BallType::Standard,
        );
        assert_eq!(restored.mode, GameMode::Endless);
    }

    #[test]
    fn a_broken_line_is_dropped_rather_than_taking_the_run_with_it() {
        let text = current_save(
            "round=4\nscore=banana\nmagazine=3\n\
             block=4,4,4,9\nblock=4,4,4,zero\nblock=99,0,0,4\nblock=1,2,3,0\n\
             device=6,6,6,pickup\ndevice=7,7,7,teleporter\ndevice=8,8,8,laser,0\n\
             device=9,9,9,laser,3\ndevice=10,10,10,golden\nwhat even is this\n",
        );
        let save = RunSave::from_text(&text).expect("the save still opens");

        assert_eq!(save.round, 4);
        assert_eq!(save.score, 0, "a number that cannot be read is left alone");
        assert_eq!(save.magazine, 3);
        assert_eq!(
            save.cells,
            vec![
                ((4, 4, 4), Entry::Block(Block { hp: 9 })),
                ((6, 6, 6), Entry::Device(Device::BallPickup)),
                (
                    (9, 9, 9),
                    Entry::Device(Device::Laser {
                        axes: 3,
                        triggered: false,
                    }),
                ),
                (
                    (10, 10, 10),
                    Entry::Device(Device::Golden { triggered: false })
                ),
            ],
            "a block with no hit points, a cell off the grid, a device nobody \
             knows and a laser with no axes are all left out"
        );
    }

    /// A run always has a ball: a save that has lost the magazine comes back
    /// with the one ball a run can always fire.
    #[test]
    fn a_run_comes_back_with_a_ball_however_the_magazine_was_saved() {
        let save =
            RunSave::from_text(&current_save("round=2\nmagazine=0\n")).expect("the save opens");
        let restored = Sim::restore(&save, BallType::Standard);
        assert_eq!(restored.magazine, MAGAZINE_START);
        assert_eq!(restored.state, State::Ready);
    }

    #[test]
    fn a_save_cannot_lift_the_magazine_or_a_block_past_their_maxima() {
        let save = RunSave::from_text(&current_save("round=2\nmagazine=200\nblock=4,4,4,200\n"))
            .expect("the save opens");
        assert_eq!(
            save.cells[0].1.block().map(|block| block.hp),
            Some(BLOCK_HP_MAX),
            "a saved block is clamped when it is read"
        );
        let restored = Sim::restore(&save, BallType::Standard);
        assert_eq!(restored.magazine, MAGAZINE_MAX);
    }

    /// The container a save comes back to is the container it left: a run whose field
    /// filled the container was over when it was written, and it is over when it is
    /// read back.
    #[test]
    fn a_run_saved_with_no_container_left_comes_back_over() {
        let mut sim = Sim::new(5);
        sim.field.clear();
        for k in super::super::tuning::INNER_MIN..=super::super::tuning::INNER_MAX {
            for j in super::super::tuning::INNER_MIN..=super::super::tuning::INNER_MAX {
                for i in super::super::tuning::INNER_MIN..=super::super::tuning::INNER_MAX {
                    sim.field.set(i, j, k, Entry::Block(Block { hp: 1 }));
                }
            }
        }
        let mut save = sim.save();
        assert_eq!(Sim::restore(&save, BallType::Standard).state, State::Lost);

        // One cell cleared is space for the field to grow again, so the run it
        // comes back to is playable.
        let (cleared, _) = save.cells[0];
        save.cells.retain(|(cell, _)| *cell != cleared);
        assert_eq!(Sim::restore(&save, BallType::Standard).state, State::Ready);
    }

    /// A save's cells are written in the field's own order — one cell each, in
    /// the order the grid walks — so a save and the run it came from can be
    /// read side by side.
    #[test]
    fn the_cells_are_written_in_the_field_s_own_order() {
        let sim = run_in_progress();
        let cells = sim.save().cells;
        assert!(
            cells.windows(2).all(|pair| pair[0].0 < pair[1].0),
            "the cells are written in one order and read in it: {cells:?}"
        );
        assert!(cells
            .iter()
            .all(|(cell, _)| in_bounds(cell.0, cell.1, cell.2)));
        assert_eq!(
            cells.len(),
            sim.field.entries().iter().filter(|e| !e.is_empty()).count()
        );
    }
}
