use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fs::{FileTimes, OpenOptions};
use std::path::PathBuf;
use std::time::{Duration, UNIX_EPOCH};

use super::*;

#[derive(Clone)]
struct FakeFile {
    timestamp: i64,
    bytes: Vec<u8>,
}

#[derive(Default)]
struct FakeCloud {
    files: RefCell<HashMap<String, FakeFile>>,
    writes: Cell<usize>,
}

impl FakeCloud {
    fn put(&self, key: &str, text: &str, timestamp: i64) {
        self.files.borrow_mut().insert(
            key.to_string(),
            FakeFile {
                timestamp,
                bytes: text.as_bytes().to_vec(),
            },
        );
    }

    fn text(&self, key: &str) -> Option<String> {
        self.files
            .borrow()
            .get(key)
            .map(|file| String::from_utf8(file.bytes.clone()).unwrap())
    }
}

impl CloudStore for FakeCloud {
    fn available(&self) -> bool {
        true
    }

    fn exists(&self, key: &str) -> bool {
        self.files.borrow().contains_key(key)
    }

    fn timestamp(&self, key: &str) -> i64 {
        self.files.borrow()[key].timestamp
    }

    fn read(&self, key: &str) -> std::io::Result<Vec<u8>> {
        self.files
            .borrow()
            .get(key)
            .map(|file| file.bytes.clone())
            .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
    }

    fn write(&self, key: &str, bytes: &[u8]) -> std::io::Result<()> {
        self.writes.set(self.writes.get() + 1);
        self.files.borrow_mut().insert(
            key.to_string(),
            FakeFile {
                timestamp: 10_000,
                bytes: bytes.to_vec(),
            },
        );
        Ok(())
    }

    fn delete(&self, key: &str) -> bool {
        self.files.borrow_mut().remove(key).is_some()
    }
}

fn fs_for(name: &str) -> Fs {
    let base = std::env::temp_dir().join(format!("bbvr-cloud-{}-{name}", std::process::id()));
    std::fs::remove_dir_all(&base).ok();
    Fs {
        public: base.join("public"),
        user: base.join("userdata"),
        web_public_url: None,
    }
}

fn cleanup(fs: &Fs) {
    if let Some(base) = fs.user.parent() {
        std::fs::remove_dir_all(base).ok();
    }
}

fn write_local(fs: &Fs, key: &str, text: &str, timestamp: u64) -> PathBuf {
    fs.write_user(key, text).unwrap();
    let path = fs.user(key);
    let file = OpenOptions::new().write(true).open(&path).unwrap();
    file.set_times(FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(timestamp)))
        .unwrap();
    path
}

#[test]
fn first_steam_launch_uploads_saves_that_only_exist_locally() {
    let fs = fs_for("upload-local");
    write_local(&fs, PROFILE_KEY, "best_score=900\n", 200);
    write_local(&fs, run_key(GameMode::Arcade), "run=3\nscore=900\n", 200);
    let cloud = FakeCloud::default();

    reconcile_with(&fs, &cloud);

    assert_eq!(cloud.text(PROFILE_KEY).as_deref(), Some("best_score=900\n"));
    assert_eq!(
        cloud.text(run_key(GameMode::Arcade)).as_deref(),
        Some("run=3\nscore=900\n")
    );
    cleanup(&fs);
}

#[test]
fn a_new_steam_machine_downloads_both_profile_and_run() {
    let fs = fs_for("download-cloud");
    let cloud = FakeCloud::default();
    cloud.put(PROFILE_KEY, "best_score=1400\n", 200);
    cloud.put(run_key(GameMode::Endless), "run=3\nscore=700\n", 200);

    reconcile_with(&fs, &cloud);

    assert_eq!(fs.read_user(PROFILE_KEY).unwrap(), "best_score=1400\n");
    assert_eq!(
        fs.read_user(run_key(GameMode::Endless)).unwrap(),
        "run=3\nscore=700\n"
    );
    cleanup(&fs);
}

#[test]
fn each_save_file_keeps_whichever_copy_is_newer() {
    let fs = fs_for("newest-per-file");
    write_local(&fs, PROFILE_KEY, "best_score=2000\n", 300);
    write_local(&fs, run_key(GameMode::Arcade), "run=3\nscore=500\n", 100);
    let cloud = FakeCloud::default();
    cloud.put(PROFILE_KEY, "best_score=1000\n", 200);
    cloud.put(run_key(GameMode::Arcade), "run=3\nscore=700\n", 200);

    reconcile_with(&fs, &cloud);

    assert_eq!(
        cloud.text(PROFILE_KEY).as_deref(),
        Some("best_score=2000\n")
    );
    assert_eq!(
        fs.read_user(run_key(GameMode::Arcade)).unwrap(),
        "run=3\nscore=700\n"
    );
    cleanup(&fs);
}

#[test]
fn equal_timestamps_leave_identical_files_alone() {
    let fs = fs_for("same-content");
    write_local(&fs, PROFILE_KEY, "best_score=900\n", 200);
    let cloud = FakeCloud::default();
    cloud.put(PROFILE_KEY, "best_score=900\n", 200);

    reconcile_with(&fs, &cloud);

    assert_eq!(cloud.writes.get(), 0);
    assert_eq!(fs.read_user(PROFILE_KEY).unwrap(), "best_score=900\n");
    cleanup(&fs);
}

#[test]
fn equal_timestamps_with_different_contents_keep_the_cloud_copy() {
    let fs = fs_for("same-time-different");
    write_local(&fs, PROFILE_KEY, "best_score=900\n", 200);
    let cloud = FakeCloud::default();
    cloud.put(PROFILE_KEY, "best_score=1400\n", 200);

    reconcile_with(&fs, &cloud);

    assert_eq!(fs.read_user(PROFILE_KEY).unwrap(), "best_score=1400\n");
    cleanup(&fs);
}
