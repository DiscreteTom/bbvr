//! The one line of text the player reads.
//!
//! The engine draws screen-space UI into the headset as well as into the
//! preview window, so this single label is the whole interface on both.

use crate::game::components::Aim;
use crate::game::tuning::{AIM_LINE_LEN, SHORT_RAY_LEN};
use crate::sim::trace;
use crate::sim::tuning::AIM_LINE_REFLECTIONS;
use crate::sim::Options;
use crate::sim::{Entry, Sim, State};

/// Longest line the aim can scan, in meters.
pub const SCAN_RANGE: f32 = 60.0;

/// The line the shot would follow: straight, then reflected, up to the tuning
/// value's number of bounces, stopping at the first block or device.
///
/// The player's own settings decide how much of that is shown: the default is
/// the whole reflected line, and the short ray stops at a fixed distance with no
/// reflections at all.
pub fn aim_path(sim: &Sim, aim: &Aim, options: &Options) -> Vec<glam::Vec3> {
    let (reach, reflections) =
        options
            .aim_line
            .reach(AIM_LINE_LEN, SHORT_RAY_LEN, AIM_LINE_REFLECTIONS);
    trace::trace(
        &sim.field,
        aim.muzzle,
        aim.dir,
        reach,
        reflections,
    )
    .points
}

/// The first thing under the aim line, and how far away it is.
pub fn scan(sim: &Sim, aim: &Aim) -> Option<((i32, i32, i32), f32, Entry)> {
    trace::raycast(&sim.field, aim.muzzle, aim.dir, SCAN_RANGE)
}

/// Build the HUD line from the live state.
pub fn text(sim: &Sim, aim: &Aim, scanned: Option<((i32, i32, i32), f32, Entry)>) -> String {
    if sim.state == State::Lost {
        // The summary lives on the shop panel, which is what the player is
        // looking at by now. This line stays blank so the two never overlap.
        return String::new();
    }

    let state = match sim.state {
        // No tutorial text: the entrance is something to look at, not to read.
        State::Beat => "...",
        State::Ready if !aim.in_zone => "OUT OF THE PAD - WALK BACK TO FIRE",
        State::Ready => "READY",
        State::Resolving => "FIRING",
        State::Lost => "",
    };
    let scan = match scanned {
        Some((_, _, Entry::Block(block))) => format!(
            "AIM {} HP{}",
            block.hp,
            if block.shape.is_cut() { " CUT" } else { "" }
        ),
        Some((_, _, Entry::Device(device))) => device.label().to_uppercase(),
        _ => "AIM -".to_string(),
    };

    format!(
        "ROUND {}   ADVANCES {}   BALLS {}   SCORE {}   COINS {}      {}   {} queued / {} flying      {}",
        sim.round,
        sim.advances_left(),
        sim.magazine,
        sim.score,
        sim.coins,
        state,
        sim.pending,
        sim.balls.len(),
        scan
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::Aim;

    #[test]
    fn the_hud_says_nothing_once_the_run_is_over() {
        let mut sim = Sim::new(1);
        let aim = Aim::default();
        let playing = text(&sim, &aim, None);
        assert!(playing.contains("ROUND 1"), "{playing}");

        sim.state = State::Lost;

        assert_eq!(
            text(&sim, &aim, None),
            "",
            "the loss summary belongs to the shop panel, not to the HUD line"
        );
    }

    #[test]
    fn the_short_ray_stops_at_its_own_length_and_never_reflects() {
        let sim = Sim::new(1);
        let aim = Aim {
            muzzle: glam::Vec3::new(0.0, 1.6, -0.5),
            dir: glam::Vec3::NEG_Z,
            ..Default::default()
        };
        let options = Options {
            aim_line: crate::sim::options::AimLine::Short,
            ..Default::default()
        };

        let path = aim_path(&sim, &aim, &options);

        assert_eq!(path.len(), 2, "a straight run, with no bends: {path:?}");
        let drawn = path[0].distance(path[1]);
        assert!(
            (drawn - crate::game::tuning::SHORT_RAY_LEN).abs() < 1e-3,
            "and it stops at the short ray's own length, not at {drawn}"
        );
    }
}
