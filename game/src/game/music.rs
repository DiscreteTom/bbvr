//! The background music: one intro, then a loop.
//!
//! The track ships in two parts — an opening phrase and a body — and the play
//! order is **intro, body, body, body, ...**: the intro is heard once, and the
//! body repeats from its end (the engine's `Loop`) for the rest of the session.
//! The design is in `docs/gdd/12-music.md`.
//!
//! The music is the game's own, not a run's. It begins when the app opens on the
//! main menu, carries across runs (starting a run does not restart it), and is
//! held and let go with the pause. It starts over from the intro when the player
//! comes back to the main menu from a scored run, so every sitting at the menu
//! opens on the beginning. Leaving the tutorial keeps the current part playing.

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::{
    AudioSink, AudioSinkPlayback, AudioSource, AudioStreamPlayer, PlaybackMode, PlaybackSettings,
    Volume,
};

use crate::assets::bgm::{SHANGHAI_NIGHTS_PART_1, SHANGHAI_NIGHTS_PART_2};
use crate::game::flow::{self, Run};
use crate::game::settings::Settings;

/// The mixing bus the music routes to, under the root `Master` and apart from
/// the effects (see the engine's `guide::audio`).
pub const MUSIC_BUS: &str = "Music";
/// How loud the music plays, under the effects: a bed, not a signal.
const MUSIC_DB: f32 = -10.0;

/// Which of the track's two parts is playing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part {
    /// The opening phrase: heard once at the top of the track.
    Intro,
    /// The body: the part the engine repeats forever.
    Body,
}

impl Part {
    /// The clip this part plays.
    fn clip(self) -> AudioSource {
        match self {
            Part::Intro => SHANGHAI_NIGHTS_PART_1,
            Part::Body => SHANGHAI_NIGHTS_PART_2,
        }
    }

    /// How this part plays: the intro once, the body forever.
    fn mode(self) -> PlaybackMode {
        match self {
            Part::Intro => PlaybackMode::Once,
            Part::Body => PlaybackMode::Loop,
        }
    }
}

/// The part that replaces a finished one: the intro hands off to the body, and
/// the body is the steady state — the engine loops it, so the game spawns
/// nothing after it. Together with [`Part::mode`] this is the whole play order,
/// **intro, body, body, body, ...**.
fn after(part: Part) -> Option<Part> {
    match part {
        Part::Intro => Some(Part::Body),
        Part::Body => None,
    }
}

/// The music, as the game owns it.
#[derive(Resource, Default)]
pub struct Music {
    /// The part being played, and the entity playing it.
    playing: Option<(Entity, Part)>,
    /// The run phase the music last saw, so coming back to the menu can start
    /// the track over.
    phase: Run,
    /// Whether the music should be held still: the pause's own answer, kept so
    /// it lands on a sink that is not there yet, and so it can be read back.
    held: bool,
    /// A tutorial is handing the main menu back to the player. This survives the
    /// fade to the title and suppresses the usual restart there.
    keep_on_title: bool,
}

impl Music {
    /// The entity playing the track, if one is.
    pub(crate) fn playing(&self) -> Option<Entity> {
        self.playing.map(|(entity, _)| entity)
    }
}

/// Leave the current part playing when the interface next reaches the title.
///
/// The tutorial is a lesson, not another sitting at the menu: coming back from
/// it should not replay the track's intro.
pub(crate) fn keep_playing_to_title(world: &mut World) {
    world.resource_mut::<Music>().keep_on_title = true;
}

/// Keep the music with the game: the main menu starts the track at its head, the
/// pause holds it, and the intro hands off to the looping body when it ends.
pub fn update(world: &mut World) {
    let phase = flow::get(world);
    // The pause's own answer, settled before anything spawns a part, so a part
    // born while the run is paused starts held.
    let held = phase == Run::Paused;
    let changed = {
        let mut music = world.resource_mut::<Music>();
        let changed = music.held != held;
        music.held = held;
        changed
    };
    // The track starts from the top when it is not playing yet, and comes back
    // to the top when the game returns to the menu. A run that begins from the
    // menu carries the music on rather than restarting it.
    let (opening, keep_on_title) = {
        let music = world.resource::<Music>();
        let keep_on_title = phase == Run::Title && music.keep_on_title;
        // Nothing is playing yet: the session's music has to come in, wherever
        // the app opened — the menu, or a development switch that skips it.
        let opening = music.playing.is_none()
            // Back at the menu from a scored run: start over from the intro.
            || (phase == Run::Title && music.phase != Run::Title && !keep_on_title);
        (opening, keep_on_title)
    };
    if opening {
        restart(world);
    }
    {
        let mut music = world.resource_mut::<Music>();
        music.phase = phase;
        if keep_on_title {
            music.keep_on_title = false;
        }
    }
    apply_hold(world, held, changed);
    hand_off_to_the_body(world);
}

/// Start the track from the top: the intro once, then the looping body. The
/// first frame has nothing playing and calls it here, and so does every return
/// to the main menu.
fn restart(world: &mut World) {
    if let Some((entity, _)) = world.resource_mut::<Music>().playing.take() {
        if world.get_entity(entity).is_ok() {
            world.despawn(entity);
        }
    }
    let intro = spawn(world, Part::Intro);
    world.resource_mut::<Music>().playing = Some((intro, Part::Intro));
    log::debug!("the music starts");
}

/// Pause the music with the paused run, and let it go when the run resumes, so
/// the track does not play on under the menu while nothing else moves.
///
/// The engine's sink is only there once a part has actually begun, so a hold can
/// fall on a frame with no sink to pause; it is applied again every frame, which
/// also lets a part born held be let go on the frame after it starts.
fn apply_hold(world: &mut World, held: bool, changed: bool) {
    let Some((entity, _)) = world.resource::<Music>().playing else {
        return;
    };
    let Some(sink) = world.get::<AudioSink>(entity) else {
        return;
    };
    if sink.is_paused() == held {
        return;
    }
    if held {
        sink.pause();
    } else {
        sink.play();
    }
    if changed {
        if held {
            log::debug!("the music holds with the pause");
        } else {
            log::debug!("the music resumes");
        }
    }
}

/// The intro is heard once: when it ends, retire it and start the body, which
/// the engine's `Loop` mode repeats forever. The body is the music's steady
/// state, so nothing follows it.
fn hand_off_to_the_body(world: &mut World) {
    let Some((entity, part)) = world.resource::<Music>().playing else {
        return;
    };
    let Some(next) = after(part) else {
        return;
    };
    // An entity that is gone rather than finished is the clip having been taken
    // away, not played out: stop tracking it instead of starting the body under
    // a lost intro.
    if world.get_entity(entity).is_err() {
        world.resource_mut::<Music>().playing = None;
        return;
    }
    // A missing sink means the engine has not begun the clip yet — a frame that
    // has not reached the audio pass, or a run with no output device — so the
    // intro cannot be over. A sink that reports empty is the clip having played
    // to its end, and a held sink is never empty, so a pause keeps the intro
    // where it was.
    let over = world
        .get::<AudioSink>(entity)
        .is_some_and(|sink| sink.empty());
    if !over {
        return;
    }
    world.despawn(entity);
    let entity = spawn(world, next);
    world.resource_mut::<Music>().playing = Some((entity, next));
    log::debug!("the music loops");
}

/// Spawn one part of the track on the music bus, returning its entity.
fn spawn(world: &mut World, part: Part) -> Entity {
    let held = world.resource::<Music>().held;
    let level = level_of(world);
    world
        .spawn((
            AudioStreamPlayer::new(part.clip()),
            settings(part.mode(), held, level),
        ))
        .id()
}

/// The playback settings every part of the track wears: played on the music
/// bus, at the music's own level under the effects, starting held if the run is
/// paused.
fn settings(mode: PlaybackMode, held: bool, level: f32) -> PlaybackSettings {
    let base = match mode {
        PlaybackMode::Loop => PlaybackSettings::LOOP,
        _ => PlaybackSettings::ONCE,
    };
    let play = base.with_bus(MUSIC_BUS).with_volume(volume(level));
    if held {
        play.paused()
    } else {
        play
    }
}

/// The volume a part of the track plays at, for the player's music level.
///
/// The music's own level is a bed under the effects, so the slider scales *that*
/// rather than replacing it: the mix the game was tuned with is what a level of
/// `1.0` plays.
pub fn volume(level: f32) -> Volume {
    Volume::Linear(Volume::Decibels(MUSIC_DB).to_linear() * super::audio::level_gain(level))
}

/// Set the level of the part that is playing, if there is one.
///
/// A bus's volume only reaches a sound that has not started yet, and the track
/// is one long stream, so the player's level has to land on the sink itself
/// while it plays (see [`super::audio::apply_levels`]).
pub fn apply_level(world: &mut World, level: f32) {
    let Some(entity) = world.resource::<Music>().playing() else {
        return;
    };
    if let Some(mut sink) = world.get_mut::<AudioSink>(entity) {
        sink.set_volume(volume(level));
    }
}

/// The player's music level, `0.0`..=`1.0`.
fn level_of(world: &World) -> f32 {
    world
        .get_resource::<Settings>()
        .map(|settings| settings.0.music)
        .unwrap_or(1.0)
        .clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests;
