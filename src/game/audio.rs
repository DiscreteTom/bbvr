//! Playing the sound the cube makes.
//!
//! The clips themselves are synthesised in [`clips`](crate::game::clips); this
//! is what decides *when* each one plays, where in the play space it is heard
//! from, and how a shot's run of impacts turns into one rising phrase.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{
    AudioSource, AudioStreamPlayer, AudioStreamPlayer2D, PlaybackMode, PlaybackSettings, Transform,
    Volume,
};
use glam::Vec3;

use crate::game::components::Game;
use crate::game::clips::{blip, chime, encode_wav, reveal, sweep, thud, warble};
use crate::sim::Event;

/// Most impact sounds allowed to start in one frame, so a long bounce does not
/// spawn hundreds of players a second.
const IMPACT_BUDGET: u32 = 4;
/// A gap longer than this ends the rising phrase.
const CHAIN_GAP: f32 = 0.35;

/// The clips, plus the state that makes a shot sound like one phrase.
#[derive(Resource)]
pub struct Sfx {
    /// One impact and one shatter per material family, so a shot's material is
    /// audible: cheap material clicks, heavy material rings.
    impacts: [AudioSource; 4],
    shatters: [AudioSource; 4],
    advance: AudioSource,
    laser: AudioSource,
    pickup: AudioSource,
    loss: AudioSource,
    /// The flat tone a round that touched nothing gets in place of silence.
    quiet: AudioSource,
    /// A type the player has not seen this run arriving.
    reveal: AudioSource,
    /// A shot being sent somewhere else by a scrambler.
    warble: AudioSource,
    /// Impacts in the current run of hits, for the rising pitch.
    chain: u32,
    last_impact: f32,
}

impl Sfx {
    pub fn new() -> Self {
        // Four clearly different families, cheapest first: a dry click, a
        // wooden knock, a hard dull thud, and a heavy low ring.
        let voices = [
            (760.0f32, 0.10f32, 44.0f32, 0.35f32, 1180.0, 0.16, 22.0, 0.55),
            (520.0, 0.14, 30.0, 0.28, 880.0, 0.20, 18.0, 0.50),
            (320.0, 0.18, 22.0, 0.22, 620.0, 0.26, 14.0, 0.45),
            (190.0, 0.26, 13.0, 0.16, 380.0, 0.34, 9.0, 0.40),
        ];
        let impacts = std::array::from_fn(|slot| {
            let (freq, secs, decay, noise, ..) = voices[slot];
            source(&blip(freq, secs, decay, noise))
        });
        let shatters = std::array::from_fn(|slot| {
            let (_, _, _, _, freq, secs, decay, noise) = voices[slot];
            source(&blip(freq, secs, decay, noise))
        });
        Self {
            impacts,
            shatters,
            advance: source(&thud()),
            laser: source(&sweep(1900.0, 280.0, 0.40, 5.0)),
            pickup: source(&chime()),
            loss: source(&sweep(420.0, 70.0, 0.90, 3.0)),
            quiet: source(&blip(150.0, 0.30, 9.0, 0.0)),
            reveal: source(&reveal()),
            warble: source(&warble()),
            chain: 0,
            last_impact: -10.0,
        }
    }
}

impl Default for Sfx {
    fn default() -> Self {
        Self::new()
    }
}

/// Play whatever this frame's events call for.
///
/// `events` is the frame's queue, already drained from the simulation.
pub fn play(world: &mut World, events: &[Event]) {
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
                Event::Hit {
                    cell,
                    destroyed,
                    material,
                    spike,
                } => {
                    if impacts >= IMPACT_BUDGET {
                        continue;
                    }
                    impacts += 1;
                    if now - sfx.last_impact > CHAIN_GAP {
                        sfx.chain = 0;
                    } else {
                        sfx.chain = (sfx.chain + 1).min(18);
                    }
                    sfx.last_impact = now;
                    // The rising phrase, and the material's own register: spike
                    // material sits lower, so expensive work sounds expensive.
                    let mut speed = 1.0 + sfx.chain as f32 * 0.045;
                    if *spike {
                        speed *= 0.72;
                    }
                    let family = family_slot(*material);
                    let clip = if *destroyed {
                        sfx.shatters[family].clone()
                    } else {
                        sfx.impacts[family].clone()
                    };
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
                Event::Beat { element, at } => queued.push(Play::At {
                    clip: sfx.reveal.clone(),
                    cell: *at,
                    // A spike plane's entrance is staged bigger: the same
                    // announcement, an octave down and slower.
                    volume: Volume::Decibels(-4.0),
                    speed: if *element == crate::sim::Element::SpikePlane {
                        0.65
                    } else {
                        1.0
                    },
                }),
                Event::Scrambled { pos, .. } => queued.push(Play::AtLocal {
                    clip: sfx.warble.clone(),
                    at: *pos,
                    volume: Volume::Decibels(-5.0),
                    speed: 1.0,
                }),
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
                Event::RoundEnded { dealt_damage, .. } => {
                    sfx.chain = 0;
                    if lost {
                        queued.push(Play::Flat {
                            clip: sfx.loss.clone(),
                            volume: Volume::Decibels(-4.0),
                            speed: 1.0,
                        });
                    } else if !dealt_damage {
                        // A round that touched nothing has no impact sounds at
                        // all, so it gets one flat tone instead. No penalty and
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
                let at = world
                    .get_resource::<crate::game::components::CubePose>()
                    .map(|pose| pose.to_world(at))
                    .unwrap_or(at);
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
        ..PlaybackSettings::ONCE.with_volume(volume).with_speed(speed)
    }
}

/// Which of the four impact families a material speaks with.
fn family_slot(material: crate::sim::grid::Material) -> usize {
    use crate::sim::grid::Material;
    match material {
        Material::Cheap => 0,
        Material::Mid => 1,
        Material::Dense => 2,
        Material::Heavy => 3,
    }
}

fn source(samples: &[f32]) -> AudioSource {
    AudioSource::from_bytes(encode_wav(samples))
}
