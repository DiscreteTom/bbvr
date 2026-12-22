//! Project-local inspector and preview hooks.
use draclyn::editor::EditorApp;

fn main() -> Result<(), String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("editor is a workspace member");
    EditorApp::new()
        .project_root(root)
        .registry(project_components::prefab_registry())
        .asset_cache(root.join(".draclyn/cache/preview.bin"))
        .run()
}
