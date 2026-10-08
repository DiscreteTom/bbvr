//! What the balls are touching, step by step.
//!
//! A touch is a step, not a frame. The physics world takes its own fixed steps
//! whatever the display is doing — sixty a second in the desktop preview and
//! sixty a second on a 90 Hz headset — and a ball caught on a block is in
//! contact for every one of those steps. Reading the contact once a frame would
//! grind a wedged ball down faster the faster the display ran, which is not
//! something the player can see in the room. Reading it per step is the design's
//! own rule: a ball wedged in a pocket touches its neighbours many times a
//! second, and each of those touches is a hit point.
//!
//! The engine offers two readings of a step, and a touch needs both:
//!
//! - [`StepCollisionEvents3D`] is what that step *began* (and ended): the only
//!   word on a contact that was made and broken inside one step, which is every
//!   clean bounce.
//! - [`PhysicsWorld3D::contacts`] is what is *still* touching at the end of it:
//!   the ball squeezed into a face, which the engine announced once and then had
//!   nothing more to say about.
//!
//! The two are folded together here, per step, so a block a ball both bounced
//! off and stayed on counts once for that step, and the frame's worth is handed
//! to the rules in one piece. The rules never see a frame: they see the touches
//! of the steps the frame took.

use std::collections::HashMap;

use draclyn::ecs::prelude::{Resource, World};
use draclyn::{PhysicsWorld3D, StepCollisionEvents3D};

use crate::game::balls::{BallBody, Balls};
use crate::game::field::Cell;

/// The touches the frame's steps have produced so far, and the step they are up
/// to date with.
///
/// One entry per step a ball spent on a block, so a ball that stays on one for
/// three steps is in the list three times: that is three hit points, and the
/// rules read it that way. Taken — and so emptied — once a frame, by the rules.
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

/// One physics step: note every block each ball touched during it.
///
/// A system of the fixed update, ordered after the step, so the engine's own
/// step batch and the world's contact state both describe this step and no
/// other.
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
    // What the step began. A bounce that was over by the end of the step is
    // here, and nowhere else.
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
    // What the step ended with. A ball that is still pressed against a block
    // has been in contact since the step its contact began on.
    if let Some(physics) = world.get_resource::<PhysicsWorld3D>() {
        for (id, entity) in world.resource::<Balls>().live() {
            for other in physics.contacts(entity) {
                let Some(cell) = world.get::<Cell>(other) else {
                    continue;
                };
                hits.entry(id).or_default().push(cell.0);
            }
        }
    }

    let mut touches = world.resource_mut::<Touches>();
    touches.step = step;
    for (ball, mut cells) in hits {
        // One touch per block per step: a contact that both began on this step
        // and is still going is one touch, not two.
        cells.sort_unstable();
        cells.dedup();
        touches.hits.entry(ball).or_default().extend(cells);
    }
}
