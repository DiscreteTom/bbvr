use super::*;

#[test]
fn steam_scores_use_i32_and_stop_at_its_maximum() {
    assert_eq!(steam_score(0), 0);
    assert_eq!(steam_score(42_000), 42_000);
    assert_eq!(steam_score(u64::MAX), i32::MAX);
}

#[test]
fn queued_scores_keep_only_the_best_one() {
    let mut state = Shared::default();
    queue_score(&mut state, 900);
    queue_score(&mut state, 500);
    assert_eq!(state.pending_score, Some(900));

    queue_score(&mut state, 1400);
    assert_eq!(state.pending_score, Some(1400));
}

#[test]
fn a_finished_run_is_queued_for_keep_best_upload() {
    let board = SteamLeaderboard {
        shared: Arc::new(Mutex::new(Shared {
            status: Status::Loading,
            ..Default::default()
        })),
    };
    let mut world = World::new();
    world.insert_resource(board.clone());

    submit(&world, 4_200);

    assert_eq!(lock(&board.shared).pending_score, Some(4_200));
}

#[test]
fn downloaded_entries_keep_rank_score_and_a_fallback_name() {
    let board = SteamLeaderboard {
        shared: Arc::new(Mutex::new(Shared {
            status: Status::Ready,
            entries: vec![
                RawEntry {
                    user: SteamId::from_raw(1),
                    rank: 1,
                    score: 9_000,
                },
                RawEntry {
                    user: SteamId::from_raw(2),
                    rank: 2,
                    score: 7_500,
                },
            ],
            revision: 3,
            ..Default::default()
        })),
    };
    let mut world = World::new();
    world.insert_resource(board);

    let view = view(&world);

    assert_eq!(view.status, Status::Ready);
    assert_eq!(view.revision, 3);
    assert_eq!(
        view.entries,
        vec![
            Entry {
                rank: 1,
                name: "#1".to_string(),
                score: 9_000,
            },
            Entry {
                rank: 2,
                name: "#2".to_string(),
                score: 7_500,
            },
        ]
    );
}
