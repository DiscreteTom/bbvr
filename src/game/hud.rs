//! The one line of text the player reads.
//!
//! The engine draws screen-space UI into the headset as well as into the
//! preview window, so this single label is the whole interface on both.

use crate::game::components::Aim;
use crate::game::tuning::{AIM_LINE_LEN, SHORT_RAY_LEN};
use crate::sim::tuning::AIM_LINE_REFLECTIONS;
use crate::sim::trace;
use crate::sim::Options;
use crate::sim::{Sim, State};

/// The line the shot would follow: through the window, then reflected off the
/// closed faces, up to the tuning value's number of bounces, stopping at the
/// first block.
///
/// A device does not stop the line, exactly as it does not stop a ball: the
/// shot passes through it, so the line does too and carries on to the first
/// thing that will actually turn the ball around.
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
        sim.window,
        aim.local_muzzle,
        aim.local_dir,
        reach,
        reflections,
    )
    .points
}

/// Build the HUD line from the live state.
pub fn text(sim: &Sim, aim: &Aim) -> String {
    if sim.state == State::Lost {
        // The summary lives on the end-of-run panel, which is what the player is
        // looking at by now. This line stays blank so the two never overlap.
        return String::new();
    }

    let state = match sim.state {
        // No tutorial text: the entrance is something to look at, not to read.
        State::Beat => "...",
        State::Ready if !aim.armed => "NO GUN",
        State::Ready => "READY",
        State::Resolving => "IN FLIGHT",
        State::Lost => "",
    };

    format!(
        "ROUND {}   LEFT {}   WINDOW {}   BALLS {}   SCORE {}      {}",
        sim.round,
        sim.rounds_left(),
        sim.window.label(),
        sim.magazine,
        sim.score,
        state
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::components::Aim;

    #[test]
    fn the_hud_line_carries_the_run_and_says_nothing_about_aiming() {
        let sim = Sim::new(1);
        let aim = Aim::default();

        let line = text(&sim, &aim);

        for field in ["ROUND 1", "WINDOW", "BALLS", "SCORE"] {
            assert!(line.contains(field), "{line}");
        }
        assert!(
            !line.contains("AIM"),
            "the HUD carries the run, not a readout of what the gun points at: {line}"
        );
    }

    #[test]
    fn the_hud_says_nothing_once_the_run_is_over() {
        let mut sim = Sim::new(1);
        let aim = Aim::default();
        let playing = text(&sim, &aim);
        assert!(playing.contains("ROUND 1"), "{playing}");

        sim.state = State::Lost;

        assert_eq!(
            text(&sim, &aim),
            "",
            "the loss summary belongs to the end-of-run panel, not to the HUD line"
        );
    }

    #[test]
    fn the_short_ray_stops_at_its_own_length_and_never_reflects() {
        let sim = Sim::new(1);
        let aim = Aim {
            local_muzzle: glam::Vec3::new(0.0, 0.0, -1.5),
            local_dir: glam::Vec3::Z,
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
