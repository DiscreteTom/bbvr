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

use crate::game::clips::{blip, call, chime, encode_wav, sweep, thud, warble};
use crate::game::components::Game;
use crate::game::settings::Settings;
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

/// The clips, plus the state that makes a shot sound like one phrase.
#[derive(Resource)]
pub struct Sfx {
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
    /// Impacts in the current run of hits, for the rising pitch.
    chain: u32,
    last_impact: f32,
}

impl Sfx {
    pub fn new() -> Self {
        // One voice for every block: a wooden knock, and a brighter, longer
        // ring for the hit that breaks it.
        Self {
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
            chain: 0,
            last_impact: -10.0,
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
/// the room's own faces, which the rules never see — a wall takes no damage —
/// but which the player hears all the same.
pub fn play(world: &mut World, events: &[Event], walls: &[Vec3]) {
    let now = world
        .get_resource::<Game>()
        .map(|game| game.0.elapsed)
        .unwrap_or(0.0);
    let lost = world
        .get_resource::<Game>()
        .map(|game| game.0.state == crate::sim::State::Lost)
        .unwrap_or(false);
    let mut impacts = 0;
    let mut queued: Vec<Play> = Vec::new();

    {
        let mut sfx = world.resource_mut::<Sfx>();
        for event in events {
            match event {
                Event::Hit { cell, destroyed } => {
                    if impacts >= IMPACT_BUDGET {
                        continue;
                    }
                    impacts += 1;
                    let (clip, speed) = sfx.impact(now, *destroyed);
                    queued.push(Play::At {
                        clip,
                        cell: *cell,
                        volume: Volume::Decibels(-7.0),
                        speed,
                    });
                }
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
                Event::Scrambled { pos, .. } => queued.push(Play::AtLocal {
                    clip: sfx.warble.clone(),
                    at: *pos,
                    volume: Volume::Decibels(-5.0),
                    speed: 1.0,
                }),
                Event::Recalled => {
                    // The whole volley is coming home at once, from wherever
                    // each ball had got to, so the moment is heard from
                    // everywhere rather than from a place in the room.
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
                    if lost {
                        queued.push(Play::Flat {
                            clip: sfx.loss.clone(),
                            volume: Volume::Decibels(-4.0),
                            speed: 1.0,
                        });
                    } else if !dealt_damage {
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
                _ => {}
            }
        }
        // The room's own walls, in the same voice and the same phrase as the
        // blocks: a bounce off the cube is an impact like any other, and the
        // player reads the volley by ear while they look elsewhere.
        for at in walls {
            if impacts >= IMPACT_BUDGET {
                break;
            }
            impacts += 1;
            let (clip, speed) = sfx.impact(now, false);
            queued.push(Play::AtLocal {
                clip,
                at: *at,
                volume: Volume::Decibels(-7.0),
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
                world.spawn((
                    AudioStreamPlayer2D::new(clip),
                    settings(volume, speed),
                    Transform {
                        translation: at,
                        ..Default::default()
                    },
                ));
            }
            Play::AtLocal {
                clip,
                at,
                volume,
                speed,
            } => {
                world.spawn((
                    AudioStreamPlayer2D::new(clip),
                    settings(volume, speed),
                    Transform {
                        translation: at,
                        ..Default::default()
                    },
                ));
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

    /// A bounce off the room's own wall gets the same voice a block impact gets,
    /// placed where the ball struck it. The wall is the one contact with no
    /// event: nothing about it reaches the rules, so the sound is fed in
    /// directly.
    #[test]
    fn a_wall_bounce_plays_an_impact_where_the_ball_struck() {
        let mut world = audio_world();
        let at = Vec3::new(0.4, 0.0, 0.42);

        play(&mut world, &[], std::slice::from_ref(&at));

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

    /// The walls and the blocks share the frame's impact budget: a volley that
    /// is ringing off the cube cannot swamp everything else in the same instant.
    #[test]
    fn wall_bounces_share_the_frame_s_impact_budget() {
        let mut world = audio_world();
        let walls: Vec<Vec3> = (0..10)
            .map(|i| Vec3::new(i as f32 * 0.01, 0.0, 0.4))
            .collect();

        play(&mut world, &[], &walls);

        assert_eq!(
            impact_players(&mut world),
            IMPACT_BUDGET as usize,
            "the frame's budget caps the impacts"
        );
    }
}
