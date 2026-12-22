//! Prefab components shared by BBVR and the editor.

/// Gameplay entities are procedural. Only built-in components are authored today.
pub fn prefab_registry() -> draclyn::PrefabRegistry {
    draclyn::PrefabRegistry::default().with_builtins()
}

#[cfg(test)]
mod tests {
    #[test]
    fn scene_components_can_round_trip_their_defaults() {
        let registry = super::prefab_registry();
        for key in ["camera", "mesh3d", "light3d"] {
            let value = registry.default_value(key).expect(key).unwrap();
            assert_eq!(registry.normalize(key, &value).unwrap(), value);
        }
    }
}
