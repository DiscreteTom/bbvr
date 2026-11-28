//! Project-local editor entry point.

fn main() -> Result<(), String> {
    let editor = draclyn::editor::EditorApp::new().project_root(env!("CARGO_MANIFEST_DIR"));
    bbvr::register_editor_components(editor).run()
}
