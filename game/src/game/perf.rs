//! A once-a-second read on where the frame's time is going.
//!
//! A container that has filled up is the hardest frame to reason about from the
//! outside: the same systems run at 90 Hz with a handful of blocks and at half
//! that with a thousand, and which part of the frame grew is invisible from the
//! player's seat. This module keeps the count. One line a second names how long
//! a frame took, how much of it the game's own systems and the physics step
//! each cost, and how much is in the container to draw.
//!
//! It is a measuring instrument, not a rule: nothing reads it back, and every
//! number it writes is a measurement rather than a decision. The line is
//! `bbvr::perf` at `debug`, so it is available when per-frame diagnostics are
//! explicitly enabled without making every session carry a line every second.

use std::time::Duration;
use web_time::Instant;

use draclyn::ecs::prelude::{QueryState, Resource, World};
use draclyn::{InheritedVisibility, Mesh3D, PhysicsWorld3D};

use super::balls::Balls;
use super::components::Game;

/// How much of the frame's own work the meter is willing to call a frame: a
/// stalled process (a breakpoint, a wired-in debugger) has no frame rate worth
/// averaging, so the periods past this are dropped rather than reported as the
/// worst frame.
const LONGEST_FRAME: Duration = Duration::from_secs(1);

/// How often the meter writes a line.
const REPORT_PERIOD: Duration = Duration::from_secs(1);

/// The parts of a frame the meter times apart.
///
/// Three of them, and between them they cover the whole frame: the game's own
/// systems, the engine's render pass, and everything else — the rest of the
/// engine's per-frame work, the loop, and on a headset the wait on the
/// compositor. Splitting "us" from "the engine" from "the picture" is what says
/// which half of a dropped frame grew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The game's own systems: [`super::sync`]'s one driving system.
    Game,
    /// The engine's render pass: the frame's draws, planned and submitted. On a
    /// headset this is also where the frame waits on the graphics driver, so it
    /// carries whatever the GPU has to say about the frame.
    Render,
    /// Everything else: the rest of the engine's per-frame work, the frame
    /// loop's own overhead, and whatever the frame spent waiting to be shown.
    Rest,
}

impl Phase {
    const ALL: [Phase; 3] = [Phase::Game, Phase::Render, Phase::Rest];

    fn index(self) -> usize {
        match self {
            Phase::Game => 0,
            Phase::Render => 1,
            Phase::Rest => 2,
        }
    }
}

/// One window of frames: what the next line will be built from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Window {
    frames: u32,
    frame_ms_sum: f32,
    frame_ms_max: f32,
    phase_ms_sum: [f32; 3],
    phase_ms_max: [f32; 3],
    physics_ms_sum: f32,
    physics_ms_max: f32,
    steps: u32,
}

impl Window {
    /// One frame: how long it took, and what each of its parts cost.
    fn frame(&mut self, frame_ms: f32, phases_ms: [f32; 3]) {
        self.frames += 1;
        self.frame_ms_sum += frame_ms;
        self.frame_ms_max = self.frame_ms_max.max(frame_ms);
        for phase in Phase::ALL {
            let (sum, worst) = (
                &mut self.phase_ms_sum[phase.index()],
                &mut self.phase_ms_max[phase.index()],
            );
            *sum += phases_ms[phase.index()];
            *worst = worst.max(phases_ms[phase.index()]);
        }
    }

    /// A frame's worth of physics steps, however many the frame ran: what they
    /// came to together, and what the slowest of them cost on its own.
    fn physics(&mut self, steps: u32, physics_ms: f32, worst_step_ms: f32) {
        self.steps += steps;
        self.physics_ms_sum += physics_ms;
        self.physics_ms_max = self.physics_ms_max.max(worst_step_ms);
    }

    /// The window, as the numbers a line is written from.
    fn summary(&self) -> Summary {
        let frames = self.frames.max(1) as f32;
        // The physics is reported per *step*, not per frame: how many steps a
        // frame runs is the display's business, and the solver's own cost is
        // what the two times it against.
        let steps = self.steps.max(1) as f32;
        Summary {
            frames: self.frames,
            seconds: self.frame_ms_sum / 1000.0,
            frame_ms: self.frame_ms_sum / frames,
            worst_frame_ms: self.frame_ms_max,
            phases_ms: Phase::ALL.map(|phase| self.phase_ms_sum[phase.index()] / frames),
            worst_phases_ms: Phase::ALL.map(|phase| self.phase_ms_max[phase.index()]),
            physics_ms: self.physics_ms_sum / steps,
            worst_physics_ms: self.physics_ms_max,
            steps_per_frame: self.steps as f32 / frames,
        }
    }
}

/// One window's numbers, ready to write down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Summary {
    /// Frames the window covered.
    pub frames: u32,
    /// Wall-clock seconds those frames took, which is where the rate comes from.
    pub seconds: f32,
    /// Average and worst frame period, in milliseconds. Past the display's own
    /// period is a missed frame.
    pub frame_ms: f32,
    pub worst_frame_ms: f32,
    /// Average and worst time inside each [`Phase`], in milliseconds, indexed by
    /// [`Phase::index`].
    pub phases_ms: [f32; 3],
    pub worst_phases_ms: [f32; 3],
    /// Average and worst physics step, in milliseconds, and how many steps a
    /// frame ran. The times are per step, so the solver's own cost reads the
    /// same whatever rate the display is running at.
    pub physics_ms: f32,
    pub worst_physics_ms: f32,
    pub steps_per_frame: f32,
}

impl Summary {
    /// Frames a second over the window: the same number as the display's rate
    /// when nothing is being dropped.
    pub fn fps(&self) -> f32 {
        if self.seconds <= 0.0 {
            return 0.0;
        }
        self.frames as f32 / self.seconds
    }

    /// One phase's average time, in milliseconds.
    pub fn phase_ms(&self, phase: Phase) -> f32 {
        self.phases_ms[phase.index()]
    }

    /// One phase's worst frame, in milliseconds.
    pub fn worst_phase_ms(&self, phase: Phase) -> f32 {
        self.worst_phases_ms[phase.index()]
    }
}

/// What the container holds, counted once per line rather than once per frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Counts {
    blocks: usize,
    /// Meshes the renderer is asked for, which is the draw count per eye before
    /// its own frustum culling.
    meshes: usize,
    balls: usize,
    /// Colliders in the physics world: the container's six faces, every block, and
    /// every ball. What the broad phase has to sort through each step.
    colliders: usize,
}

/// The meter: the window being built, and where the current frame began.
#[derive(Resource)]
pub struct Perf {
    /// Whether a frame has opened yet. The first `begin` has no frame behind it
    /// to write down, so it only opens the window.
    anchored: bool,
    /// Start of the previous frame, for the period between frames.
    frame_at: Instant,
    /// When the phase in flight began.
    marked_at: Instant,
    /// Start of a physics step in flight, while one runs.
    physics_at: Option<Instant>,
    /// When the window being built opened.
    window_at: Instant,
    window: Window,
    /// This frame's phases, filled in as they are marked off.
    phases_ms: [f32; 3],
    /// Physics steps this frame has finished: they run before the game's update,
    /// so they are folded in when the frame ends.
    physics_ms: f32,
    physics_steps: u32,
    /// The slowest step of this frame.
    physics_step_max: f32,
}

impl Default for Perf {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            anchored: false,
            frame_at: now,
            marked_at: now,
            physics_at: None,
            window_at: now,
            window: Window::default(),
            phases_ms: [0.0; 3],
            physics_ms: 0.0,
            physics_steps: 0,
            physics_step_max: 0.0,
        }
    }
}

impl Perf {
    /// Note the start of a frame: the last one is over, so it is written down
    /// here — this is the one point where every part of it has been marked off,
    /// the render pass included.
    fn begin(&mut self, now: Instant) {
        if self.anchored {
            let period = now.duration_since(self.frame_at);
            // A period this long is a stalled process — a breakpoint, a machine
            // swapping — and not a frame at all: neither it nor the phases
            // inside it are recorded, or one stall would drag a second's worth
            // of averages with it.
            if period < LONGEST_FRAME {
                // Whatever the frame did after its last mark — the engine's own
                // work, the loop, the wait to be shown — is the rest of it.
                self.mark(Phase::Rest, now);
                self.window
                    .frame(period.as_secs_f32() * 1000.0, self.phases_ms);
                // The fixed steps ran before this frame's own systems, so this
                // is where a frame's physics joins its numbers.
                self.window
                    .physics(self.physics_steps, self.physics_ms, self.physics_step_max);
            }
            self.physics_steps = 0;
            self.physics_ms = 0.0;
            self.physics_step_max = 0.0;
        } else {
            self.anchored = true;
            self.window_at = now;
        }
        self.frame_at = now;
        self.marked_at = now;
        self.phases_ms = [0.0; 3];
    }

    /// Note the end of a phase: the time since the last mark is that phase's.
    fn mark(&mut self, phase: Phase, now: Instant) {
        self.phases_ms[phase.index()] += now.duration_since(self.marked_at).as_secs_f32() * 1000.0;
        self.marked_at = now;
    }

    /// Note the end of the frame's own game work, and take the window if a
    /// second of frames has gone by.
    fn end(&mut self, now: Instant) -> Option<Summary> {
        self.mark(Phase::Game, now);
        if now.duration_since(self.window_at) < REPORT_PERIOD {
            return None;
        }
        self.take(now)
    }

    /// Take the window as it stands, and open a new one: what a line is written
    /// from, and where the second after it starts counting.
    fn take(&mut self, now: Instant) -> Option<Summary> {
        if self.window.frames == 0 {
            return None;
        }
        let summary = self.window.summary();
        self.window = Window::default();
        self.window_at = now;
        Some(summary)
    }

    /// Note one finished physics step, which is whole or part of a frame.
    fn physics(&mut self, physics_ms: f32) {
        self.physics_ms += physics_ms;
        self.physics_steps += 1;
        self.physics_step_max = self.physics_step_max.max(physics_ms);
    }
}

/// Note the start of the frame's own systems: the top of [`super::sync`]'s one
/// driving system.
pub fn begin(world: &mut World) {
    let now = Instant::now();
    world.resource_mut::<Perf>().begin(now);
}

/// Note the end of the frame's own systems, and write the line if a second of
/// frames has gone by.
pub fn end(world: &mut World) {
    let now = Instant::now();
    let summary = world.resource_mut::<Perf>().end(now);
    let Some(summary) = summary else {
        return;
    };
    let counts = counts(world);
    log::debug!(target: "bbvr::perf", "{}", line(&summary, &counts));
}

/// A render system, ordered after the engine's own: the frame's draws, planned
/// and submitted. On a headset this is also where the frame waits on the
/// graphics driver, so it carries whatever the GPU has to say about the frame.
pub fn render_end(mut perf: draclyn::ecs::prelude::ResMut<Perf>) {
    perf.mark(Phase::Render, Instant::now());
}

/// A fixed-update system ordered before the physics pipeline: physics is timed
/// from here to the end of the engine's own step.
pub fn physics_begin(mut perf: draclyn::ecs::prelude::ResMut<Perf>) {
    perf.physics_at = Some(Instant::now());
}

/// A fixed-update system ordered after the physics pipeline: one step's work,
/// added to the frame it belongs to.
pub fn physics_end(mut perf: draclyn::ecs::prelude::ResMut<Perf>) {
    let Some(at) = perf.physics_at.take() else {
        return;
    };
    let span = at.elapsed().as_secs_f32() * 1000.0;
    perf.physics(span);
}

/// What the container holds this second.
fn counts(world: &mut World) -> Counts {
    let blocks = world.resource::<Game>().0.field.count_blocks();
    let balls = world.resource::<Balls>().count();
    let colliders = world
        .get_resource::<PhysicsWorld3D>()
        .map(|physics| physics.world.colliders.len())
        .unwrap_or(0);
    // The draws, before the renderer's own culling: one per mesh the frame asks
    // for, per eye.
    let mut meshes = QueryState::<(&Mesh3D, Option<&InheritedVisibility>)>::new(world);
    let meshes = meshes
        .iter(world)
        .filter(|(_, inherited)| !InheritedVisibility::hidden(*inherited))
        .count();
    Counts {
        blocks,
        meshes,
        balls,
        colliders,
    }
}

/// The line one window writes.
fn line(summary: &Summary, counts: &Counts) -> String {
    format!(
        "perf: {:.0} fps | frame {:.1} avg / {:.1} worst ms | \
         game {:.2} / {:.2} | render {:.2} / {:.2} | rest {:.2} / {:.2} ms | \
         physics {:.2} / {:.2} ms x{:.2}/frame | \
         {} blocks, {} meshes, {} balls, {} colliders",
        summary.fps(),
        summary.frame_ms,
        summary.worst_frame_ms,
        summary.phase_ms(Phase::Game),
        summary.worst_phase_ms(Phase::Game),
        summary.phase_ms(Phase::Render),
        summary.worst_phase_ms(Phase::Render),
        summary.phase_ms(Phase::Rest),
        summary.worst_phase_ms(Phase::Rest),
        summary.physics_ms,
        summary.worst_physics_ms,
        summary.steps_per_frame,
        counts.blocks,
        counts.meshes,
        counts.balls,
        counts.colliders,
    )
}

#[cfg(test)]
mod tests;
