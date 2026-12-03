//! What is saved: the profile — the player's settings and their records — and
//! the run they are in the middle of.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::Fs;

use crate::sim::profile::PROFILE_KEY;
use crate::sim::save::{run_key, RunSave, LEGACY_RUN_KEY};
use crate::sim::{GameMode, Profile};

use super::{cloud, locale};

/// The save: the profile that outlives every run, and the run itself, if there
/// is one to pick back up.
#[derive(Resource, Default)]
pub struct Meta {
    /// The player's records and their presentation, and whether anything has
    /// changed them since they were loaded.
    pub profile: Profile,
    pub dirty: bool,
    /// One independent save slot per mode.
    pub runs: [Option<RunSave>; 2],
}

impl Meta {
    pub fn run(&self, mode: GameMode) -> Option<&RunSave> {
        self.runs[mode.index()].as_ref()
    }

    pub fn has_run(&self, mode: GameMode) -> bool {
        self.runs[mode.index()].is_some()
    }
}

/// Read the profile, falling back to a fresh one when there is no save or the
/// save cannot be read.
///
/// A fresh profile speaks the machine's own language rather than the game's
/// default one (see [`super::locale`]): a player who has never played has
/// nothing saved that says what they read, and the one screen that would say it
/// — the settings panel — is written in whatever language the game opens in.
/// Once the profile holds a language, that is the language, whatever the
/// machine the game is opened on is set to.
pub fn load(world: &World) -> Profile {
    let Some(fs) = world.get_resource::<Fs>() else {
        return fresh();
    };
    match fs.read_user(PROFILE_KEY) {
        Ok(text) => Profile::from_text(&text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            log::debug!("no profile saved; starting a fresh one");
            fresh()
        }
        Err(err) => {
            log::warn!("could not read the profile: {err}; starting a fresh one");
            fresh()
        }
    }
}

/// The profile a machine without one starts with: the default records and
/// settings, in the language the machine itself is set to.
fn fresh() -> Profile {
    let mut profile = Profile::default();
    profile.options.language = locale::system();
    profile
}

/// Write the profile back. A failure is logged and otherwise ignored: losing
/// progress is bad, but a save error must never stop the player playing.
pub fn save(world: &World, profile: &Profile) {
    let Some(fs) = world.get_resource::<Fs>() else {
        return;
    };
    if let Err(err) = fs.ensure_dirs() {
        log::warn!("could not create the user data directory: {err}");
        return;
    }
    let text = profile.to_text();
    match fs.write_user(PROFILE_KEY, &text) {
        Ok(()) => {
            cloud::store(world, PROFILE_KEY, text.as_bytes());
            log::debug!(
                "profile saved: best score {}, best round {} damage",
                profile.best_score,
                profile.best_round_damage
            );
        }
        Err(err) => log::warn!("could not save the profile: {err}"),
    }
}

/// Write the profile if anything has changed it — a finished run, or the
/// settings.
pub fn flush(world: &mut World) {
    let pending = {
        let meta = world.resource::<Meta>();
        if meta.dirty {
            Some(meta.profile.clone())
        } else {
            None
        }
    };
    if let Some(profile) = pending {
        save(world, &profile);
        world.resource_mut::<Meta>().dirty = false;
    }
}

/// Clear the player's records, unlocks and saved runs while keeping their
/// presentation settings.
pub fn clear_progress(world: &mut World) {
    let mut profile = world.resource::<Meta>().profile.clone();
    profile.clear_progress();
    save(world, &profile);
    for mode in GameMode::ALL {
        write_run(world, mode, None);
    }
    let mut meta = world.resource_mut::<Meta>();
    meta.profile = profile;
    meta.runs = [None, None];
    meta.dirty = false;
    let profile = meta.profile.clone();
    drop(meta);
    super::notice::reset_unlock_history(world, &profile);
    log::info!("save progress cleared; settings kept");
}

/// Read both mode saves once, when the game is built.
pub fn load_runs(world: &World) -> [Option<RunSave>; 2] {
    std::array::from_fn(|index| {
        let mode = GameMode::ALL[index];
        load_run(world, mode).or_else(|| {
            // Builds before mode selection kept exactly one arcade save.
            (mode == GameMode::Arcade)
                .then(|| load_key(world, mode, LEGACY_RUN_KEY))
                .flatten()
        })
    })
}

/// Read one mode's saved run.
pub fn load_run(world: &World, mode: GameMode) -> Option<RunSave> {
    load_key(world, mode, run_key(mode)).filter(|save| save.mode == mode)
}

fn load_key(world: &World, mode: GameMode, key: &str) -> Option<RunSave> {
    let fs = world.get_resource::<Fs>()?;
    let text = match fs.read_user(key) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            log::debug!("no {} run saved ({key})", mode.name());
            return None;
        }
        Err(err) => {
            log::warn!("could not read the {} run save ({key}): {err}", mode.name());
            return None;
        }
    };
    match RunSave::from_text(&text) {
        Some(save) => {
            log::info!(
                "loaded {} run: round {}, score {}, {} balls in the gun, {} cells standing",
                mode.name(),
                save.round,
                save.score,
                save.magazine,
                save.cells.len()
            );
            Some(save)
        }
        None => {
            log::warn!(
                "the saved {} run ({key}) could not be read; there is nothing to continue",
                mode.name(),
            );
            None
        }
    }
}

/// Take the run in progress down: remember it as the save, and write it out.
///
/// A run is written at the end of every round, after its score has landed and
/// the next batch has arrived. That is the one moment in a run the container
/// stands still, so the file on disk is always a run about to be played. A save
/// error is logged and otherwise ignored: losing a run is bad, but a disk must
/// never stop the player playing one.
pub fn store_run(world: &mut World, save: RunSave) {
    log::info!(
        "the run is saved: round {}, score {}, {} balls in the gun, {} cells standing",
        save.round,
        save.score,
        save.magazine,
        save.cells.len()
    );
    write_run(world, save.mode, Some(&save));
    let mode = save.mode;
    world.resource_mut::<Meta>().runs[mode.index()] = Some(save);
}

/// Drop the saved run: the run that was in flight is over, and there is nothing
/// left to continue.
pub fn discard_run(world: &mut World, mode: GameMode) {
    write_run(world, mode, None);
    world.resource_mut::<Meta>().runs[mode.index()] = None;
    log::info!("the {} run is over; its save goes with it", mode.name());
}

/// Write the run out, or take it off the disk when there is none.
fn write_run(world: &World, mode: GameMode, run: Option<&RunSave>) {
    let Some(fs) = world.get_resource::<Fs>() else {
        return;
    };
    if let Err(err) = fs.ensure_dirs() {
        log::warn!("could not create the user data directory: {err}");
        return;
    }
    match run {
        Some(run) => {
            let text = run.to_text();
            match fs.write_user(run_key(mode), &text) {
                Ok(()) => cloud::store(world, run_key(mode), text.as_bytes()),
                Err(err) => log::warn!("could not save the run: {err}"),
            }
        }
        // A save that is not there is already "nothing to continue", so a file
        // that has to go and is not there is not an error.
        None => {
            let removed = match std::fs::remove_file(fs.user(run_key(mode))) {
                Ok(()) => true,
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => true,
                Err(err) => {
                    log::warn!("could not take the saved run down: {err}");
                    false
                }
            };
            if removed {
                cloud::remove(world, run_key(mode));
            }
        }
    }
    // Once arcade has its own slot, the pre-mode file must not come back as a
    // second, stale save on the next launch.
    if mode == GameMode::Arcade {
        match std::fs::remove_file(fs.user(LEGACY_RUN_KEY)) {
            Ok(()) => cloud::remove(world, LEGACY_RUN_KEY),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                cloud::remove(world, LEGACY_RUN_KEY);
            }
            Err(err) => log::warn!("could not remove the legacy run save: {err}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use draclyn::ecs::prelude::World;
    use std::path::PathBuf;

    use crate::sim::options::Language;
    use crate::sim::Sim;

    /// A world with a user data directory of its own, so a test saves and reads
    /// back without touching the player's own files.
    fn world_with_data_dir(name: &str) -> (World, PathBuf) {
        let base = std::env::temp_dir().join(format!("bbvr-save-{}", name));
        std::fs::remove_dir_all(&base).ok();
        let user = base.join("userdata");
        let mut world = World::new();
        world.insert_resource(Fs {
            public: base.join("public"),
            user: user.clone(),
        });
        (world, user)
    }

    /// A machine with nothing saved is asked what it speaks: a player who has
    /// never played picks no language, so the fresh profile is the machine's
    /// own answer rather than the game's default.
    #[test]
    fn a_machine_with_no_profile_starts_in_the_machine_s_own_language() {
        let (world, user) = world_with_data_dir("first-launch");
        assert_eq!(load(&world).options.language, locale::system());
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    /// The machine is asked once. A profile that holds a language is the
    /// language from then on, whatever machine the game is opened on: a player
    /// who picked English on a Chinese headset keeps it.
    #[test]
    fn a_saved_language_beats_the_one_the_machine_is_set_to() {
        let (world, user) = world_with_data_dir("language-chosen");
        std::fs::create_dir_all(&user).unwrap();
        let chosen = Language::ALL
            .into_iter()
            .find(|language| *language != locale::system())
            .expect("the machine cannot be speaking both at once");
        std::fs::write(
            user.join(PROFILE_KEY),
            format!("haptics=0.25\nlanguage={}\n", chosen.name()),
        )
        .unwrap();

        let profile = load(&world);

        assert_eq!(profile.options.language, chosen);
        assert_eq!(profile.options.haptics, 0.25, "and the rest of the save");
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    #[test]
    fn a_stored_run_is_read_back_by_the_session_that_follows() {
        let (mut world, user) = world_with_data_dir("round-trip");
        let mut sim = Sim::new(9);
        sim.round = 6;
        sim.score = 840;
        sim.magazine = 3;
        world.insert_resource(Meta::default());

        store_run(&mut world, sim.save());

        assert!(
            user.join(run_key(GameMode::Arcade)).exists(),
            "the run is on the disk"
        );
        let read_back = load_run(&world, GameMode::Arcade).expect("the run comes back");
        assert_eq!(read_back.round, 6);
        assert_eq!(read_back.score, 840);
        assert_eq!(read_back.magazine, 3);
        assert_eq!(
            Sim::restore(&read_back, crate::sim::BallType::Standard)
                .field
                .entries(),
            sim.field.entries()
        );
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    #[test]
    fn each_mode_keeps_its_own_saved_run() {
        let (mut world, user) = world_with_data_dir("two-modes");
        world.insert_resource(Meta::default());
        let mut arcade = Sim::new(9);
        arcade.score = 840;
        let mut endless = Sim::with_mode(9, crate::sim::BallType::Standard, GameMode::Endless);
        endless.score = 2100;

        store_run(&mut world, arcade.save());
        store_run(&mut world, endless.save());

        assert!(user.join(run_key(GameMode::Arcade)).exists());
        assert!(user.join(run_key(GameMode::Endless)).exists());
        assert_eq!(
            load_run(&world, GameMode::Arcade).map(|save| save.score),
            Some(840)
        );
        assert_eq!(
            load_run(&world, GameMode::Endless).map(|save| save.score),
            Some(2100)
        );

        discard_run(&mut world, GameMode::Arcade);
        assert!(load_run(&world, GameMode::Arcade).is_none());
        assert_eq!(
            load_run(&world, GameMode::Endless).map(|save| save.score),
            Some(2100),
            "discarding one mode leaves the other save alone"
        );
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    #[test]
    fn a_pre_mode_save_is_read_as_arcade_and_migrates_on_the_next_write() {
        let (mut world, user) = world_with_data_dir("legacy-run");
        std::fs::create_dir_all(&user).unwrap();
        std::fs::write(
            user.join(LEGACY_RUN_KEY),
            "run=1\nround=4\nscore=500\nmagazine=2\n",
        )
        .unwrap();
        world.insert_resource(Meta::default());

        let loaded = load_runs(&world);
        assert_eq!(
            loaded[GameMode::Arcade.index()]
                .as_ref()
                .map(|save| save.score),
            Some(500)
        );
        assert!(loaded[GameMode::Endless.index()].is_none());

        let mut sim = Sim::new(9);
        sim.score = 700;
        store_run(&mut world, sim.save());

        assert!(user.join(run_key(GameMode::Arcade)).exists());
        assert!(
            !user.join(LEGACY_RUN_KEY).exists(),
            "the legacy file cannot return as a stale save"
        );
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    #[test]
    fn a_run_that_is_over_leaves_no_save_behind() {
        let (mut world, user) = world_with_data_dir("discard");
        world.insert_resource(Meta::default());
        let sim = Sim::new(4);

        store_run(&mut world, sim.save());
        assert!(world.resource::<Meta>().run(GameMode::Arcade).is_some());
        assert!(user.join(run_key(GameMode::Arcade)).exists());

        discard_run(&mut world, GameMode::Arcade);

        assert!(
            world.resource::<Meta>().run(GameMode::Arcade).is_none(),
            "the menu has nothing to continue"
        );
        assert!(
            !user.join(run_key(GameMode::Arcade)).exists(),
            "and the save is off the disk"
        );
        assert!(load_run(&world, GameMode::Arcade).is_none());
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    #[test]
    fn a_save_nobody_wrote_is_no_save() {
        let (world, user) = world_with_data_dir("missing");
        assert!(load_run(&world, GameMode::Arcade).is_none());
        assert!(!user.join(run_key(GameMode::Arcade)).exists());
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    /// A file that is there but is not a save — a half-written one, or one a
    /// hand has emptied — is nothing to continue rather than a run that opens
    /// on a container nobody built.
    #[test]
    fn a_file_that_is_not_a_save_leaves_nothing_to_continue() {
        let (world, user) = world_with_data_dir("broken");
        std::fs::create_dir_all(&user).unwrap();
        std::fs::write(
            user.join(run_key(GameMode::Arcade)),
            "hello, this is not a run\n",
        )
        .unwrap();

        assert!(load_run(&world, GameMode::Arcade).is_none());
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    #[test]
    fn clearing_progress_removes_runs_and_records_but_keeps_settings() {
        let (mut world, user) = world_with_data_dir("clear-progress");
        world.insert_resource(Meta::default());
        {
            let mut meta = world.resource_mut::<Meta>();
            meta.profile.bank(900, 12);
            meta.profile.complete_tutorial();
            meta.profile.options.music = 0.3;
            meta.profile.options.language = Language::Zh;
        }
        let mut arcade = Sim::new(9);
        arcade.score = 840;
        let endless = Sim::with_mode(9, crate::sim::BallType::Standard, GameMode::Endless);
        store_run(&mut world, arcade.save());
        store_run(&mut world, endless.save());

        clear_progress(&mut world);

        let meta = world.resource::<Meta>();
        assert_eq!(meta.profile.best_score, 0);
        assert_eq!(meta.profile.arcade_finishes, 0);
        assert!(!meta.profile.tutorial_completed);
        assert_eq!(meta.profile.options.music, 0.3);
        assert_eq!(meta.profile.options.language, Language::Zh);
        assert!(meta.runs.iter().all(Option::is_none));
        assert!(!user.join(run_key(GameMode::Arcade)).exists());
        assert!(!user.join(run_key(GameMode::Endless)).exists());
        let saved = load(&world);
        assert_eq!(saved.best_score, 0);
        assert_eq!(saved.options.music, 0.3);
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }
}
