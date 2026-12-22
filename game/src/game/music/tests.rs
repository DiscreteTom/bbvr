//! That the music is the game's own: it opens on the menu, carries across runs,
//! holds with the pause, and starts over when the player comes back to the menu.

use super::*;
use crate::game::flow;
use crate::sim::TutorialStage;
use draclyn::ecs::prelude::QueryState;

/// A world with the music and a run phase, and no output device: the engine
/// starts nothing, so only what the game itself spawns is counted.
fn music_world() -> World {
    let mut world = World::new();
    world.insert_resource(Music::default());
    world.insert_resource(Run::default());
    world
}

/// The number of track parts standing in the world.
fn parts(world: &mut World) -> usize {
    let mut players = QueryState::<&AudioStreamPlayer>::new(world);
    players.iter(world).count()
}

/// The part being played, as the music's own state records it.
fn playing(world: &World) -> Option<Part> {
    world.resource::<Music>().playing.map(|(_, part)| part)
}

/// The entity playing the track.
fn track(world: &World) -> Entity {
    world.resource::<Music>().playing.unwrap().0
}

/// Opening the app lands on the main menu, and the menu is where the music
/// begins: the track comes in on the intro.
#[test]
fn the_menu_brings_the_music_in_on_the_intro() {
    let mut world = music_world();

    update(&mut world);

    assert_eq!(parts(&mut world), 1, "the menu brings the music in");
    assert_eq!(
        playing(&world),
        Some(Part::Intro),
        "and it opens on the intro"
    );
}

/// Starting a run carries the music on rather than restarting it: the same part
/// keeps playing from where the menu left it.
#[test]
fn starting_a_run_carries_the_music_on() {
    let mut world = music_world();
    update(&mut world);
    let started = track(&world);
    let part = playing(&world);

    flow::set(&mut world, Run::Playing);
    update(&mut world);

    assert_eq!(track(&world), started, "the run does not restart the music");
    assert_eq!(playing(&world), part, "it keeps the part it was on");
    assert_eq!(parts(&mut world), 1, "and it is still one track");
}

/// The music comes in wherever the app opens, not only at the menu: the
/// development autoplay and the debug panels skip the title, and a run watched
/// that way still has its music.
#[test]
fn the_music_comes_in_even_when_the_app_opens_past_the_menu() {
    let mut world = music_world();
    flow::set(&mut world, Run::Playing);

    update(&mut world);

    assert_eq!(
        parts(&mut world),
        1,
        "a run opened straight into has music too"
    );
    assert_eq!(playing(&world), Some(Part::Intro), "from the intro");
}

/// The pause holds the run and the music both; resuming lets the music go, and
/// neither is a restart.
#[test]
fn the_pause_holds_the_music_and_resuming_lets_it_go() {
    let mut world = music_world();
    update(&mut world);
    flow::set(&mut world, Run::Playing);
    update(&mut world);
    assert!(!world.resource::<Music>().held, "a run plays the music");
    let started = track(&world);

    flow::set(&mut world, Run::Paused);
    update(&mut world);
    assert!(
        world.resource::<Music>().held,
        "the pause holds the music too"
    );

    flow::set(&mut world, Run::Playing);
    update(&mut world);
    assert!(!world.resource::<Music>().held, "resuming lets it go");
    assert_eq!(track(&world), started, "and the pause is not a restart");
}

/// A finished run leaves the music playing, and coming back to the main menu
/// starts the track over from the intro.
#[test]
fn coming_back_to_the_menu_starts_the_track_over() {
    let mut world = music_world();
    update(&mut world);
    let menu = track(&world);

    flow::set(&mut world, Run::Playing);
    update(&mut world);
    assert_eq!(track(&world), menu, "a run carries the music on");

    flow::set(&mut world, Run::Over);
    update(&mut world);
    assert_eq!(
        track(&world),
        menu,
        "a finished run leaves the music playing"
    );
    assert_eq!(parts(&mut world), 1);

    flow::set(&mut world, Run::Title);
    update(&mut world);
    let back = world.resource::<Music>().playing.unwrap();
    assert_ne!(back.0, menu, "the menu starts the track over");
    assert_eq!(back.1, Part::Intro, "from the intro");
    assert_eq!(parts(&mut world), 1, "the old part is thrown away");
}

/// A tutorial is already part of the current sitting: its return to the title
/// keeps the track where it was instead of replaying the intro.
#[test]
fn returning_from_the_tutorial_keeps_the_track_playing() {
    let mut world = music_world();
    update(&mut world);
    flow::set(&mut world, Run::Playing);
    update(&mut world);
    let started = track(&world);

    crate::game::tutorial::begin(&mut world, TutorialStage::BreakBlock);
    flow::begin_return_to_title(&mut world);
    flow::set(&mut world, Run::Title);
    update(&mut world);

    assert_eq!(
        track(&world),
        started,
        "the tutorial's return does not replay the music"
    );
    assert_eq!(
        parts(&mut world),
        1,
        "and the old part is still the only one"
    );
}

/// *Play again* goes straight back into a run without the menu, so the music
/// carries on rather than starting over.
#[test]
fn playing_again_from_the_summary_carries_the_music_on() {
    let mut world = music_world();
    update(&mut world);
    flow::set(&mut world, Run::Playing);
    update(&mut world);
    let started = track(&world);

    flow::set(&mut world, Run::Over);
    update(&mut world);
    flow::set(&mut world, Run::Playing);
    update(&mut world);

    assert_eq!(track(&world), started, "the next run keeps the same track");
    assert_eq!(parts(&mut world), 1);
}

/// The play order the game owns is `1, 2, 2, 2, ...`: the intro is heard once
/// and the body repeats forever. The repetition is the engine's `Loop` mode;
/// the game's own hand-off is intro once, then body.
#[test]
fn the_play_order_is_the_intro_once_then_the_body_over_and_over() {
    assert_eq!(
        Part::Intro.mode(),
        PlaybackMode::Once,
        "the intro is heard once"
    );
    assert_eq!(
        Part::Body.mode(),
        PlaybackMode::Loop,
        "the body repeats forever"
    );

    let mut order = vec![Part::Intro];
    let mut part = Part::Intro;
    while let Some(next) = after(part) {
        order.push(next);
        part = next;
    }
    assert_eq!(order, vec![Part::Intro, Part::Body], "intro, then body");
    assert_eq!(after(Part::Body), None, "and nothing follows the body");
}

/// The music is played on its own bus, at its own level under the effects.
#[test]
fn the_track_plays_on_the_music_bus_below_the_effects() {
    let play = settings(PlaybackMode::Loop, false, 1.0);
    assert_eq!(play.bus_name(), MUSIC_BUS);
    assert!(
        play.volume.to_linear() < 0.5,
        "the music is a bed, not a signal"
    );
    assert!(
        volume(0.5).to_linear() < play.volume.to_linear(),
        "and the player's level turns that bed down further"
    );
    assert_eq!(volume(0.0).to_linear(), 0.0, "all the way down is silence");
    assert!(!play.paused, "a part not held starts playing");
    assert!(
        settings(PlaybackMode::Once, true, 1.0).paused,
        "a part born while the run is paused starts held"
    );
}

/// Both parts are wired to a shipped clip: the generator embeds the two ogg
/// files, so an empty (or mis-cut) part would be heard as silence.
#[test]
fn the_two_parts_are_wired_to_the_shipped_clips() {
    assert!(!Part::Intro.clip().is_empty(), "the intro has bytes");
    assert!(!Part::Body.clip().is_empty(), "the body has bytes");
    assert!(
        Part::Body.clip().len() > Part::Intro.clip().len(),
        "the loop is the longer half"
    );
}
