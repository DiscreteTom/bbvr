//! The profile on disk: the player's settings and their records.

use draclyn::ecs::prelude::{Resource, World};
use draclyn::Fs;

use crate::sim::profile::PROFILE_KEY;
use crate::sim::Profile;

/// The saved profile, and whether anything has changed it since it was loaded.
#[derive(Resource, Default)]
pub struct Meta {
    pub profile: Profile,
    pub dirty: bool,
}

/// Read the profile, falling back to a fresh one when there is no save or the
/// save cannot be read.
pub fn load(world: &World) -> Profile {
    let Some(fs) = world.get_resource::<Fs>() else {
        return Profile::default();
    };
    match fs.read_user(PROFILE_KEY) {
        Ok(text) => Profile::from_text(&text),
        Err(err) => {
            log::info!("no profile yet ({err}); starting a fresh one");
            Profile::default()
        }
    }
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
