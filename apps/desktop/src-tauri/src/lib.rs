//! The desktop shell. The only module that touches the device.
//!
//! It registers the commands, holds the one session behind a mutex, shows
//! native dialogs and writes approved files. Every command validates against
//! the current phase and revision inside the same lock as its mutation. A
//! guard is never held across a dialog, a render or a write.
//!
//! Nothing here logs. Answers, scores, paths and platform errors stay out of
//! every message that crosses to the webview.

use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

use sdci_session::{
    Error, ExportVote, IPC_CONTRACT_VERSION, MoveEntry, Paper, SaveOutcome, Session, View,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

/// Both blank forms, embedded byte for byte.
const QUESTIONNAIRE: &[u8] = include_bytes!("../../../../02_Forms/Personal_Questionnaire.pdf");
const GUIDE: &[u8] = include_bytes!("../../../../02_Forms/Paper_Scoring_and_Conversation.pdf");

/// A neutral name. No score, date or identity in a filename.
const REPORT_NAMES: usize = 99;

#[derive(Default)]
struct Shell {
    session: Session,
    /// The native destination for one report attempt. Never sent to the webview.
    destination: Option<(u64, PathBuf)>,
}

impl Shell {
    /// Forgets the destination as soon as its attempt is no longer open.
    fn reconcile(&mut self) {
        if let Some((attempt, _)) = &self.destination
            && self.session.export_attempt() != Some(*attempt)
        {
            self.destination = None;
        }
    }
}

type Shared<'a> = State<'a, Mutex<Shell>>;

/// A poisoned lock means a command panicked mid-transition. End the session
/// rather than continue with state of unknown shape.
fn lock<'a>(state: &'a Mutex<Shell>) -> MutexGuard<'a, Shell> {
    state.lock().unwrap_or_else(|poisoned| {
        let mut shell = poisoned.into_inner();
        shell.session.end();
        shell.destination = None;
        shell
    })
}

/// Runs one transition under the lock.
fn transition(
    state: &Mutex<Shell>,
    action: impl FnOnce(&mut Session) -> Result<View, Error>,
) -> Result<View, Error> {
    let mut shell = lock(state);
    let outcome = action(&mut shell.session);
    shell.reconcile();
    outcome
}

// ----- session commands ----------------------------------------------------

#[tauri::command]
fn contract_version() -> u32 {
    IPC_CONTRACT_VERSION
}

/// The interface started or reloaded. Whatever was open is discarded.
#[tauri::command]
fn boot(state: Shared) -> View {
    let mut shell = lock(&state);
    shell.destination = None;
    shell.session.boot()
}

#[tauri::command]
fn begin(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.begin(expected_revision))
}

#[tauri::command]
fn participate(
    state: Shared,
    expected_revision: u64,
    adult: bool,
    voluntary: bool,
) -> Result<View, Error> {
    transition(&state, |s| {
        s.participate(expected_revision, adult, voluntary)
    })
}

#[tauri::command]
fn decline(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.decline(expected_revision))
}

#[tauri::command]
fn move_entry(state: Shared, request: MoveEntry) -> Result<View, Error> {
    transition(&state, |s| s.move_entry(request))
}

#[tauri::command]
fn reopen_domain(state: Shared, expected_revision: u64, domain: u8) -> Result<View, Error> {
    transition(&state, |s| s.reopen_domain(expected_revision, domain))
}

#[tauri::command]
fn finalize(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.finalize(expected_revision))
}

#[tauri::command]
fn accept_handoff(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.accept_handoff(expected_revision))
}

#[tauri::command]
fn submit_reveal(state: Shared, expected_revision: u64, approve: bool) -> Result<View, Error> {
    transition(&state, |s| s.submit_reveal(expected_revision, approve))
}

#[tauri::command]
fn propose_export(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.propose_export(expected_revision))
}

#[tauri::command]
fn set_export_scope(
    state: Shared,
    expected_revision: u64,
    partner_averages: bool,
    domains: Vec<u8>,
    paper: Paper,
) -> Result<View, Error> {
    transition(&state, |s| {
        s.set_export_scope(expected_revision, partner_averages, domains, paper)
    })
}

#[tauri::command]
fn freeze_proposal(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.freeze_proposal(expected_revision))
}

#[tauri::command]
fn submit_export_vote(
    state: Shared,
    expected_revision: u64,
    vote: ExportVote,
) -> Result<View, Error> {
    transition(&state, |s| s.submit_export_vote(expected_revision, vote))
}

#[tauri::command]
fn cancel_export(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.cancel_export(expected_revision))
}

/// Immediate stop from any phase.
#[tauri::command]
fn end(state: Shared) -> View {
    let mut shell = lock(&state);
    shell.destination = None;
    shell.session.end()
}

#[tauri::command]
fn restart(state: Shared, expected_revision: u64) -> Result<View, Error> {
    transition(&state, |s| s.restart(expected_revision))
}

#[tauri::command]
fn quit(app: AppHandle, state: Shared) {
    lock(&state).session.end();
    app.exit(0);
}

// ----- optional report -----------------------------------------------------

fn report_name(index: usize) -> String {
    if index == 0 {
        "Summary.pdf".to_string()
    } else {
        format!("Summary-{:02}.pdf", index + 1)
    }
}

/// The first neutral name that is free in `folder`, so a collision is settled
/// before anyone approves.
fn free_name(folder: &Path) -> Option<String> {
    (0..REPORT_NAMES)
        .map(report_name)
        .find(|name| !folder.join(name).exists())
}

/// A path on another machine. A local-looking path can still be synced by
/// other software, which the interface says in words.
fn looks_remote(folder: &Path) -> bool {
    let text = folder.to_string_lossy();
    text.starts_with(r"\\") && !text.starts_with(r"\\?\") && !text.starts_with(r"\\.\")
}

/// Opens the Rust-owned folder picker and binds the choice to this attempt.
///
/// The webview sends a revision only. The handle stays here and the path is
/// shown once, on the confirmation screen. It is not remembered afterwards.
#[tauri::command]
async fn choose_destination(
    app: AppHandle,
    state: Shared<'_>,
    expected_revision: u64,
) -> Result<View, Error> {
    let attempt = {
        let shell = lock(&state);
        if shell.session.revision() != expected_revision {
            return Err(Error::StaleRevision);
        }
        shell.session.export_attempt().ok_or(Error::WrongPhase)?
    };

    // No guard is held while the dialog is open.
    let picked = app
        .dialog()
        .file()
        .set_title("Choose a private folder")
        .blocking_pick_folder();
    let folder = picked
        .ok_or(Error::Cancelled)?
        .into_path()
        .map_err(|_| Error::WriteFailed)?;
    if looks_remote(&folder) || !folder.is_dir() {
        return Err(Error::WriteFailed);
    }
    let name = free_name(&folder).ok_or(Error::WriteFailed)?;

    // A late callback must still match the open session and proposal.
    let mut shell = lock(&state);
    if shell.session.export_attempt() != Some(attempt) {
        return Err(Error::StaleRevision);
    }
    let view = shell.session.set_destination(
        expected_revision,
        folder.to_string_lossy().into_owned(),
        name.clone(),
    )?;
    shell.destination = Some((attempt, folder.join(name)));
    Ok(view)
}

/// Creates the file only if nothing is there, then writes, flushes and syncs.
///
/// Exclusive creation prevents replacing an earlier file. It is not a
/// guarantee against an interrupted write, so a failure after creation tries
/// to remove only the new partial file and reports when it may remain.
fn write_new(path: &Path, bytes: &[u8]) -> SaveOutcome {
    let Ok(mut file) = OpenOptions::new().write(true).create_new(true).open(path) else {
        return SaveOutcome::Failed;
    };
    let written = file
        .write_all(bytes)
        .and_then(|()| file.flush())
        .and_then(|()| file.sync_all());
    drop(file);
    match written {
        Ok(()) => SaveOutcome::Saved,
        Err(_) if fs::remove_file(path).is_ok() => SaveOutcome::Failed,
        Err(_) => SaveOutcome::FailedMaybePartial,
    }
}

/// The single authorized save. Approvals are consumed whatever the outcome,
/// and nothing is retried.
#[tauri::command]
async fn save_report(state: Shared<'_>, expected_revision: u64) -> Result<View, Error> {
    let (ticket, path) = {
        let mut shell = lock(&state);
        let ticket = shell.session.begin_save(expected_revision)?;
        match shell.destination.take() {
            Some((attempt, path)) if attempt == ticket.attempt => (ticket, path),
            // The destination is gone. Nothing was written.
            _ => return Ok(shell.session.abort_save(ticket.attempt)),
        }
    };

    // Lay out the approved projection in memory, off the lock.
    let mut bytes = sdci_report::render(&ticket.report, ticket.paper);

    // Cancellation and the final commit are serialized by the session. If the
    // attempt was cancelled or the session ended meanwhile, nothing is written.
    let committed = lock(&state).session.commit_save(ticket.attempt);
    if let Err(error) = committed {
        bytes.fill(0);
        return Err(error);
    }

    let outcome = write_new(&path, &bytes);
    bytes.fill(0);
    Ok(lock(&state).session.finish_save(ticket.attempt, outcome))
}

// ----- the manual route ----------------------------------------------------

/// A two-value identifier. No path ever comes from the webview.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
enum BlankForm {
    Questionnaire,
    Guide,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum BlankFormResult {
    Saved,
    Cancelled,
    Exists,
    Failed,
}

/// Writes a fresh blank copy of a paper form to a place the user picks.
///
/// Separate from exporting results: a blank template has no personal data.
/// It needs no session, reads nothing back and never replaces a file.
#[tauri::command]
async fn save_blank_form(app: AppHandle, form: BlankForm) -> BlankFormResult {
    let (name, bytes) = match form {
        BlankForm::Questionnaire => ("Personal_Questionnaire.pdf", QUESTIONNAIRE),
        BlankForm::Guide => ("Paper_Scoring_and_Conversation.pdf", GUIDE),
    };
    let picked = app
        .dialog()
        .file()
        .set_title("Save a blank copy")
        .set_file_name(name)
        .add_filter("PDF", &["pdf"])
        .blocking_save_file();
    let Some(target) = picked else {
        return BlankFormResult::Cancelled;
    };
    let Ok(path) = target.into_path() else {
        return BlankFormResult::Failed;
    };
    if path.exists() {
        return BlankFormResult::Exists;
    }
    match write_new(&path, bytes) {
        SaveOutcome::Saved => BlankFormResult::Saved,
        _ => BlankFormResult::Failed,
    }
}

/// Builds and runs the application.
///
/// # Panics
/// Panics if the webview runtime cannot start.
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Mutex::new(Shell::default()))
        .invoke_handler(tauri::generate_handler![
            contract_version,
            boot,
            begin,
            participate,
            decline,
            move_entry,
            reopen_domain,
            finalize,
            accept_handoff,
            submit_reveal,
            propose_export,
            set_export_scope,
            choose_destination,
            freeze_proposal,
            submit_export_vote,
            cancel_export,
            save_report,
            save_blank_form,
            end,
            restart,
            quit,
        ])
        .run(tauri::generate_context!())
        .expect("the SDCI window could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("sdci-shell-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_new_file_is_written_once_and_never_replaced() {
        let folder = scratch("write");
        let path = folder.join("Summary.pdf");
        assert_eq!(write_new(&path, b"first"), SaveOutcome::Saved);
        assert_eq!(write_new(&path, b"second"), SaveOutcome::Failed);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_missing_folder_fails_without_creating_anything() {
        let folder = scratch("missing");
        let path = folder.join("gone").join("Summary.pdf");
        assert_eq!(write_new(&path, b"data"), SaveOutcome::Failed);
        assert!(!path.exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_collision_is_settled_with_the_next_neutral_name() {
        let folder = scratch("names");
        assert_eq!(free_name(&folder).as_deref(), Some("Summary.pdf"));
        fs::write(folder.join("Summary.pdf"), b"x").unwrap();
        assert_eq!(free_name(&folder).as_deref(), Some("Summary-02.pdf"));
        fs::write(folder.join("Summary-02.pdf"), b"x").unwrap();
        assert_eq!(free_name(&folder).as_deref(), Some("Summary-03.pdf"));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn network_shares_are_recognised() {
        assert!(looks_remote(Path::new(r"\\server\share\folder")));
        assert!(!looks_remote(Path::new(r"C:\Users\someone\Documents")));
        assert!(!looks_remote(Path::new(r"\\?\C:\Users\someone")));
    }

    #[test]
    fn the_blank_forms_are_embedded_byte_for_byte() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../02_Forms");
        assert_eq!(
            fs::read(root.join("Personal_Questionnaire.pdf")).unwrap(),
            QUESTIONNAIRE
        );
        assert_eq!(
            fs::read(root.join("Paper_Scoring_and_Conversation.pdf")).unwrap(),
            GUIDE
        );
        assert!(QUESTIONNAIRE.starts_with(b"%PDF-"));
        assert!(GUIDE.starts_with(b"%PDF-"));
    }
}
