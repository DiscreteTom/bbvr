use super::*;

/// One whole frame of `game + render + rest` milliseconds, with two physics
/// steps of 1 ms and `physics_ms - 1`. It hands back where the *next* frame
/// opens, which is what writes this one down, and the line this frame closed a
/// window with, if it closed one.
fn frame(
    perf: &mut Perf,
    at: Instant,
    (game_ms, render_ms, rest_ms): (f32, f32, f32),
    physics_ms: f32,
) -> (Instant, Option<Summary>) {
    perf.begin(at);
    perf.physics(1.0);
    perf.physics(physics_ms - 1.0);
    let game = at + Duration::from_secs_f32(game_ms / 1000.0);
    let summary = perf.end(game);
    let render = game + Duration::from_secs_f32(render_ms / 1000.0);
    perf.mark(Phase::Render, render);
    (render + Duration::from_secs_f32(rest_ms / 1000.0), summary)
}

/// The first frame of a run has nothing behind it to write down, so the first
/// second of lines begins with the second frame — measured by the gap to the
/// first, which is the period the first frame really had.
#[test]
fn the_first_begin_writes_nothing() {
    let mut perf = Perf::default();
    let t0 = Instant::now();

    perf.begin(t0);
    assert_eq!(perf.window.frames, 0, "there is no frame behind the first");

    perf.begin(t0 + Duration::from_millis(11));
    assert_eq!(perf.window.frames, 1, "and the second measures the first");
    assert!(
        (perf.window.frame_ms_sum - 11.0).abs() < 1e-3,
        "at the period it really had"
    );
}

/// A frame is written down whole and it adds up: its period, each of its parts,
/// and the physics steps that ran inside it.
#[test]
fn a_frame_is_written_down_whole() {
    let mut perf = Perf::default();
    let t0 = Instant::now();

    // A 20 ms frame: 0.5 ms of game, 2 ms of render, and the other 17.5 ms the
    // engine and the loop's own, with physics steps of 1 ms and 3 ms.
    let (at, _) = frame(&mut perf, t0, (0.5, 2.0, 17.5), 4.0);
    // The frame after it opens where this one ended, which writes it down.
    perf.begin(at);

    let summary = perf.window.summary();
    assert_eq!(summary.frames, 1);
    assert!((summary.frame_ms - 20.0).abs() < 1e-3, "{summary:?}");
    assert!(
        (summary.phase_ms(Phase::Game) - 0.5).abs() < 1e-3,
        "{summary:?}"
    );
    assert!(
        (summary.phase_ms(Phase::Render) - 2.0).abs() < 1e-3,
        "{summary:?}"
    );
    assert!(
        (summary.phase_ms(Phase::Rest) - 17.5).abs() < 1e-3,
        "{summary:?}"
    );
    // Two steps of 1 ms and 3 ms in the frame: 4 ms of physics, 2 ms a step.
    assert!((summary.physics_ms - 2.0).abs() < 1e-3, "{summary:?}");
    assert!((summary.worst_physics_ms - 3.0).abs() < 1e-3, "{summary:?}");
    assert!((summary.steps_per_frame - 2.0).abs() < 1e-3, "{summary:?}");
}

/// The averages and the worst case are what went into the window.
#[test]
fn the_window_averages_what_went_in() {
    let mut perf = Perf::default();
    let t0 = Instant::now();
    let mut at = t0;

    // Four frames of 10, 20, 30 and 40 ms: a millisecond of game and of render
    // each, and the rest of each frame the engine's.
    for period in [10.0f32, 20.0, 30.0, 40.0] {
        let (next, _) = frame(&mut perf, at, (1.0, 1.0, period - 2.0), 4.0);
        at = next;
    }
    // The last frame of the window is written by a frame that only opens.
    perf.begin(at);

    let summary = perf.window.summary();
    assert_eq!(summary.frames, 4);
    assert!((summary.frame_ms - 25.0).abs() < 1e-3, "{summary:?}");
    assert!((summary.worst_frame_ms - 40.0).abs() < 1e-3, "{summary:?}");
    assert!(
        (summary.phase_ms(Phase::Game) - 1.0).abs() < 1e-3,
        "{summary:?}"
    );
    assert!(
        (summary.phase_ms(Phase::Render) - 1.0).abs() < 1e-3,
        "{summary:?}"
    );
    assert!(
        (summary.worst_phase_ms(Phase::Rest) - 38.0).abs() < 1e-3,
        "{summary:?}"
    );
    // Every part of every frame is accounted for by one phase or another.
    assert!(
        (summary.phase_ms(Phase::Game)
            + summary.phase_ms(Phase::Render)
            + summary.phase_ms(Phase::Rest)
            - summary.frame_ms)
            .abs()
            < 1e-3,
        "the parts add up to the whole: {summary:?}"
    );
    // Two steps of 1 ms and 3 ms a frame, all the way up.
    assert!((summary.physics_ms - 2.0).abs() < 1e-3, "{summary:?}");
    assert!((summary.steps_per_frame - 2.0).abs() < 1e-3, "{summary:?}");
}

/// A window is written once a second of frames has gone by, and then starts
/// over from the frame it was written on.
#[test]
fn a_window_is_written_once_a_second_has_gone_by() {
    let mut perf = Perf::default();
    let t0 = Instant::now();
    let mut at = t0;

    let mut written = None;
    for _ in 1..=120 {
        let (next, summary) = frame(&mut perf, at, (1.0, 18.0, 1.0), 4.0);
        at = next;
        if let Some(summary) = summary {
            written = Some(summary);
            break;
        }
    }

    let summary = written.expect("a window is written once a second is up");
    assert!(
        (45..=55).contains(&summary.frames),
        "a second of 20 ms frames: {summary:?}"
    );
    assert!(
        (45.0..=55.0).contains(&summary.fps()),
        "and it reads as its own rate: {summary:?}"
    );
    assert_eq!(perf.window.frames, 0, "the window starts over");
}

/// A stalled process is not a slow frame: a period past the meter's patience is
/// dropped whole, so neither it nor the phases it swallowed reach the window.
#[test]
fn a_stall_is_not_a_frame() {
    let mut perf = Perf::default();
    let t0 = Instant::now();

    let (at, _) = frame(&mut perf, t0, (1.0, 1.0, 1.0), 4.0);
    // The frame after it opens half a minute later: the process stalled, and
    // that is not a frame period.
    perf.begin(at + Duration::from_secs(30));

    assert_eq!(perf.window.frames, 0, "a 30 s gap is not a frame at all");
    assert_eq!(perf.window.frame_ms_max, 0.0, "and not the worst one");
    assert_eq!(
        perf.window.phase_ms_sum[Phase::Rest.index()],
        0.0,
        "nor is the time inside it anybody's"
    );
}

/// The line names the frame, what each of its parts cost, the physics step and
/// what there is to draw.
#[test]
fn the_line_reads_as_the_frame_it_describes() {
    let summary = Summary {
        frames: 90,
        seconds: 1.0,
        frame_ms: 11.1,
        worst_frame_ms: 22.2,
        phases_ms: [1.25, 6.0, 3.85],
        worst_phases_ms: [3.5, 9.0, 4.0],
        physics_ms: 2.0,
        worst_physics_ms: 4.0,
        steps_per_frame: 1.5,
    };
    let counts = Counts {
        blocks: 512,
        meshes: 700,
        balls: 4,
        colliders: 518,
    };

    let line = line(&summary, &counts);

    assert!(line.contains("90 fps"), "{line}");
    assert!(line.contains("frame 11.1 avg / 22.2 worst ms"), "{line}");
    assert!(line.contains("game 1.25 / 3.50"), "{line}");
    assert!(line.contains("render 6.00 / 9.00"), "{line}");
    assert!(line.contains("rest 3.85 / 4.00 ms"), "{line}");
    assert!(
        line.contains("physics 2.00 / 4.00 ms x1.50/frame"),
        "{line}"
    );
    assert!(
        line.contains("512 blocks, 700 meshes, 4 balls, 518 colliders"),
        "{line}"
    );
}
