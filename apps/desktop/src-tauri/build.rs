//! Declares the app's own commands so that each one needs an explicit
//! permission. A custom command is otherwise callable by any window. With
//! this list, only the commands granted in `capabilities/main.json` reach the
//! webview, and each handler still checks phase and revision itself.

const COMMANDS: &[&str] = &[
    "contract_version",
    "boot",
    "begin",
    "participate",
    "decline",
    "move_entry",
    "reopen_domain",
    "finalize",
    "accept_handoff",
    "submit_reveal",
    "propose_export",
    "set_export_scope",
    "choose_destination",
    "freeze_proposal",
    "submit_export_vote",
    "cancel_export",
    "save_report",
    "save_blank_form",
    "end",
    "restart",
    "quit",
];

fn main() {
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS));
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
}
