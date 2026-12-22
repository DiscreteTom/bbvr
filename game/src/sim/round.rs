//! One round: what a volley does to the field, from the physics world's word.
//!
//! The rules that make a *run* — the seed core, aiming, the magazine, the growth
//! of the field — live in [`super`]. This module owns the round itself: reading
//! what the physics world says about the balls, damaging what they touch,
//! triggering what they cross, sending them home, and ending the round when the
//! volley is over and the field grows.

use super::devices::{self, Device};
use super::face::Face;
use super::grid::Entry;
use super::tuning::*;
use super::{
    balls, enters_the_container, Ball, BallCommand, BallReport, Event, Phase, ScatterLock, Sim,
    State,
};

impl Sim {
    fn scatter_cone(&self) -> f32 {
        if self.tutorial {
            TUTORIAL_SCATTER_CONE
        } else {
            SCATTER_CONE
        }
    }

    /// Advance the rules one frame, against what the physics world reports.
    ///
    /// The reports are the physics engine's word: where each ball is, which way
    /// it is going, and which blocks it started touching. Everything the rules
    /// decide comes back as [`BallCommand`]s for the game to carry out.
    pub fn update(&mut self, dt: f32, reports: &[BallReport]) -> Vec<BallCommand> {
        let dt = dt.clamp(0.0, 0.25);
        let mut commands = Vec::new();
        // The run's own clock ticks on every live frame, whether the player is
        // still aiming or a volley is out; it stops with the run.
        if self.state != State::Lost {
            self.run_secs += dt;
        }
        // Only a volley in flight moves the simulation's own clock: aiming
        // waits for the player, and a finished run waits for them too.
        if self.state != State::Resolving {
            return commands;
        }
        self.elapsed += dt;
        // A ball's clear run after a scramble is measured in flight, so it runs
        // down with the volley: a ball nobody is flying owes nobody anything.
        for ball in &mut self.balls {
            ball.scatter.secs = (ball.scatter.secs - dt).max(0.0);
        }
        let mut events = std::mem::take(&mut self.events);

        // The physics world's word first: what a ball touched, and where it is.
        let mut home = self.apply_reports(reports, &mut commands, &mut events);
        // The slots come back in the order the physics world named the balls,
        // and taking one out with `swap_remove` moves the ball at the back of
        // the list into the freed slot. Nothing keeps the two orders the same,
        // so the slots are taken from the back: a slot can only be pulled out
        // from under its ball by a removal below it.
        home.sort_unstable();
        for slot in home.into_iter().rev() {
            let ball = self.balls.swap_remove(slot);
            commands.push(BallCommand::Despawn { id: ball.id });
        }
        // Then the rules that watch the clock, and the muzzle.
        self.watch_for_stall(dt, &mut commands, &mut events);
        self.emit(dt, &mut commands, &mut events);
        // The last ball home completes the volley. A volley that reached the
        // field leaves the round resolving until the game confirms that every
        // block-hit point has finished flying to the score panel; the round is
        // not over while the player can still watch its score arrive.
        if self.pending == 0 && self.balls.is_empty() && !self.round_contact {
            // A volley that only bounced off the container's own walls changed
            // nothing. Let the player aim again in the same round instead
            // of charging the field a round for a shot that never reached
            // it.
            self.state = State::Ready;
            self.since_impact = 0.0;
        }

        self.events = events;
        commands
    }

    /// Read this frame's reports into the balls they belong to: phase, damage,
    /// devices and home. Returns the slots of the balls that came home.
    fn apply_reports(
        &mut self,
        reports: &[BallReport],
        commands: &mut Vec<BallCommand>,
        events: &mut Vec<Event>,
    ) -> Vec<usize> {
        let mut collected = Vec::new();
        for report in reports {
            let Some(slot) = self.balls.iter().position(|ball| ball.id == report.id) else {
                continue;
            };
            // A hit is a fact about the frame, whatever the ball does next.
            for cell in &report.hits {
                self.damage(*cell, events);
            }

            let (from, pos, phase) = {
                let ball = &mut self.balls[slot];
                let from = ball.pos;
                ball.pos = report.pos;
                if report.dir.length_squared() > 0.0 {
                    ball.dir = report.dir.normalize();
                }
                // Which leg of its journey the reported pose puts it on.
                match ball.phase {
                    Phase::Approach => {
                        if Face::contains_point(ball.pos) {
                            // This is the line the ball came in on: a scrambler
                            // scatters it around this direction.
                            ball.entry = ball.dir;
                            ball.phase = Phase::Inside;
                        } else if !enters_the_container(ball.pos, ball.dir) {
                            // Outside the container and no longer on a line into it:
                            // a bounce off the outside has sent the ball off
                            // across the play space, where there is nothing to
                            // hit. Call it home rather than let it fly away.
                            ball.phase = Phase::Home;
                        }
                    }
                    // Only the window lets a ball out, so a ball outside the
                    // cube has left through it.
                    Phase::Inside => {
                        if !Face::contains_point(ball.pos) {
                            ball.phase = Phase::Home;
                        }
                    }
                    Phase::Home => {}
                }
                (from, ball.pos, ball.phase)
            };

            // A device has no volume: crossing into its cell is the trigger.
            if phase != Phase::Home {
                if let Some(cell) = balls::entered_device(&self.field, from, pos) {
                    self.reach_device(cell, slot, commands, events);
                }
            }

            // A ball on its way home has left the container: it is the game that
            // flies it, in the play space, so that a container the player is still
            // working cannot drag it off its line (see the game's
            // `rules::fly_home`). The rules say when a ball is home, and when it
            // has arrived; the distance is the same in either space.
            if phase == Phase::Home && (self.muzzle - pos).length() <= RETURN_ARRIVAL {
                collected.push(slot);
                events.push(Event::Collected { at: self.muzzle });
            }
        }
        collected
    }

    /// Take one hit point off the block a ball touched.
    fn damage(&mut self, cell: (i32, i32, i32), events: &mut Vec<Event>) {
        if self.field.get(cell.0, cell.1, cell.2).block().is_none() {
            return;
        }
        self.round_contact = true;
        let destroyed = self.field.damage(cell.0, cell.1, cell.2);
        if destroyed {
            self.blocks_smashed = self.blocks_smashed.saturating_add(1);
        }
        self.damage_this_round += 1;
        self.score += SCORE_PER_BLOCK_HIT;
        self.field_dirty = true;
        self.since_impact = 0.0;
        events.push(Event::Hit { cell, destroyed });
    }

    /// A ball reached a device's cell: do what the device does.
    ///
    /// A laser and a scrambler work for every ball that reaches them, and their
    /// own flag only records that the round reached them, which is what makes
    /// them leave with it. The pickup is settled on the spot.
    fn reach_device(
        &mut self,
        at: (i32, i32, i32),
        slot: usize,
        commands: &mut Vec<BallCommand>,
        events: &mut Vec<Event>,
    ) {
        let Some(device) = self.field.get(at.0, at.1, at.2).device() else {
            return;
        };
        self.round_contact = true;
        self.since_impact = 0.0;
        match device {
            Device::Laser { .. } => {
                let Some(shot) = devices::trigger_laser(&mut self.field, at) else {
                    return;
                };
                self.damage_this_round = self
                    .damage_this_round
                    .saturating_add(shot.cells.len() as u32);
                self.blocks_smashed = self
                    .blocks_smashed
                    .saturating_add(u64::from(shot.destroyed));
                self.score += shot.cells.len() as u64 * SCORE_PER_BLOCK_HIT;
                self.field_dirty = true;
                events.push(Event::Laser { at, shot });
            }
            Device::BallPickup => {
                self.field.set(at.0, at.1, at.2, Entry::Empty);
                self.field_dirty = true;
                let container = MAGAZINE_MAX
                    .saturating_sub(self.magazine)
                    .saturating_sub(self.bonus);
                self.bonus += BALL_PICKUP_BONUS.min(container);
                events.push(Event::BallPickup { at });
            }
            Device::Scrambler { .. } => {
                // A ball this scrambler has just sent somewhere new keeps its
                // line until it has flown clear of it: a turn that would keep a
                // ball boxed in by blocks is one the ball never gets. See
                // [`SCATTER_LOCK_CELLS`].
                if self.balls[slot].scatter.holds_off(at) {
                    return;
                }
                devices::mark_scrambler_triggered(&mut self.field, at);
                self.field_dirty = true;
                let cone = self.scatter_cone();
                let Sim { balls, rng, .. } = self;
                let ball = &mut balls[slot];
                ball.dir = devices::scattered_direction(ball.entry, cone, rng);
                ball.scatter = ScatterLock {
                    cell: at,
                    secs: SCATTER_LOCK_CELLS * CELL / ball.speed,
                };
                commands.push(BallCommand::Steer {
                    id: ball.id,
                    dir: ball.dir,
                    speed: ball.speed,
                });
                events.push(Event::Scrambled {
                    pos: ball.pos,
                    spawned_at: None,
                });
            }
            Device::Golden { .. } => {
                self.field.set(at.0, at.1, at.2, Entry::Empty);
                self.field_dirty = true;
                events.push(Event::GoldenFound { at });
            }
        }
    }

    /// Let the next ball of the volley out of the muzzle.
    ///
    /// A frame can be long enough for more than one ball to be due, so the
    /// timer is drained rather than sampled once.
    ///
    /// There is no separate cap on how many balls can be in the air: a run at
    /// the magazine's maximum puts all 99 out at once, one ball every
    /// [`STREAM_INTERVAL`].
    fn emit(&mut self, dt: f32, commands: &mut Vec<BallCommand>, events: &mut Vec<Event>) {
        if self.pending == 0 {
            return;
        }
        self.emit_timer -= dt;
        while self.emit_timer <= 0.0 && self.pending > 0 {
            let id = self.next_ball_id;
            self.next_ball_id += 1;
            self.balls.push(Ball::with_ball_type(
                id,
                self.volley,
                self.aim,
                self.ball_type,
            ));
            commands.push(BallCommand::Spawn {
                id,
                muzzle: self.volley,
                aim: self.aim,
                ball_type: self.ball_type,
            });
            events.push(Event::BallFired {
                at: self.volley,
                dir: self.aim,
            });
            self.pending -= 1;
            self.emit_timer += STREAM_INTERVAL;
        }
    }

    /// If a ball in the container has hit nothing for a while, put a scrambler in
    /// the way and send it somewhere new. Done again on every further stall.
    ///
    /// The intervention belongs to the container, so it only runs while a ball is in
    /// it: a ball still outside — on its way in from a container the player holds
    /// far away, or on its way home — has nothing out there to reach, and
    /// nowhere legal for a device to go. The count waits with the ball, so a
    /// shot that takes a while to arrive still gets the whole timeout.
    fn watch_for_stall(
        &mut self,
        dt: f32,
        commands: &mut Vec<BallCommand>,
        events: &mut Vec<Event>,
    ) {
        if self.tutorial {
            self.since_impact = 0.0;
            return;
        }
        let Some(stalled) = self.balls.iter().position(Ball::inside) else {
            self.since_impact = 0.0;
            return;
        };
        self.since_impact += dt;
        if self.since_impact < LOOP_TIMEOUT {
            return;
        }
        self.since_impact = 0.0;

        let mut spawned_at = None;
        let probe = self.balls[stalled].clone();
        if let Some(cell) = balls::free_cell_ahead(&self.field, &probe) {
            self.field.set(
                cell.0,
                cell.1,
                cell.2,
                Entry::Device(Device::triggered_scrambler()),
            );
            self.field_dirty = true;
            spawned_at = Some(cell);
        }
        // The stalled ball is scattered around the line its shot came in on,
        // exactly as a scrambler would do to it.
        let pos = self.balls[stalled].pos;
        let entry = self.balls[stalled].entry;
        let dir = devices::scattered_direction(entry, self.scatter_cone(), &mut self.rng);
        let ball = &mut self.balls[stalled];
        ball.dir = dir;
        // The scrambler the cube just put in the ball's way did this, so the
        // ball owes it the same clear run it owes any other: the intervention
        // is one throw, and the ball keeps the line it was given.
        ball.scatter = match spawned_at {
            Some(cell) => ScatterLock {
                cell,
                secs: SCATTER_LOCK_CELLS * CELL / ball.speed,
            },
            None => ScatterLock::default(),
        };
        commands.push(BallCommand::Steer {
            id: ball.id,
            dir,
            speed: ball.speed,
        });
        events.push(Event::Scrambled { pos, spawned_at });
    }

    pub(super) fn end_round(&mut self, events: &mut Vec<Event>) {
        // The round that just finished. It is what the round-ended event and
        // the summary both name, so a run that ends here reports the round the
        // player actually played rather than the one they never got to.
        let played = self.round;
        self.last_round_secs = self.elapsed - self.round_started_at;
        self.round_started_at = self.elapsed;
        self.best_round_damage = self.best_round_damage.max(self.damage_this_round);
        let dealt_damage = self.damage_this_round > 0;
        self.damage_this_round = 0;
        self.round_contact = false;
        self.score_at_round_start = self.score;
        self.smashed_at_round_start = self.blocks_smashed;
        self.round = played + 1;
        self.since_impact = 0.0;
        self.emit_timer = 0.0;
        // A device that was reached this round does not carry into the next
        // one: the laser that fired and the scrambler that scrambled leave with
        // the round that used them, and the anti-loop's own scrambler goes with
        // them too. A device nobody reached stays where it is.
        if devices::sweep_triggered(&mut self.field) > 0 {
            self.field_dirty = true;
        }
        // What the round won is live from the next one, within the run's cap.
        self.magazine = self.magazine.saturating_add(self.bonus).min(MAGAZINE_MAX);
        self.bonus = 0;

        // A tutorial lesson is one fixed field. Its round still ends here — the
        // last ball is home and every device used is cleared — but the next
        // layout belongs to the tutorial state machine, not to a scatter.
        if self.tutorial {
            self.state = State::Ready;
            events.push(Event::RoundEnded {
                round: played,
                dealt_damage,
            });
            return;
        }

        // The field grows: this round's blocks land at random positions in the
        // container, one hit point tougher than the round before, along with a ball
        // pickup while the run is below its maximum and up to three devices.
        self.batches += 1;
        let ordinal = self.batches;
        let before = self.field.entries().to_vec();
        // A pickup still waiting in the container is a ball the player can still win.
        // Counting it with the magazine is what makes the 98th pickup the last:
        // the run never scatters a pickup that could take the total past 99.
        let ball_slots = self.magazine as usize + self.field.count_pickups();
        let with_pickup = ball_slots < MAGAZINE_MAX as usize;
        let gen = match self.mode {
            super::GameMode::Arcade => self.field.scatter_with(
                super::grid::blocks_per_round(ordinal),
                ordinal,
                &mut self.rng,
                with_pickup,
                self.devices,
            ),
            super::GameMode::Endless if self.field.count_filled() < ENDLESS_SPAWN_LIMIT => {
                self.field.scatter_with(
                    ENDLESS_BLOCKS_PER_ROUND,
                    ordinal,
                    &mut self.rng,
                    with_pickup,
                    self.devices,
                )
            }
            super::GameMode::Endless => super::generate::RoundGen::default(),
        };
        let new_blocks = self
            .field
            .entries()
            .iter()
            .enumerate()
            .filter_map(|(at, entry)| {
                (before[at].block().is_none() && entry.block().is_some())
                    .then(|| super::grid::cell_of(at))
            })
            .collect();
        self.field_dirty = true;
        events.push(Event::Grown { gen, new_blocks });
        events.push(Event::RoundEnded {
            round: played,
            dealt_damage,
        });

        // The container is full: every cell of the inner container holds something, so
        // there is nowhere left for the field to stand and the run is over.
        self.state = match self.mode {
            super::GameMode::Arcade if self.field.is_full() => State::Lost,
            _ => State::Ready,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_round_banks_its_gain_into_the_next_rounds_standing_totals() {
        let mut sim = Sim::new(1);
        sim.score_at_round_start = 100;
        sim.score = 223;
        sim.smashed_at_round_start = 12;
        sim.blocks_smashed = 20;
        assert_eq!(sim.score_before_round(), 100);
        assert_eq!(sim.score_this_round(), 123);
        assert_eq!(sim.smashed_before_round(), 12);
        assert_eq!(sim.smashed_this_round(), 8);

        sim.end_round(&mut Vec::new());

        assert_eq!(sim.score_before_round(), sim.score);
        assert_eq!(sim.score_this_round(), 0);
        assert_eq!(sim.smashed_before_round(), sim.blocks_smashed);
        assert_eq!(sim.smashed_this_round(), 0);
    }
}
