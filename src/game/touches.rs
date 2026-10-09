//! What the balls are touching, one contact at a time.
//!
//! A touch is a *contact*, not a step and not a frame. The engine counts a
//! contact as a transition: [`StepCollisionEvents3D::started`] the physics step
//! a ball and a block begin touching, and `stopped` the step they part. A ball
//! pressed into a face stays in that contact for several steps while the solver
//! works it free, but it is still one contact, and the design asks for one hit
//! point for it. A ball that genuinely rattles leaves and touches again, and
//! each of those touches is its own contact and its own hit point.
//!
//! Reading [`PhysicsWorld3D::contacts`](draclyn::PhysicsWorld3D::contacts)
//! instead would count the *state*: a fast ball stays "in contact" for the two
//! or three steps rapier keeps the pair warm after it has already bounced away
//! (a prediction window of `dt · speed`, plus the contact skin). That is three
//! hit points for one bounce the player can see happen once, and two balls would
//! take a six-hit-point block off in a straight shot. So the sample reads the
//! transitions, and the frame's worth is handed to the rules in one piece.
//!
//! The transitions are read per physics step, in the fixed update, so the count
//! is the physics world's rather than the display's: the same contact is one hit
//! on a 90 Hz headset and in the 60 Hz preview.

use std::collections::HashMap;

use draclyn::ecs::prelude::{Resource, World};
use draclyn::StepCollisionEvents3D;

use crate::game::balls::BallBody;
use crate::game::field::Cell;

/// The contacts the frame's steps have opened so far, and the step they are up
/// to date with.
///
/// One entry per block a ball began touching, so a ball that stays on one for
/// three steps is in the list once: that is one hit point for the whole
/// contact, and the rules read it that way. Taken — and so emptied — once a
/// frame, by the rules.
#[derive(Resource, Default)]
pub struct Touches {
    /// The number of the step the list is up to date with, so a fixed step that
    /// did not advance the world cannot count the same contact twice.
    step: u64,
    hits: HashMap<u32, Vec<(i32, i32, i32)>>,
}

impl Touches {
    /// Take this frame's touches, leaving nothing behind for the next.
    pub fn take(&mut self) -> HashMap<u32, Vec<(i32, i32, i32)>> {
        std::mem::take(&mut self.hits)
    }
}

/// One physics step: note every block each ball *began* touching during it.
///
/// A system of the fixed update, ordered after the step, so the engine's own
/// step batch describes this step and no other.
pub fn sample(world: &mut World) {
    let Some(step) = world
        .get_resource::<StepCollisionEvents3D>()
        .map(|events| events.step())
    else {
        return;
    };
    // The world has not stepped, or has stepped nowhere since the last look: a
    // frame slower than the physics runs the fixed update without advancing it,
    // and repeating the last step's contacts would hand the ball a hit point it
    // did not earn.
    if step == 0 || world.resource::<Touches>().step == step {
        return;
    }

    let mut hits: HashMap<u32, Vec<(i32, i32, i32)>> = HashMap::new();
    // What the step began. A clean bounce that is over before the step ends —
    // and a contact that lasts a dozen steps — are each announced here exactly
    // once.
    if let Some(events) = world.get_resource::<StepCollisionEvents3D>() {
        for (a, b) in events.started() {
            let (ball, other) = match (world.get::<BallBody>(a), world.get::<BallBody>(b)) {
                (Some(ball), None) => (ball.0, b),
                (None, Some(ball)) => (ball.0, a),
                _ => continue,
            };
            let Some(cell) = world.get::<Cell>(other) else {
                continue;
            };
            hits.entry(ball).or_default().push(cell.0);
        }
    }

    let mut touches = world.resource_mut::<Touches>();
    touches.step = step;
    for (ball, mut cells) in hits {
        // One touch per block: the engine announces a contact once, but a step
        // that reported the same pair twice is still one touch.
        cells.sort_unstable();
        cells.dedup();
        touches.hits.entry(ball).or_default().extend(cells);
    }
}
