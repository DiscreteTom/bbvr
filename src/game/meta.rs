//! What is saved: the profile — the player's settings and their records — and
//! the run they are in the middle of.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::Fs;

use crate::sim::profile::PROFILE_KEY;
use crate::sim::save::{RunSave, RUN_KEY};
use crate::sim::Profile;

use super::locale;

/// The save: the profile that outlives every run, and the run itself, if there
/// is one to pick back up.
#[derive(Resource, Default)]
pub struct Meta {
    /// The player's records and their presentation, and whether anything has
    /// changed them since they were loaded.
    pub profile: Profile,
    pub dirty: bool,
    /// The run on disk, or `None` when there is nothing to continue. It is what
    /// the menu's *continue* offers on the title screen, and the run a session
    /// that ended mid-run comes back to (see [`super::flow::resume`]).
    pub run: Option<RunSave>,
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
        Err(err) => {
            log::info!("no profile yet ({err}); starting a fresh one");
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
    match fs.write_user(PROFILE_KEY, profile.to_text()) {
        Ok(()) => log::info!(
            "profile saved: best score {}, best round {} damage",
            profile.best_score,
            profile.best_round_damage
        ),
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

/// Read the run saved on disk: the run a session that ended mid-run left, or
/// `None` when there is no save, it cannot be read, or it is not a save at all.
///
/// This is read once, when the game is built. From then on the run in
/// [`Meta::run`] is the save, kept in step by [`store_run`] and
/// [`discard_run`].
pub fn load_run(world: &World) -> Option<RunSave> {
    let fs = world.get_resource::<Fs>()?;
    let text = match fs.read_user(RUN_KEY) {
        Ok(text) => text,
        Err(err) => {
            log::info!("no run saved ({err})");
            return None;
        }
    };
    match RunSave::from_text(&text) {
        Some(save) => {
            log::info!(
                "a run is saved: round {}, score {}, {} balls in the gun, {} cells standing",
                save.round,
                save.score,
                save.magazine,
                save.cells.len()
            );
            Some(save)
        }
        None => {
            log::warn!("the saved run could not be read; there is nothing to continue");
            None
        }
    }
}

/// Take the run in progress down: remember it as the save, and write it out.
///
/// A run is written at the end of every round, which is the one moment in it
/// the room stands still, so the file on disk is always a run about to be
/// played. A save error is logged and otherwise ignored: losing a run is bad,
/// but a disk must never stop the player playing one.
pub fn store_run(world: &mut World, save: RunSave) {
    log::info!(
        "the run is saved: round {}, score {}, {} balls in the gun, {} cells standing",
        save.round,
        save.score,
        save.magazine,
        save.cells.len()
    );
    write_run(world, Some(&save));
    world.resource_mut::<Meta>().run = Some(save);
}

/// Drop the saved run: the run that was in flight is over, and there is nothing
/// left to continue.
pub fn discard_run(world: &mut World) {
    write_run(world, None);
    world.resource_mut::<Meta>().run = None;
    log::info!("the run is over; the save goes with it");
}

/// Write the run out, or take it off the disk when there is none.
fn write_run(world: &World, run: Option<&RunSave>) {
    let Some(fs) = world.get_resource::<Fs>() else {
        return;
    };
    if let Err(err) = fs.ensure_dirs() {
        log::warn!("could not create the user data directory: {err}");
        return;
    }
    match run {
        Some(run) => {
            if let Err(err) = fs.write_user(RUN_KEY, run.to_text()) {
                log::warn!("could not save the run: {err}");
            }
        }
        // A save that is not there is already "nothing to continue", so a file
        // that has to go and is not there is not an error.
        None => match std::fs::remove_file(fs.user(RUN_KEY)) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => log::warn!("could not take the saved run down: {err}"),
        },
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

        assert!(user.join(RUN_KEY).exists(), "the run is on the disk");
        let read_back = load_run(&world).expect("a run comes back");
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
    fn a_run_that_is_over_leaves_no_save_behind() {
        let (mut world, user) = world_with_data_dir("discard");
        world.insert_resource(Meta::default());
        let sim = Sim::new(4);

        store_run(&mut world, sim.save());
        assert!(world.resource::<Meta>().run.is_some());
        assert!(user.join(RUN_KEY).exists());

        discard_run(&mut world);

        assert!(
            world.resource::<Meta>().run.is_none(),
            "the menu has nothing to continue"
        );
        assert!(!user.join(RUN_KEY).exists(), "and the save is off the disk");
        assert!(load_run(&world).is_none());
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    #[test]
    fn a_save_nobody_wrote_is_no_save() {
        let (world, user) = world_with_data_dir("missing");
        assert!(load_run(&world).is_none());
        assert!(!user.join(RUN_KEY).exists());
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }

    /// A file that is there but is not a save — a half-written one, or one a
    /// hand has emptied — is nothing to continue rather than a run that opens
    /// on a room nobody built.
    #[test]
    fn a_file_that_is_not_a_save_leaves_nothing_to_continue() {
        let (world, user) = world_with_data_dir("broken");
        std::fs::create_dir_all(&user).unwrap();
        std::fs::write(user.join(RUN_KEY), "hello, this is not a run\n").unwrap();

        assert!(load_run(&world).is_none());
        std::fs::remove_dir_all(user.parent().unwrap()).ok();
    }
}
