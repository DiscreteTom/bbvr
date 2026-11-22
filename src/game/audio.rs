//! Playing the sound the cube makes.
//!
//! The clips themselves are synthesised in [`clips`](crate::game::clips); this
//! is what decides *when* each one plays, where in the play space it is heard
//! from, and how a shot's run of impacts turns into one rising phrase.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{
    AudioBusLayout, AudioSource, AudioStreamPlayer, AudioStreamPlayer2D, PlaybackMode,
    PlaybackSettings, Transform, Volume,
};
use glam::Vec3;

use crate::game::clips::{blip, call, chime, encode_wav, home, sweep, thud, warble};
use crate::game::components::Game;
use crate::game::settings::Settings;
use crate::game::touches::WallHit;
use crate::sim::{Event, Rng};

/// The mixing bus every sound effect routes to, beside the music's own (see
/// [`super::music`]), so the two levels move apart.
pub const SFX_BUS: &str = "Sfx";

/// Most impact sounds allowed to start in one frame, so a long bounce does not
/// spawn hundreds of players a second.
const IMPACT_BUDGET: u32 = 4;
/// A gap longer than this ends the rising phrase.
const CHAIN_GAP: f32 = 0.35;
/// How far a single impact's pitch may stray from the phrase's own, either way.
///
/// Every block is the same material, so a stray is what keeps a run of hits
/// from sounding like one sample played over and over.
const IMPACT_PITCH_SPREAD: f32 = 0.10;
/// A small pitch stray keeps a stream of shots from sounding mechanical.
const SHOT_PITCH_SPREAD: f32 = 0.06;
/// A shot is the block-impact voice played a little faster and higher.
const SHOT_BASE_SPEED: f32 = 1.06;
/// A shot is placed at the muzzle, where the player's hand already is.
const SHOT_VOLUME: Volume = Volume::Decibels(-3.0);
/// Every impact uses the same level, whether a block or the container was struck.
const IMPACT_VOLUME: Volume = Volume::Decibels(-7.0);
/// The catch sits just under the shot: clear, but never louder than firing.
const HOME_VOLUME: Volume = Volume::Decibels(-4.0);

/// The clips, plus the state that makes a shot sound like one phrase.
#[derive(Resource)]
pub struct Sfx {
    /// A ball landing back in the gun.
    home: AudioSource,
    /// Every block is the same material: one impact, one shatter, and the two
    /// numbers that vary them — the phrase's rise and a random stray.
    impact: AudioSource,
    shatter: AudioSource,
    advance: AudioSource,
    laser: AudioSource,
    pickup: AudioSource,
    loss: AudioSource,
    /// The flat tone a round that touched nothing gets in place of silence.
    quiet: AudioSource,
    /// A shot being sent somewhere else by a scrambler.
    warble: AudioSource,
    /// The volley being called home.
    call: AudioSource,
    /// The stray in every impact's pitch, so no two hits land on the same note.
    rng: Rng,
    /// The stray in a shot's pitch, separate from the impact phrase.
    shot_rng: Rng,
    /// Impacts in the current run of hits, for the rising pitch.
    chain: u32,
    last_impact: f32,
    /// Impact voices started on this frame, shared by block and wall hits.
    impacts_this_frame: u32,
}

impl Sfx {
    pub fn new() -> Self {
        // One voice for every block: a wooden knock, and a brighter, longer
        // ring for the hit that breaks it.
        Self {
            home: source(&home()),
            impact: source(&blip(520.0, 0.14, 30.0, 0.28)),
            shatter: source(&blip(880.0, 0.20, 18.0, 0.50)),
            advance: source(&thud()),
            laser: source(&sweep(1900.0, 280.0, 0.40, 5.0)),
            pickup: source(&chime()),
            loss: source(&sweep(420.0, 70.0, 0.90, 3.0)),
            quiet: source(&blip(150.0, 0.30, 9.0, 0.0)),
            warble: source(&warble()),
            call: source(&call()),
            rng: Rng::new(0x5F3A_91C7),
            shot_rng: Rng::new(0x9E37_79B9),
            chain: 0,
            last_impact: -10.0,
            impacts_this_frame: 0,
        }
    }

    /// The next note of a shot's rising phrase: the clip an impact plays — the
    /// shatter for one that broke its block, the plain knock otherwise — and the
    /// speed it plays at, which is the phrase's own rise plus a stray.
    ///
    /// One phrase is shared by everything a volley strikes, so a shot that rings
    /// off the cube's walls and bites into its blocks still reads as one run of
    /// impacts.
    fn impact(&mut self, now: f32, destroyed: bool) -> (AudioSource, f32) {
        if now - self.last_impact > CHAIN_GAP {
            self.chain = 0;
        } else {
            self.chain = (self.chain + 1).min(18);
        }
        self.last_impact = now;
        // The rising phrase, plus a stray: the shot sounds like it is doing
        // work, and no two of its hits share a note.
        let stray = 1.0 + (self.rng.unit() * 2.0 - 1.0) * IMPACT_PITCH_SPREAD;
        let speed = (1.0 + self.chain as f32 * 0.045) * stray;
        let clip = if destroyed {
            self.shatter.clone()
        } else {
            self.impact.clone()
        };
        (clip, speed)
    }

    /// A shot voice and the small pitch stray it plays at.
    fn shot_voice(&mut self) -> (AudioSource, f32) {
        let stray = (self.shot_rng.unit() * 2.0 - 1.0) * SHOT_PITCH_SPREAD;
        (self.impact.clone(), SHOT_BASE_SPEED * (1.0 + stray))
    }

    /// Claim one of this frame's impact voices.
    fn reserve_impact(&mut self) -> bool {
        if self.impacts_this_frame >= IMPACT_BUDGET {
            return false;
        }
        self.impacts_this_frame += 1;
        true
    }
}

impl Default for Sfx {
    fn default() -> Self {
        Self::new()
    }
}

/// Play whatever this frame's events call for.
///
/// `events` is the frame's queue, already drained from the simulation. `walls`
/// is the other half of the frame's impacts: the places the volley bounced off
/// the container's own faces, which the rules never see — a wall takes no damage —
/// but which the player hears all the same.
pub fn play(world: &mut World, events: &[Event], walls: &[WallHit]) {
    let now = sound_clock(world);
    let mut queued: Vec<Play> = Vec::new();

    {
        let mut sfx = world.resource_mut::<Sfx>();
        for event in events {
            match event {
                Event::BallFired { at, .. } => {
                    let (clip, speed) = sfx.shot_voice();
                    queued.push(Play::AtLocal {
                        clip,
                        at: *at,
                        volume: SHOT_VOLUME,
                        speed,
                    });
                }
                Event::Collected { at } => queued.push(Play::AtLocal {
                    clip: sfx.home.clone(),
                    at: *at,
                    volume: HOME_VOLUME,
                    speed: 1.0,
                }),
                // Block-impact sound belongs to the shared block-hit feedback,
                // which runs before this batch and reserves the same budget.
                Event::Hit { .. } => {}
                Event::Laser { at, .. } => queued.push(Play::At {
                    clip: sfx.laser.clone(),
                    cell: *at,
                    volume: Volume::Decibels(-3.0),
                    speed: 1.0,
                }),
                Event::BallPickup { at } => queued.push(Play::At {
                    clip: sfx.pickup.clone(),
                    cell: *at,
                    volume: Volume::Decibels(-2.0),
                    speed: 1.0,
                }),
                Event::GoldenFound { at } => queued.push(Play::At {
                    clip: sfx.pickup.clone(),
                    cell: *at,
                    volume: Volume::Decibels(-2.0),
                    speed: 0.8,
                }),
                Event::Scrambled { pos, .. } => queued.push(Play::AtLocal {
                    clip: sfx.warble.clone(),
                    at: *pos,
                    volume: Volume::Decibels(-5.0),
                    speed: 1.0,
                }),
                Event::Recalled => {
                    // The whole volley is coming home at once, from wherever
                    // each ball had got to, so the moment is heard from
                    // everywhere rather than from a place in the container.
                    queued.push(Play::Flat {
                        clip: sfx.call.clone(),
                        volume: Volume::Decibels(-4.0),
                        speed: 1.0,
                    });
                }
                Event::Grown { .. } => {
                    // The field growing is the metronome of the run: one
                    // identical sound every round, so the player never has to
                    // look to know it happened.
                    sfx.chain = 0;
                    queued.push(Play::Flat {
                        clip: sfx.advance.clone(),
                        volume: Volume::Decibels(-5.0),
                        speed: 1.0,
                    });
                }
                Event::Refused { .. } => {
                    // A refused trigger makes the same knock the field's
                    // advance makes: the player reads it as the game saying the
                    // shot did not happen, not as a shot that missed.
                    queued.push(Play::Flat {
                        clip: sfx.advance.clone(),
                        volume: Volume::Decibels(-5.0),
                        speed: 1.0,
                    });
                }
                Event::RoundEnded { dealt_damage, .. } => {
                    sfx.chain = 0;
                    if !dealt_damage {
                        // A round that took nothing off a block gets one flat
                        // tone on top of whatever it bounced off. No penalty and
                        // no other signal: the player reads it as a misfire of
                        // the aim, not as a punishment.
                        queued.push(Play::Flat {
                            clip: sfx.quiet.clone(),
                            volume: Volume::Decibels(-8.0),
                            speed: 1.0,
                        });
                    }
                }
            }
        }
        // The container's own walls, in the same voice and the same phrase as the
        // blocks: a bounce off the cube is an impact like any other, and the
        // player reads the volley by ear while they look elsewhere.
        for wall in walls {
            if !sfx.reserve_impact() {
                break;
            }
            let (clip, speed) = sfx.impact(now, false);
            queued.push(Play::AtLocal {
                clip,
                at: wall.at,
                volume: IMPACT_VOLUME,
                speed,
            });
        }
    }

    for play in queued {
        match play {
            Play::At {
                clip,
                cell,
                volume,
                speed,
            } => {
                let at = super::effects::world_at(world, cell);
                spawn_at(world, clip, at, volume, speed);
            }
            Play::AtLocal {
                clip,
                at,
                volume,
                speed,
            } => {
                spawn_at(world, clip, at, volume, speed);
            }
            Play::Flat {
                clip,
                volume,
                speed,
            } => {
                world.spawn((AudioStreamPlayer::new(clip), settings(volume, speed)));
            }
        }
    }
}

/// Play the arcade failure voice once, when the full container starts its loss
/// sequence.
pub(crate) fn play_loss(world: &mut World) {
    let Some(clip) = world.get_resource::<Sfx>().map(|sfx| sfx.loss.clone()) else {
        return;
    };
    world.spawn((
        AudioStreamPlayer::new(clip),
        settings(Volume::Decibels(-4.0), 1.0),
    ));
}

/// Confirm a tutorial step only after its pass condition has been met.
pub(crate) fn play_tutorial_success(world: &mut World) {
    let Some(clip) = world.get_resource::<Sfx>().map(|sfx| sfx.pickup.clone()) else {
        return;
    };
    world.spawn((
        AudioStreamPlayer::new(clip),
        settings(Volume::Decibels(-2.0), 1.18),
    ));
}

/// Play the same short rejection knock as a refused trigger when a tutorial
/// field resets.
pub(crate) fn play_tutorial_failure(world: &mut World) {
    let Some(clip) = world.get_resource::<Sfx>().map(|sfx| sfx.advance.clone()) else {
        return;
    };
    world.spawn((
        AudioStreamPlayer::new(clip),
        settings(Volume::Decibels(-5.0), 1.0),
    ));
}

/// Start a new frame's shared impact-voice budget.
pub(crate) fn begin_frame(world: &mut World) {
    if let Some(mut sfx) = world.get_resource_mut::<Sfx>() {
        sfx.impacts_this_frame = 0;
    }
}

/// Play the same shot sound the run uses, at a menu ball's muzzle.
///
/// The title is not driven through the run's event queue, but its firing
/// feedback still comes from the same generated clip and mix.
pub(crate) fn play_shot(world: &mut World, at: Vec3) {
    let Some((clip, speed)) = world
        .get_resource_mut::<Sfx>()
        .map(|mut sfx| sfx.shot_voice())
    else {
        return;
    };
    spawn_at(world, clip, at, SHOT_VOLUME, speed);
}

/// Play the run's ball-home sound when a menu ball lands in the muzzle.
pub(crate) fn play_home(world: &mut World, at: Vec3) {
    let Some(clip) = world.get_resource::<Sfx>().map(|sfx| sfx.home.clone()) else {
        return;
    };
    spawn_at(world, clip, at, HOME_VOLUME, 1.0);
}

/// Play the run's collision voice for a menu cube, at the world-space point the
/// ball struck. The menu and a run share the sound bank and its pitch chain.
pub(crate) fn play_impact(world: &mut World, at: Vec3, destroyed: bool) {
    let now = sound_clock(world);
    let Some((clip, speed)) = world
        .get_resource_mut::<Sfx>()
        .and_then(|mut sfx| sfx.reserve_impact().then(|| sfx.impact(now, destroyed)))
    else {
        return;
    };
    spawn_at(world, clip, at, IMPACT_VOLUME, speed);
}

fn sound_clock(world: &World) -> f32 {
    world
        .get_resource::<Game>()
        .map(|game| game.0.elapsed)
        .unwrap_or(0.0)
}

fn spawn_at(world: &mut World, clip: AudioSource, at: Vec3, volume: Volume, speed: f32) {
    world.spawn((
        AudioStreamPlayer2D::new(clip),
        settings(volume, speed),
        Transform {
            translation: at,
            ..Default::default()
        },
    ));
}

enum Play {
    At {
        clip: AudioSource,
        cell: (i32, i32, i32),
        volume: Volume,
        speed: f32,
    },
    AtLocal {
        clip: AudioSource,
        at: Vec3,
        volume: Volume,
        speed: f32,
    },
    Flat {
        clip: AudioSource,
        volume: Volume,
        speed: f32,
    },
}

fn settings(volume: Volume, speed: f32) -> PlaybackSettings {
    PlaybackSettings {
        mode: PlaybackMode::Despawn,
        ..PlaybackSettings::ONCE
            .with_bus(SFX_BUS)
            .with_volume(volume)
            .with_speed(speed)
    }
}

/// A level slider's position as a gain.
///
/// The slider is linear in how loud the sound *reads*, not in the signal: half
/// way up is half as loud, which is a square on the amplitude. A level of `1.0`
/// is the level the sounds were mixed at.
pub fn level_gain(level: f32) -> f32 {
    level.clamp(0.0, 1.0).powi(2)
}

/// Push the player's levels onto the mix: the two buses, and the track that is
/// already playing.
///
/// The engine applies a bus's volume when a sound *starts*, which is what the
/// effects want — the next knock is at the new level — but the music is one
/// stream that began when the session did, so it has to be told directly.
pub fn apply_levels(world: &mut World) {
    let options = world
        .get_resource::<Settings>()
        .map(|settings| settings.0)
        .unwrap_or_default();
    if let Some(mut buses) = world.get_resource_mut::<AudioBusLayout>() {
        buses.set_bus_volume(SFX_BUS, Volume::Linear(level_gain(options.effects)));
        buses.set_bus_volume(
            super::music::MUSIC_BUS,
            Volume::Linear(level_gain(options.music)),
        );
    }
    super::music::apply_level(world, options.music);
}

fn source(samples: &[f32]) -> AudioSource {
    AudioSource::from_bytes(encode_wav(samples))
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::QueryState;
    use draclyn::AudioStreamPlayer2D;

    use crate::sim::Sim;

    /// A world with the sound bank and the run clock the impacts are timed
    /// against, and nothing that draws or plays out loud.
    fn audio_world() -> World {
        let mut world = World::new();
        world.insert_resource(Sfx::new());
        world.insert_resource(Game(Sim::new(1)));
        world
    }

    /// Every impact player standing in the world, at where it was placed.
    fn impacts_at(world: &mut World) -> Vec<Vec3> {
        let mut players = QueryState::<(&Transform, &AudioStreamPlayer2D)>::new(world);
        players
            .iter(world)
            .map(|(transform, _)| transform.translation)
            .collect()
    }

    fn impact_players(world: &mut World) -> usize {
        let mut players = QueryState::<&AudioStreamPlayer2D>::new(world);
        players.iter(world).count()
    }

    /// A bounce off the container's own wall gets the same voice a block impact gets,
    /// placed where the ball struck it. The wall is the one contact with no
    /// event: nothing about it reaches the rules, so the sound is fed in
    /// directly.
    #[test]
    fn a_wall_bounce_plays_an_impact_where_the_ball_struck() {
        let mut world = audio_world();
        let at = Vec3::new(0.4, 0.0, 0.42);
        let hit = WallHit { at };

        play(&mut world, &[], std::slice::from_ref(&hit));

        assert_eq!(
            impacts_at(&mut world),
            vec![at],
            "the wall bounce is heard where the ball met the wall"
        );
    }

    /// A frame with neither a block hit nor a wall bounce makes no sound: the
    /// wall impacts do not invent one.
    #[test]
    fn a_frame_with_no_impacts_says_nothing() {
        let mut world = audio_world();

        play(&mut world, &[], &[]);

        assert_eq!(impact_players(&mut world), 0);
    }

    /// Every ball gets its own shot at the muzzle. A stream therefore sounds
    /// like separate balls leaving the gun, not one sound for the pull.
    #[test]
    fn every_fired_ball_plays_its_own_shot_at_the_muzzle() {
        let mut world = audio_world();
        let first = Vec3::new(0.0, 0.0, -0.8);
        let second = Vec3::new(0.1, 0.0, -0.8);

        play(
            &mut world,
            &[
                Event::BallFired {
                    at: first,
                    dir: Vec3::Z,
                },
                Event::BallFired {
                    at: second,
                    dir: Vec3::Z,
                },
            ],
            &[],
        );

        assert_eq!(
            impacts_at(&mut world),
            vec![first, second],
            "each ball's shot is heard where it left the muzzle"
        );
        let mut settings = QueryState::<&PlaybackSettings>::new(&mut world);
        let speeds: Vec<f32> = settings
            .iter(&world)
            .map(|settings| settings.speed)
            .collect();
        assert_eq!(speeds.len(), 2);
        let lowest = SHOT_BASE_SPEED * (1.0 - SHOT_PITCH_SPREAD);
        let highest = SHOT_BASE_SPEED * (1.0 + SHOT_PITCH_SPREAD);
        assert!(
            speeds
                .iter()
                .all(|speed| (lowest..=highest).contains(speed)),
            "the shot stays close to the impact voice: {speeds:?}"
        );
        assert_ne!(speeds[0], speeds[1], "successive shots vary a little");
    }

    #[test]
    fn a_ball_landing_back_in_the_gun_plays_a_catch_at_the_muzzle() {
        let mut world = audio_world();
        let home = Vec3::new(0.1, 0.2, -0.8);

        play(&mut world, &[Event::Collected { at: home }], &[]);

        assert_eq!(
            impacts_at(&mut world),
            vec![home],
            "the catch is heard where the ball reached the gun"
        );
    }

    #[test]
    fn a_failed_run_plays_the_loss_voice() {
        let mut world = audio_world();

        play_loss(&mut world);

        let mut players = QueryState::<&AudioStreamPlayer>::new(&mut world);
        assert_eq!(
            players.iter(&world).count(),
            1,
            "the failure sequence starts one flat loss voice"
        );
    }

    #[test]
    fn tutorial_steps_have_their_own_success_and_reset_voices() {
        let mut world = audio_world();

        play_tutorial_success(&mut world);
        play_tutorial_failure(&mut world);

        let mut players = QueryState::<&AudioStreamPlayer>::new(&mut world);
        assert_eq!(
            players.iter(&world).count(),
            2,
            "a passed step is confirmed and a failed step is rejected"
        );
    }

    /// The walls and the blocks share the frame's impact budget: a volley that
    /// is ringing off the cube cannot swamp everything else in the same instant.
    #[test]
    fn blocks_and_walls_share_the_frame_s_impact_budget() {
        let mut world = audio_world();
        begin_frame(&mut world);
        play_impact(&mut world, Vec3::ZERO, false);
        play_impact(&mut world, Vec3::X, false);
        let walls: Vec<WallHit> = (0..10)
            .map(|i| WallHit {
                at: Vec3::new(i as f32 * 0.01, 0.0, 0.4),
            })
            .collect();

        play(&mut world, &[], &walls);

        assert_eq!(
            impact_players(&mut world),
            IMPACT_BUDGET as usize,
            "two blocks and then two walls fill the same four-voice budget"
        );
    }
}
