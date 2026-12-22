//! The build tag shown beneath the block-built BBVR title.

#[cfg(test)]
use draclyn::ecs::prelude::Entity;
use draclyn::ecs::prelude::World;
use draclyn::GameConfig;

/// The build number at the lower-right corner of the block-built title.
#[derive(Clone, Copy)]
pub(in crate::game::menu) struct Version {
    #[cfg(test)]
    pub presenter: Entity,
    #[cfg(test)]
    pub text: Entity,
}

/// The running build's version tag, from the app config when one is present.
pub(in crate::game::menu) fn version_tag(world: &World) -> String {
    let configured = world
        .get_resource::<GameConfig>()
        .map(|config| config.version.trim().to_string())
        .filter(|version| !version.is_empty());
    let version = configured.unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
    format!("v{version}")
}
