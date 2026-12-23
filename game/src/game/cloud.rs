//! Steam Cloud mirroring for the profile and the two run save slots.
//!
//! Steam is the authority only when its copy of a file is newer. A launch
//! compares each file with the local user data directory, downloads whichever
//! copy is newer, and uploads local files that have never reached Steam. That
//! makes the first launch after enabling Cloud upload existing progress instead
//! of replacing it with an empty cloud.

#![cfg_attr(not(feature = "steam-runtime"), allow(dead_code))]

use std::path::Path;
use std::time::UNIX_EPOCH;

use draclyn::ecs::prelude::World;
use draclyn::Fs;

use crate::sim::profile::PROFILE_KEY;
use crate::sim::save::run_key;
use crate::sim::GameMode;

/// Every file that makes up a player's saved state.
pub(crate) const CLOUD_KEYS: [&str; 3] = [
    PROFILE_KEY,
    run_key(GameMode::Arcade),
    run_key(GameMode::Endless),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Upload,
    Download,
    Leave,
    Tie,
}

trait CloudStore {
    fn available(&self) -> bool;
    fn exists(&self, key: &str) -> bool;
    fn timestamp(&self, key: &str) -> i64;
    fn read(&self, key: &str) -> std::io::Result<Vec<u8>>;
    fn write(&self, key: &str, bytes: &[u8]) -> std::io::Result<()>;
    fn delete(&self, key: &str) -> bool;
}

/// Merge Steam's saved files with this machine's before the game reads them.
pub(crate) fn reconcile(world: &World) {
    #[cfg(feature = "steam-runtime")]
    {
        let Some(cloud) = steam_store(world) else {
            return;
        };
        let Some(fs) = world.get_resource::<Fs>() else {
            return;
        };
        if !cloud.available() {
            log::debug!("Steam Cloud is disabled for this account or app");
            return;
        }
        reconcile_with(&fs, &cloud);
    }
    #[cfg(not(feature = "steam-runtime"))]
    let _ = world;
}

/// Mirror one just-written local save file to Steam Cloud.
pub(crate) fn store(world: &World, key: &str, bytes: &[u8]) {
    #[cfg(feature = "steam-runtime")]
    {
        let Some(cloud) = steam_store(world) else {
            return;
        };
        if !cloud.available() {
            return;
        }
        let key = key.to_owned();
        let bytes = bytes.to_vec();
        let spawned = std::thread::Builder::new()
            .name("bbvr-steam-cloud".into())
            .spawn(move || {
                if let Err(err) = cloud.write(&key, &bytes) {
                    log::warn!("could not upload {key} to Steam Cloud: {err}");
                } else {
                    log::debug!("uploaded {key} to Steam Cloud");
                }
            });
        if let Err(err) = spawned {
            log::warn!("could not queue Steam Cloud upload: {err}");
        }
    }
    #[cfg(not(feature = "steam-runtime"))]
    let _ = (world, key, bytes);
}

/// Mirror a deleted local save file to Steam Cloud.
pub(crate) fn remove(world: &World, key: &str) {
    #[cfg(feature = "steam-runtime")]
    {
        let Some(cloud) = steam_store(world) else {
            return;
        };
        if !cloud.available() {
            return;
        }
        if cloud.delete(key) {
            log::debug!("removed {key} from Steam Cloud");
        }
    }
    #[cfg(not(feature = "steam-runtime"))]
    let _ = (world, key);
}

fn reconcile_with<C: CloudStore>(fs: &Fs, cloud: &C) {
    if let Err(err) = fs.ensure_dirs() {
        log::warn!("could not create the user data directory: {err}");
        return;
    }
    for key in CLOUD_KEYS {
        reconcile_key(fs, cloud, key);
    }
}

fn reconcile_key<C: CloudStore>(fs: &Fs, cloud: &C, key: &str) {
    let local = fs.user(key);
    let local_exists = local.is_file();
    let remote_exists = cloud.exists(key);
    let local_time = local_exists.then(|| modified_secs(&local).unwrap_or(0));
    let remote_time = remote_exists.then(|| cloud.timestamp(key));
    let choice = choose(local_time, remote_time);
    match choice {
        Choice::Upload => upload(fs, cloud, key),
        Choice::Download => download(fs, cloud, key),
        Choice::Leave => {}
        Choice::Tie => settle_tie(fs, cloud, key),
    }
}

fn choose(local: Option<i64>, remote: Option<i64>) -> Choice {
    match (local, remote) {
        (Some(_), None) => Choice::Upload,
        (None, Some(_)) => Choice::Download,
        (Some(local), Some(remote)) if local > remote => Choice::Upload,
        (Some(local), Some(remote)) if remote > local => Choice::Download,
        // Steam timestamps have one-second resolution, so compare contents.
        (Some(_), Some(_)) => Choice::Tie,
        (None, None) => Choice::Leave,
    }
}

fn settle_tie<C: CloudStore>(fs: &Fs, cloud: &C, key: &str) {
    match (fs.read_bytes_user(key), cloud.read(key)) {
        (Ok(local), Ok(remote)) if local == remote => return,
        (Ok(_), Ok(_)) => {
            log::warn!("{key} differs at the same timestamp; keeping Steam Cloud's copy");
            download(fs, cloud, key);
        }
        (local, remote) => {
            log::warn!(
                "could not compare {key} at the same timestamp (local: {local:?}, cloud: {remote:?})"
            );
        }
    }
}

fn upload<C: CloudStore>(fs: &Fs, cloud: &C, key: &str) {
    match fs.read_bytes_user(key) {
        Ok(bytes) => match cloud.write(key, &bytes) {
            Ok(()) => log::info!("uploaded {key} to Steam Cloud"),
            Err(err) => log::warn!("could not upload {key} to Steam Cloud: {err}"),
        },
        Err(err) => log::warn!("could not read {key} to upload it to Steam Cloud: {err}"),
    }
}

fn download<C: CloudStore>(fs: &Fs, cloud: &C, key: &str) {
    match cloud.read(key) {
        Ok(bytes) => match fs.write_user(key, &bytes) {
            Ok(()) => log::info!("downloaded {key} from Steam Cloud"),
            Err(err) => log::warn!("could not write {key} from Steam Cloud: {err}"),
        },
        Err(err) => log::warn!("could not download {key} from Steam Cloud: {err}"),
    }
}

fn modified_secs(path: &Path) -> Option<i64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    let since_epoch = modified.duration_since(UNIX_EPOCH).ok()?;
    i64::try_from(since_epoch.as_secs()).ok()
}

#[cfg(feature = "steam-runtime")]
struct SteamStore(draclyn::SteamClient);

#[cfg(feature = "steam-runtime")]
fn steam_store(world: &World) -> Option<SteamStore> {
    world
        .get_resource::<draclyn::SteamClient>()
        .cloned()
        .map(SteamStore)
}

#[cfg(feature = "steam-runtime")]
impl CloudStore for SteamStore {
    fn available(&self) -> bool {
        let storage = self.0.remote_storage();
        storage.is_cloud_enabled_for_app() && storage.is_cloud_enabled_for_account()
    }

    fn exists(&self, key: &str) -> bool {
        self.0.remote_storage().file(key).exists()
    }

    fn timestamp(&self, key: &str) -> i64 {
        self.0.remote_storage().file(key).timestamp()
    }

    fn read(&self, key: &str) -> std::io::Result<Vec<u8>> {
        use std::io::Read;

        let file = self.0.remote_storage().file(key);
        if !file.exists() {
            return Err(std::io::Error::from(std::io::ErrorKind::NotFound));
        }
        let mut bytes = Vec::new();
        file.read().read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn write(&self, key: &str, bytes: &[u8]) -> std::io::Result<()> {
        use draclyn::steamworks::RemoteStoragePlatforms;
        use std::io::Write;

        let file = self.0.remote_storage().file(key);
        file.set_sync_platforms(RemoteStoragePlatforms::WINDOWS | RemoteStoragePlatforms::LINUX);
        let mut writer = file.write();
        writer.write_all(bytes)?;
        writer.flush()
    }

    fn delete(&self, key: &str) -> bool {
        self.0.remote_storage().file(key).delete()
    }
}

#[cfg(test)]
mod tests;
