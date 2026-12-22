//! Prefab components shared by BBVR and the editor.

pub mod container;
pub mod menu;
pub mod panels;
pub mod room;

/// Every component used by an editable BBVR scene.
pub fn prefab_registry() -> draclyn::PrefabRegistry {
    let mut registry = draclyn::PrefabRegistry::default().with_builtins();
    registry.register::<container::Cage>();
    menu::register(&mut registry);
    panels::register(&mut registry);
    room::register(&mut registry);
    registry
}

fn check_color(color: [f32; 3]) -> Result<(), String> {
    if color.iter().all(|v| (0.0..=1.0).contains(v)) {
        Ok(())
    } else {
        Err("RGB channels must be between 0 and 1".into())
    }
}

#[cfg(test)]
mod tests;
