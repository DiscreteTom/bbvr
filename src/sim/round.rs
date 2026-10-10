//! One round: what a volley does to the field, from the physics world's word.
//!
//! The rules that make a *run* — the seed core, aiming, the magazine, the growth
//! of the field — live in [`super`]. This module owns the round itself: reading
//! what the physics world says about the balls, damaging what they touch,
//! triggering what they cross, sending them home, and ending the round when the
//! volley is over and the field grows.

use super::devices::{self, Device};
use super::face::Face;
use super::grid::{Entry, Growth};
use super::tuning::*;
use super::{balls, line_enters_the_room, Ball, BallCommand, BallReport, Event, Phase, Sim, State};

impl Sim {
    /// Advance the rules one frame, against what the physics world reports.
    ///
    /// The reports are the physics engine's word: where each ball is, which way
    /// it is going, and which blocks it started touching. Everything the rules
    /// decide comes back as [`BallCommand`]s for the game to carry out.
    pub fn update(&mut self, dt: f32, reports: &[BallReport]) -> Vec<BallCommand> {
        let dt = dt.clamp(0.0, 0.25);
        let mut commands = Vec::new();
        // Only a volley in flight moves the clock: aiming waits for the player,
        // and a finished run waits for them too.
        if self.state != State::Resolving {
            return commands;
        }
        self.elapsed += dt;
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
        self.emit(dt, &mut commands);
        if self.pending == 0 && self.balls.is_empty() {
            self.end_round(&mut events);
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

            let (id, from, pos, phase, speed) = {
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
                        } else if !line_enters_the_room(ball.pos, ball.dir) {
                            // Outside the room and no longer on a line into it:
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
                (ball.id, from, ball.pos, ball.phase, ball.speed)
            };

            // A device has no volume: crossing into its cell is the trigger.
            if phase != Phase::Home {
                if let Some(cell) = balls::entered_device(&self.field, from, pos) {
                    self.reach_device(cell, slot, commands, events);
                }
            }

            // Home is the one leg of the journey the rules fly.
            if phase == Phase::Home {
                let to_home = self.muzzle - pos;
                let distance = to_home.length();
                if distance <= RETURN_ARRIVAL {
                    collected.push(slot);
                    events.push(Event::Collected);
                } else {
                    commands.push(BallCommand::Steer {
                        id,
                        dir: to_home / distance,
                        speed,
                    });
                }
            }
        }
        collected
    }

    /// Take one hit point off the block a ball touched.
    fn damage(&mut self, cell: (i32, i32, i32), events: &mut Vec<Event>) {
        if self.field.get(cell.0, cell.1, cell.2).block().is_none() {
            return;
        }
        let destroyed = self.field.damage(cell.0, cell.1, cell.2);
        self.damage_this_round += 1;
        self.score += SCORE_PER_DAMAGE;
        if destroyed {
            self.score += SCORE_PER_BLOCK_DESTROYED;
        }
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
        self.since_impact = 0.0;
        match device {
            Device::Laser { .. } => {
                let Some(shot) = devices::trigger_laser(&mut self.field, at) else {
                    return;
                };
                self.score += SCORE_PER_LASER;
                self.field_dirty = true;
                events.push(Event::Laser { at, shot });
            }
            Device::BallPickup => {
                self.field.set(at.0, at.1, at.2, Entry::Empty);
                self.field_dirty = true;
                self.bonus += BALL_PICKUP_BONUS;
                events.push(Event::BallPickup { at });
            }
            Device::Scrambler { .. } => {
                devices::mark_scrambler_triggered(&mut self.field, at);
                self.field_dirty = true;
                let Sim { balls, rng, .. } = self;
                let ball = &mut balls[slot];
                ball.dir = devices::scattered_direction(ball.entry, rng);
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
        }
    }

    /// Let the next ball of the volley out of the muzzle.
    ///
    /// A frame can be long enough for more than one ball to be due, so the
    /// timer is drained rather than sampled once.
    ///
    /// There is no cap on how many balls can be in the air: the magazine has no
    /// maximum, so a run that has grown to a stream has that whole stream out
    /// at once, one ball every [`STREAM_INTERVAL`].
    fn emit(&mut self, dt: f32, commands: &mut Vec<BallCommand>) {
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
            self.pending -= 1;
            self.emit_timer += STREAM_INTERVAL;
        }
    }

    /// If a ball in the room has hit nothing for a while, put a scrambler in
    /// the way and send it somewhere new. Done again on every further stall.
    ///
    /// The intervention belongs to the room, so it only runs while a ball is in
    /// it: a ball still outside — on its way in from a room the player holds
    /// far away, or on its way home — has nothing out there to reach, and
    /// nowhere legal for a device to go. The count waits with the ball, so a
    /// shot that takes a while to arrive still gets the whole timeout.
    fn watch_for_stall(
        &mut self,
        dt: f32,
        commands: &mut Vec<BallCommand>,
        events: &mut Vec<Event>,
    ) {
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
        let dir = devices::scattered_direction(entry, &mut self.rng);
        let ball = &mut self.balls[stalled];
        ball.dir = dir;
        commands.push(BallCommand::Steer {
            id: ball.id,
            dir,
            speed: ball.speed,
        });
        events.push(Event::Scrambled { pos, spawned_at });
    }

    fn end_round(&mut self, events: &mut Vec<Event>) {
        // The round that just finished. It is what the round-ended event and
        // the summary both name, so a run that ends here reports the round the
        // player actually played rather than the one they never got to.
        let played = self.round;
        self.last_round_secs = self.elapsed - self.round_started_at;
        self.round_started_at = self.elapsed;
        self.best_round_damage = self.best_round_damage.max(self.damage_this_round);
        let dealt_damage = self.damage_this_round > 0;
        self.damage_this_round = 0;
        self.score += SCORE_PER_ROUND;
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
        // What the round won is live from the next one.
        self.magazine += self.bonus;
        self.bonus = 0;

        // The box is re-derived from the material still standing, so a whole
        // outer plane the player cleared this round gives that face back.
        self.field.reclaim();

        let Some(target) = self.growth_target() else {
            // No face of the box has room outside it and no empty plane is left
            // inside it: there is nowhere left to grow, and the run is over.
            //
            // This is the run's one ending, and it is measured here, at the
            // growth, rather than the moment the field filled up. A growth that
            // closes the last gap still leaves the player a round: they may
            // shoot the full field open again, and the run only ends when a
            // growth finds nothing it can do.
            self.state = State::Lost;
            events.push(Event::RoundEnded {
                round: played,
                dealt_damage,
            });
            return;
        };

        self.planes += 1;
        let ordinal = self.planes;
        let grown = match target {
            Growth::Inside { axis, at } => self.field.fill_inside(axis, at, ordinal, &mut self.rng),
            Growth::Outside(face) => self.field.extend(face, ordinal, &mut self.rng),
        };
        self.field_dirty = true;
        events.push(Event::Grown {
            target,
            layer: grown,
        });
        events.push(Event::RoundEnded {
            round: played,
            dealt_damage,
        });
        self.state = State::Ready;
    }
}
