/// Nur diese Befehle darf die Oberfläche aufrufen.
const COMMANDS: &[&str] = &[
    "load_app_snapshot",
    "fetch_video_info",
    "enqueue_download",
    "pause_download",
    "restart_download",
    "cancel_download",
    "pause_all_downloads",
    "resume_all_downloads",
    "play_completed",
    "reveal_completed",
    "remove_completed",
    "clear_completed",
    "save_settings",
    "choose_download_folder",
    "check_for_updates",
    "open_tool_website",
];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(COMMANDS);
    let attributes = tauri_build::Attributes::new().app_manifest(manifest);
    tauri_build::try_build(attributes).expect("Tauri-Build fehlgeschlagen");
}
