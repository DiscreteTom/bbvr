//! The save against a round that is played: what a run is left with when it is
//! written down, and what it does with it once it is picked back up.
//!
//! The format's own tests live beside it in [`super::super::save`]. What is
//! exercised here is the thing the file has to be *for*: a run written down at
//! the end of a round and read back has everything the run had — the field it
//! left standing, the balls the round won it, and the round that comes next.

use super::run::play_at;
use super::*;

/// A round with a pickup struck in it: the one way a run gains a ball.
fn run_with_a_ball_won() -> Sim {
    let mut sim = Sim::new(4);
    sim.field.clear();
    // Straight down the middle of the cube, where the shot goes.
    sim.field
        .set(MID, MID, MID, Entry::Device(crate::sim::Device::BallPickup));
    sim.magazine = 2;
    play_at(&mut sim, Face::NegZ);
    assert_eq!(
        sim.magazine, 3,
        "the pickup was struck, so the run has one more ball"
    );
    sim
}

/// The ball a round's pickup won is in the save, because the save is written
/// once the round's bonus has already joined the magazine. A run picked back up
/// fires it: three balls leave the muzzle of the run that struck a pickup on
/// two.
#[test]
fn the_ball_a_pickup_won_is_in_the_save() {
    let sim = run_with_a_ball_won();

    let save = sim.save();
    assert_eq!(
        save.magazine, 3,
        "the round's +1 is in the save rather than left behind with the round"
    );

    let mut restored = Sim::restore(&save, BallType::Standard);
    let (muzzle, dir) = shot_at(Face::NegZ);
    restored.track(muzzle, dir);
    assert!(restored.fire(muzzle, dir), "the saved run arms");
    let mut flight = Flight::default();
    flight.play_round(&mut restored, STEP);

    assert_eq!(
        flight.spawned.len(),
        3,
        "the whole magazine leaves the muzzle, the picked-up ball included"
    );
    assert_eq!(
        restored.magazine, sim.magazine,
        "and the round that followed leaves the two runs level"
    );
}

/// The save is the whole run, not most of it: a run picked back up plays its
/// next round exactly as the run it was saved from does — the same field to
/// shoot at, the same volley out of the same gun, and the same scatter behind
/// it. The blocks the next scatter lands arrive at the hit points the run's own
/// round had earned, which is the piece of the run no cell in the file names.
#[test]
fn a_run_picked_back_up_plays_on_exactly_as_the_run_it_came_from() {
    let mut original = Sim::new(17);
    // Two rounds spent, so the run has a room of its own, a magazine of its own
    // and a scatter or two behind it.
    play_at(&mut original, Face::NegZ);
    play_at(&mut original, Face::PosY);
    let save = original.save();
    let mut restored = Sim::restore(&save, BallType::Standard);

    // The same round, played by the run and by the run read back.
    play_at(&mut restored, Face::NegX);
    play_at(&mut original, Face::NegX);

    assert_eq!(restored.round, original.round);
    assert_eq!(restored.score, original.score);
    assert_eq!(restored.blocks_smashed, original.blocks_smashed);
    assert_eq!(restored.magazine, original.magazine);
    assert_eq!(restored.best_round_damage, original.best_round_damage);
    assert_eq!(restored.batches, original.batches, "the field is as old");
    assert_eq!(
        restored.field.entries(),
        original.field.entries(),
        "and the room behind it is the room the run grew"
    );
}
