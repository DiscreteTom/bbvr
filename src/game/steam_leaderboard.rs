//! The Steam global arcade leaderboard.
//!
//! The local board remains the player's own score history. On Steam builds the
//! same finished arcade runs also submit their best score to one descending
//! leaderboard, and the arcade board panel reads its global top ten beside the
//! local list.

use std::sync::{Arc, Mutex, MutexGuard};

use draclyn::ecs::prelude::{Entity, Resource, World};
use draclyn::steamworks::{
    Leaderboard, LeaderboardDataRequest, LeaderboardDisplayType, LeaderboardSortMethod, SteamId,
    UploadScoreMethod,
};
use draclyn::SteamClient;

use crate::game::meta::Meta;

/// The Steamworks leaderboard shared by Steam PC VR and Steam Frame.
pub const LEADERBOARD_NAME: &str = "BBVR_ArcadeScore";
/// The number of rows shown in each column of the arcade leaderboard panel.
pub const ENTRIES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Loading,
    Ready,
    Empty,
    Failed,
    Unavailable,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub rank: i32,
    pub name: String,
    pub score: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardView {
    pub status: Status,
    pub entries: Vec<Entry>,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug)]
struct RawEntry {
    user: SteamId,
    rank: i32,
    score: i32,
}

#[derive(Default)]
struct Shared {
    status: Status,
    entries: Vec<RawEntry>,
    handle: Option<Leaderboard>,
    lookup_in_flight: bool,
    upload_in_flight: bool,
    download_in_flight: bool,
    needs_refresh: bool,
    pending_score: Option<u64>,
    revision: u64,
}

impl Default for Status {
    fn default() -> Self {
        Self::Unavailable
    }
}

impl Shared {
    fn touch(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }
}

/// The game-side state around the asynchronous Steam requests.
#[derive(Resource, Clone)]
pub struct SteamLeaderboard {
    shared: Arc<Mutex<Shared>>,
}

pub(crate) fn install(world: &mut World) {
    let status = if world.get_resource::<SteamClient>().is_some() {
        Status::Loading
    } else {
        Status::Unavailable
    };
    world.insert_resource(SteamLeaderboard {
        shared: Arc::new(Mutex::new(Shared {
            status,
            ..Default::default()
        })),
    });
}

/// Ask for a fresh global top ten. The player's local best is queued as well,
/// so opening the board also repairs a score that an earlier upload missed.
pub(crate) fn refresh(world: &World) {
    let Some(board) = world.get_resource::<SteamLeaderboard>() else {
        return;
    };
    let best = world
        .get_resource::<Meta>()
        .map(|meta| meta.profile.best_score)
        .unwrap_or(0);
    let mut state = lock(&board.shared);
    if state.status == Status::Unavailable {
        return;
    }
    if best > 0 {
        queue_score(&mut state, best);
    }
    state.needs_refresh = true;
    if state.status == Status::Failed
        || (state.handle.is_none() && state.entries.is_empty() && state.status != Status::Loading)
    {
        state.status = Status::Loading;
        state.touch();
    }
}

/// Queue a finished arcade run for Steam's keep-best upload.
pub(crate) fn submit(world: &World, score: u64) {
    let Some(board) = world.get_resource::<SteamLeaderboard>() else {
        return;
    };
    let mut state = lock(&board.shared);
    if state.status != Status::Unavailable {
        queue_score(&mut state, score);
    }
}

/// Advance the asynchronous lookup/upload/download state machine. Steam's call
/// result callbacks are pumped in the engine's `PreUpdate` phase, so this is
/// called once per game frame from the update phase.
pub(crate) fn poll(world: &World) {
    let Some(board) = world.get_resource::<SteamLeaderboard>() else {
        return;
    };
    let Some(client) = world.get_resource::<SteamClient>().cloned() else {
        return;
    };
    let action = {
        let state = lock(&board.shared);
        if matches!(state.status, Status::Unavailable | Status::Failed)
            || state.lookup_in_flight
            || state.upload_in_flight
            || state.download_in_flight
        {
            return;
        }
        if state.handle.is_none() {
            Action::Find
        } else if state.pending_score.is_some() {
            Action::Upload
        } else if state.needs_refresh {
            Action::Download
        } else {
            return;
        }
    };
    match action {
        Action::Find => find(&client, &board.shared),
        Action::Upload => upload(&client, &board.shared),
        Action::Download => download(&client, &board.shared),
    }
}

/// The board panel's current localised-ready snapshot.
pub(crate) fn view(world: &World) -> BoardView {
    let Some(board) = world.get_resource::<SteamLeaderboard>() else {
        return BoardView {
            status: Status::Unavailable,
            entries: Vec::new(),
            revision: 0,
        };
    };
    let (status, revision, entries) = {
        let state = lock(&board.shared);
        (state.status, state.revision, state.entries.clone())
    };
    let friends = world
        .get_resource::<SteamClient>()
        .map(|steam| steam.friends());
    BoardView {
        status,
        revision,
        entries: entries
            .into_iter()
            .map(|entry| {
                let name = friends
                    .as_ref()
                    .map(|friends| friends.get_friend(entry.user).name())
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| format!("#{}", entry.rank));
                Entry {
                    rank: entry.rank,
                    name,
                    score: entry.score.max(0) as u64,
                }
            })
            .collect(),
    }
}

/// Write a board snapshot into pre-built label rows.
///
/// The leaderboard panel and the end-of-run summary use the same rows, status
/// copy and name truncation, so Steam's asynchronous state cannot make the two
/// screens disagree.
pub(crate) fn fill_rows(world: &mut World, rows: &[Entity]) {
    if rows.is_empty() {
        return;
    }
    let view = view(world);
    let mut lines = vec![String::new(); rows.len()];
    match view.status {
        Status::Ready if !view.entries.is_empty() => {
            for (slot, entry) in view.entries.into_iter().take(rows.len()).enumerate() {
                lines[slot] = steam_line(&entry);
            }
        }
        Status::Empty | Status::Ready => {
            lines[0] = crate::game::i18n::tr(world, crate::game::i18n::Key::LeaderboardSteamEmpty);
        }
        Status::Loading => {
            lines[0] =
                crate::game::i18n::tr(world, crate::game::i18n::Key::LeaderboardSteamLoading);
        }
        Status::Failed | Status::Unavailable => {
            lines[0] =
                crate::game::i18n::tr(world, crate::game::i18n::Key::LeaderboardSteamUnavailable);
        }
    }
    for (entity, line) in rows.iter().copied().zip(lines) {
        if let Some(mut text) = world.get_mut::<draclyn::UiText>(entity) {
            if text.content != line {
                text.content = line;
            }
        }
    }
}

pub(crate) fn steam_line(entry: &Entry) -> String {
    let mut name: String = entry.name.chars().take(24).collect();
    if entry.name.chars().count() > 24 {
        name.push('…');
    }
    format!("{}.  {name}    {}", entry.rank.max(1), entry.score)
}

enum Action {
    Find,
    Upload,
    Download,
}

fn find(client: &SteamClient, shared: &Arc<Mutex<Shared>>) {
    lock(shared).lookup_in_flight = true;
    let shared = Arc::clone(shared);
    client.user_stats().find_or_create_leaderboard(
        LEADERBOARD_NAME,
        LeaderboardSortMethod::Descending,
        LeaderboardDisplayType::Numeric,
        move |result| {
            let mut state = lock(&shared);
            state.lookup_in_flight = false;
            match result {
                Ok(Some(handle)) => {
                    state.handle = Some(handle);
                    state.status = Status::Loading;
                }
                Ok(None) => {
                    log::warn!("Steam did not return the {LEADERBOARD_NAME} leaderboard");
                    state.status = Status::Failed;
                }
                Err(error) => {
                    log::warn!("could not find the Steam arcade leaderboard: {error}");
                    state.status = Status::Failed;
                }
            }
            state.touch();
        },
    );
}

fn upload(client: &SteamClient, shared: &Arc<Mutex<Shared>>) {
    let shared_for_callback = Arc::clone(shared);
    let mut state = lock(shared);
    let Some(score) = state.pending_score.map(steam_score) else {
        return;
    };
    state.upload_in_flight = true;
    let Some(handle) = state.handle.as_ref() else {
        state.upload_in_flight = false;
        return;
    };
    client.user_stats().upload_leaderboard_score(
        handle,
        UploadScoreMethod::KeepBest,
        score,
        &[],
        move |result| {
            let mut state = lock(&shared_for_callback);
            state.upload_in_flight = false;
            state.pending_score = None;
            match result {
                Ok(Some(uploaded)) => {
                    log::info!(
                        "Steam arcade score accepted: {} (global rank {})",
                        uploaded.score,
                        uploaded.global_rank_new
                    );
                    state.needs_refresh = true;
                }
                Ok(None) => log::warn!("Steam rejected the arcade leaderboard score"),
                Err(error) => log::warn!("could not upload the Steam arcade score: {error}"),
            }
        },
    );
}

fn download(client: &SteamClient, shared: &Arc<Mutex<Shared>>) {
    let shared_for_callback = Arc::clone(shared);
    let mut state = lock(shared);
    state.download_in_flight = true;
    let Some(handle) = state.handle.as_ref() else {
        state.download_in_flight = false;
        return;
    };
    client.user_stats().download_leaderboard_entries(
        handle,
        LeaderboardDataRequest::Global,
        0,
        ENTRIES - 1,
        0,
        move |result| {
            let mut state = lock(&shared_for_callback);
            state.download_in_flight = false;
            match result {
                Ok(mut entries) => {
                    entries.sort_unstable_by_key(|entry| entry.global_rank);
                    state.entries = entries
                        .into_iter()
                        .take(ENTRIES)
                        .map(|entry| RawEntry {
                            user: entry.user,
                            rank: entry.global_rank,
                            score: entry.score,
                        })
                        .collect();
                    state.status = if state.entries.is_empty() {
                        Status::Empty
                    } else {
                        Status::Ready
                    };
                    state.needs_refresh = false;
                }
                Err(error) => {
                    log::warn!("could not download the Steam arcade leaderboard: {error}");
                    if state.entries.is_empty() {
                        state.status = Status::Failed;
                    }
                }
            }
            state.touch();
        },
    );
}

fn queue_score(state: &mut Shared, score: u64) {
    state.pending_score = Some(state.pending_score.unwrap_or(0).max(score));
}

fn steam_score(score: u64) -> i32 {
    i32::try_from(score).unwrap_or(i32::MAX)
}

fn lock(shared: &Arc<Mutex<Shared>>) -> MutexGuard<'_, Shared> {
    shared
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
