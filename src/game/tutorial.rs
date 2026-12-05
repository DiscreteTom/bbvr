//! The staged first-run tutorial.
//!
//! Tutorial rounds use the normal simulation, but their fields are authored and
//! their round ends do not scatter. This module owns the lesson sequence: hide
//! the container behind a one-line HUD, show the next fixed field, wait for the
//! player's shot and all rewards to come home, then either retry the same field
//! or advance.

use draclyn::ecs::prelude::{Entity, Resource, World};

use crate::game::components::Game;
use crate::game::flow::{self, Run};
use crate::game::i18n::Key;
use crate::game::tuning::ARCADE_INTRO_HOLD_SECS;
use crate::sim::{Event, Sim, TutorialStage};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Instruction,
    Playing,
    WaitingForPickup,
    Failure,
    Complete,
    Leaving,
}

/// The lesson currently standing and whether its HUD or container is up.
#[derive(Resource)]
pub struct Tutorial {
    active: bool,
    stage: TutorialStage,
    installed: Option<TutorialStage>,
    phase: Phase,
    /// The instruction the container's top panel is still wearing.
    hint: Key,
    /// The next instruction, held until its centred HUD starts appearing.
    pending_hint: Option<Key>,
    /// Whether this lesson reached its own scrambler.
    scrambler_triggered: bool,
    root: Option<Entity>,
    shown_for: f32,
}

impl Default for Tutorial {
    fn default() -> Self {
        Self {
            active: false,
            stage: TutorialStage::BreakBlock,
            installed: None,
            phase: Phase::Instruction,
            hint: Key::TutorialFire,
            pending_hint: None,
            scrambler_triggered: false,
            root: None,
            shown_for: 0.0,
        }
    }
}

impl Tutorial {
    #[cfg(test)]
    fn stage(&self) -> TutorialStage {
        self.stage
    }
}

pub fn is_active(world: &World) -> bool {
    world
        .get_resource::<Tutorial>()
        .is_some_and(|tutorial| tutorial.active)
}

pub fn is_open(world: &World) -> bool {
    world
        .get_resource::<Tutorial>()
        .is_some_and(|tutorial| tutorial.root.is_some())
}

/// The lesson text the container's top panel wears while the tutorial is live.
pub(crate) fn container_hint(world: &World) -> Option<Key> {
    let tutorial = world.get_resource::<Tutorial>()?;
    if !tutorial.active {
        return None;
    }
    if tutorial.pending_hint.is_some() && super::fade::panel_alpha(world) > 0.0 {
        tutorial.pending_hint
    } else {
        Some(tutorial.hint)
    }
}

/// Whether the tutorial is holding fire while the pickup's reward ball lands.
pub(crate) fn blocks_fire(world: &World) -> bool {
    world
        .get_resource::<Tutorial>()
        .is_some_and(|tutorial| tutorial.active && tutorial.phase == Phase::WaitingForPickup)
}

/// Mark the freshly installed `BreakBlock` simulation as the live tutorial.
pub(crate) fn begin(world: &mut World, stage: TutorialStage) {
    let tutorial = Tutorial {
        active: true,
        stage,
        installed: Some(stage),
        phase: Phase::Instruction,
        hint: instruction_key(stage),
        pending_hint: None,
        scrambler_triggered: false,
        root: None,
        shown_for: 0.0,
    };
    if world.get_resource::<Tutorial>().is_some() {
        *world.resource_mut::<Tutorial>() = tutorial;
    } else {
        world.insert_resource(tutorial);
    }
    super::container_score::set_controls_visible(world, false);
}

/// Build the HUD for the instruction the tutorial is currently ready to show.
pub(crate) fn open_instruction(world: &mut World) {
    let Some((active, phase, stage)) = world
        .get_resource::<Tutorial>()
        .map(|tutorial| (tutorial.active, tutorial.phase, tutorial.stage))
    else {
        return;
    };
    if !active
        || is_open(world)
        || !matches!(phase, Phase::Instruction | Phase::Failure | Phase::Complete)
    {
        return;
    }
    let key = match phase {
        Phase::Failure => Key::TutorialRetry,
        Phase::Complete => Key::TutorialComplete,
        Phase::Instruction => instruction_key(stage),
        Phase::Playing | Phase::WaitingForPickup | Phase::Leaving => return,
    };
    let root = super::arcade_intro::message_panel(world, key);
    let mut tutorial = world.resource_mut::<Tutorial>();
    tutorial.root = Some(root);
    tutorial.shown_for = 0.0;
    log::debug!("tutorial instruction up: {stage:?}");
}

/// Stand the current instruction down.
pub(crate) fn close(world: &mut World) {
    let root = world
        .get_resource_mut::<Tutorial>()
        .and_then(|mut tutorial| tutorial.root.take());
    if let Some(root) = root {
        super::fade::dismiss(world, root);
    }
    if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
        tutorial.shown_for = 0.0;
    }
}

/// Leave the tutorial completely, as a normal run or the title does.
pub(crate) fn stop(world: &mut World) {
    if is_open(world) {
        close(world);
    }
    if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
        *tutorial = Tutorial::default();
    }
    super::container_score::set_controls_visible(world, true);
}

/// Evaluate the tutorial when a round's last ball has come home.
pub(crate) fn on_events(world: &mut World, events: &[Event]) {
    let Some((active, phase, stage)) = world
        .get_resource::<Tutorial>()
        .map(|tutorial| (tutorial.active, tutorial.phase, tutorial.stage))
    else {
        return;
    };
    if !active {
        return;
    }
    if phase == Phase::Playing
        && events.iter().any(|event| {
            matches!(
                event,
                Event::Scrambled {
                    spawned_at: None,
                    ..
                }
            )
        })
    {
        world.resource_mut::<Tutorial>().scrambler_triggered = true;
    }
    if phase != Phase::Playing {
        return;
    }
    if !events
        .iter()
        .any(|event| matches!(event, Event::RoundEnded { .. }))
    {
        return;
    }

    match stage {
        TutorialStage::Pickup => {
            // The pickup's own rewarded ball may still be flying home after the
            // player's shot is already back. Wait for both before revealing the
            // block the extra ball is for.
            world.resource_mut::<Tutorial>().phase = Phase::WaitingForPickup;
        }
        TutorialStage::Scrambler if world.resource::<Tutorial>().scrambler_triggered => {
            complete_tutorial(world);
            super::audio::play_tutorial_success(world);
            show_complete(world);
        }
        _ if passed(world, stage) => {
            super::audio::play_tutorial_success(world);
            show_next(world, stage);
        }
        _ => fail_stage(world, stage),
    }
}

fn complete_tutorial(world: &mut World) {
    let newly = {
        let mut meta = world.resource_mut::<super::meta::Meta>();
        let newly = meta.profile.complete_tutorial();
        if !newly.is_empty() {
            meta.dirty = true;
        }
        newly
    };
    if !newly.is_empty() {
        super::meta::flush(world);
        log::info!("tutorial complete: {newly:?} unlocked");
    }
    #[cfg(feature = "steam-runtime")]
    super::steam_achievements::unlock(world, super::steam_achievements::Achievement::Tutorial);
}

/// Advance instructions, pickup flights and the final return on every frame.
pub fn update(world: &mut World, dt: f32) {
    if super::fade::panel_alpha(world) > 0.0 {
        if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
            if let Some(hint) = tutorial.pending_hint.take() {
                tutorial.hint = hint;
            }
        }
    }
    let Some((active, phase, stage)) = world
        .get_resource::<Tutorial>()
        .map(|tutorial| (tutorial.active, tutorial.phase, tutorial.stage))
    else {
        return;
    };
    if !active {
        return;
    }

    match phase {
        Phase::WaitingForPickup => {
            if super::flight::in_flight(world) == 0 {
                super::audio::play_tutorial_success(world);
                install_stage(world, TutorialStage::ExtraBallBlock);
                if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
                    tutorial.stage = TutorialStage::ExtraBallBlock;
                    tutorial.installed = Some(TutorialStage::ExtraBallBlock);
                    tutorial.phase = Phase::Playing;
                    tutorial.hint = instruction_key(TutorialStage::ExtraBallBlock);
                    tutorial.pending_hint = None;
                }
                log::debug!("the pickup returned; the two-hit-point block follows");
            }
        }
        Phase::Instruction | Phase::Failure | Phase::Complete => {
            let fully_visible = super::fade::panel_alpha(world) >= 1.0;
            let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() else {
                return;
            };
            if tutorial.root.is_none() {
                return;
            }
            if !fully_visible {
                tutorial.shown_for = 0.0;
                return;
            }
            let needs_stage =
                tutorial.phase == Phase::Instruction && tutorial.installed != Some(tutorial.stage);
            if needs_stage {
                let next = tutorial.stage;
                drop(tutorial);
                install_stage(world, next);
                let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() else {
                    return;
                };
                tutorial.installed = Some(next);
                tutorial.shown_for += dt.max(0.0);
            } else {
                tutorial.shown_for += dt.max(0.0);
                drop(tutorial);
            }
            let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() else {
                return;
            };
            if tutorial.shown_for < ARCADE_INTRO_HOLD_SECS {
                return;
            }
            let instruction_phase = tutorial.phase;
            tutorial.phase = match instruction_phase {
                Phase::Complete => Phase::Leaving,
                Phase::Instruction | Phase::Failure => Phase::Playing,
                Phase::Playing | Phase::WaitingForPickup | Phase::Leaving => return,
            };
            drop(tutorial);
            match instruction_phase {
                Phase::Complete => {
                    flow::begin_return_to_title(world);
                    close(world);
                }
                Phase::Failure => {
                    install_stage(world, stage);
                    if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
                        tutorial.installed = Some(stage);
                        tutorial.hint = instruction_key(stage);
                        tutorial.pending_hint = None;
                    }
                    flow::set(world, Run::Playing);
                    super::container_score::set_controls_visible(world, stage.shows_controls());
                    close(world);
                }
                Phase::Instruction => {
                    flow::set(world, Run::Playing);
                    super::container_score::set_controls_visible(world, stage.shows_controls());
                    close(world);
                }
                Phase::Playing | Phase::WaitingForPickup | Phase::Leaving => {}
            }
        }
        Phase::Playing | Phase::Leaving => {}
    }
}

fn passed(world: &World, stage: TutorialStage) -> bool {
    let sim = &world.resource::<Game>().0;
    match stage {
        TutorialStage::Pickup => sim.field.count_pickups() == 0,
        TutorialStage::BreakBlock
        | TutorialStage::ExtraBallBlock
        | TutorialStage::Bounce
        | TutorialStage::Laser => sim.field.count_blocks() == 0,
        TutorialStage::Scrambler => false,
    }
}

fn show_next(world: &mut World, stage: TutorialStage) {
    let next = match stage {
        TutorialStage::BreakBlock => TutorialStage::Pickup,
        TutorialStage::ExtraBallBlock => TutorialStage::Bounce,
        TutorialStage::Bounce => TutorialStage::Laser,
        TutorialStage::Laser => TutorialStage::Scrambler,
        TutorialStage::Pickup | TutorialStage::Scrambler => return,
    };
    let outgoing_controls = stage.shows_controls();
    super::container_score::set_controls_visible(world, outgoing_controls);
    if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
        tutorial.stage = next;
        tutorial.phase = Phase::Instruction;
        tutorial.pending_hint = Some(instruction_key(next));
        tutorial.scrambler_triggered = false;
        tutorial.root = None;
    }
    flow::set(world, Run::Briefing);
    open_instruction(world);
}

fn show_complete(world: &mut World) {
    if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
        tutorial.phase = Phase::Complete;
        tutorial.pending_hint = Some(Key::TutorialComplete);
        tutorial.root = None;
        tutorial.shown_for = 0.0;
    }
    flow::set(world, Run::Briefing);
    open_instruction(world);
}

fn fail_stage(world: &mut World, stage: TutorialStage) {
    super::audio::play_tutorial_failure(world);
    if let Some(mut tutorial) = world.get_resource_mut::<Tutorial>() {
        tutorial.phase = Phase::Failure;
        tutorial.pending_hint = Some(Key::TutorialRetry);
        tutorial.root = None;
        tutorial.shown_for = 0.0;
    }
    flow::set(world, Run::Briefing);
    open_instruction(world);
    log::debug!("tutorial lesson not passed; its field resets: {stage:?}");
}

fn install_stage(world: &mut World, stage: TutorialStage) {
    let ball = world.resource::<Game>().0.ball_type;
    world.resource_mut::<Game>().0 = Sim::tutorial_stage(super::input::fresh_seed(), ball, stage);
    super::growth::clear(world);
    super::score_popup::clear(world);
    super::magazine::reset_round_bonus(world);
    super::container_score::reset_pending(world);
    super::container_score::set_controls_visible(world, stage.shows_controls());
}

fn instruction_key(stage: TutorialStage) -> Key {
    match stage {
        TutorialStage::BreakBlock | TutorialStage::ExtraBallBlock => Key::TutorialFire,
        TutorialStage::Pickup => Key::TutorialPickup,
        TutorialStage::Bounce => Key::TutorialBounce,
        TutorialStage::Laser => Key::TutorialLaser,
        TutorialStage::Scrambler => Key::TutorialScrambler,
    }
}

#[cfg(test)]
mod tests;
