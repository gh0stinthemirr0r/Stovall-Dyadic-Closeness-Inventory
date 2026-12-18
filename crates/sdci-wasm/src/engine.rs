//! The engine behind the browser binding, free of any ABI detail.
//!
//! In the browser build the page is both webview and shell. `dispatch` takes
//! the same commands the desktop webview may send. `shell` takes the few
//! requests the desktop keeps in Rust: recording a destination and running
//! the save. Report bytes are rendered here and released only while the
//! session is committing that exact attempt.

use sdci_session::{Command, Error, IPC_CONTRACT_VERSION, SaveOutcome, Session, View};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(
    tag = "cmd",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum ShellCommand {
    ContractVersion,
    SetDestination {
        expected_revision: u64,
        display_path: String,
        file_name: String,
    },
    BeginSave {
        expected_revision: u64,
    },
    CommitSave,
    FinishSave {
        outcome: SaveOutcome,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Reply<T: Serialize> {
    Ok(T),
    Err(Error),
}

fn encode<T: Serialize>(result: Result<T, Error>) -> String {
    let reply = match result {
        Ok(value) => Reply::Ok(value),
        Err(error) => Reply::Err(error),
    };
    serde_json::to_string(&reply)
        .unwrap_or_else(|_| r#"{"err":{"code":"InvalidInput"}}"#.to_string())
}

struct Prepared {
    attempt: u64,
    bytes: Vec<u8>,
    committed: bool,
}

#[derive(Default)]
pub struct Engine {
    session: Session,
    prepared: Option<Prepared>,
}

impl Engine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Drops prepared bytes as soon as their attempt is no longer open.
    fn reconcile(&mut self) {
        if let Some(prepared) = &self.prepared
            && self.session.export_attempt() != Some(prepared.attempt)
        {
            self.prepared = None;
        }
    }

    /// One webview command as JSON in, `{"ok": view}` or `{"err": {"code"}}` out.
    /// Malformed input is rejected before it reaches the session.
    pub fn dispatch(&mut self, request: &str) -> String {
        let result = serde_json::from_str::<Command>(request)
            .map_err(|_| Error::InvalidInput)
            .and_then(|command| self.session.dispatch(command));
        self.reconcile();
        encode(result)
    }

    /// One shell request as JSON.
    pub fn shell(&mut self, request: &str) -> String {
        let Ok(command) = serde_json::from_str::<ShellCommand>(request) else {
            return encode::<View>(Err(Error::InvalidInput));
        };
        let reply = match command {
            ShellCommand::ContractVersion => return encode(Ok(IPC_CONTRACT_VERSION)),
            ShellCommand::SetDestination {
                expected_revision,
                display_path,
                file_name,
            } => self
                .session
                .set_destination(expected_revision, display_path, file_name),
            ShellCommand::BeginSave { expected_revision } => {
                self.session.begin_save(expected_revision).map(|ticket| {
                    let bytes = sdci_report::render(&ticket.report, ticket.paper);
                    self.prepared = Some(Prepared {
                        attempt: ticket.attempt,
                        bytes,
                        committed: false,
                    });
                    self.session.view()
                })
            }
            ShellCommand::CommitSave => match self.prepared.as_mut() {
                Some(prepared) => self.session.commit_save(prepared.attempt).map(|()| {
                    prepared.committed = true;
                    self.session.view()
                }),
                None => Err(Error::Cancelled),
            },
            ShellCommand::FinishSave { outcome } => match self.prepared.take() {
                Some(prepared) if prepared.committed => {
                    Ok(self.session.finish_save(prepared.attempt, outcome))
                }
                Some(prepared) => Ok(self.session.abort_save(prepared.attempt)),
                None => Ok(self.session.view()),
            },
        };
        self.reconcile();
        encode(reply)
    }

    /// The approved document, once, and only after the final commit check.
    pub fn take_report(&mut self) -> Option<Vec<u8>> {
        self.reconcile();
        match self.prepared.as_mut() {
            Some(prepared) if prepared.committed && !prepared.bytes.is_empty() => {
                Some(std::mem::take(&mut prepared.bytes))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn fixture(name: &str) -> Vec<Value> {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let file: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        file["ratings"].as_array().unwrap().clone()
    }

    fn ok(reply: String) -> Value {
        let value: Value = serde_json::from_str(&reply).unwrap();
        assert!(value.get("ok").is_some(), "expected ok, got {value}");
        value["ok"].clone()
    }

    fn send(engine: &mut Engine, mut command: Value, view: &Value) -> Value {
        if command.get("request").is_some() {
            command["request"]["expectedRevision"] = view["revision"].clone();
        } else {
            command["expectedRevision"] = view["revision"].clone();
        }
        ok(engine.dispatch(&command.to_string()))
    }

    fn turn(engine: &mut Engine, view: Value, rows: &[Value]) -> Value {
        let mut view = send(
            engine,
            json!({ "cmd": "participate", "adult": true, "voluntary": true }),
            &view,
        );
        for (index, row) in rows.iter().enumerate() {
            let destination = if index < 11 {
                json!({ "kind": "domain", "id": index + 2 })
            } else {
                json!({ "kind": "review" })
            };
            let request =
                json!({ "fromDomain": index + 1, "ratings": row, "destination": destination });
            view = send(
                engine,
                json!({ "cmd": "move_entry", "request": request }),
                &view,
            );
        }
        send(engine, json!({ "cmd": "finalize" }), &view)
    }

    fn to_results(engine: &mut Engine) -> Value {
        let view = ok(engine.dispatch(r#"{"cmd":"boot"}"#));
        let view = send(engine, json!({ "cmd": "begin" }), &view);
        let view = turn(engine, view, &fixture("Fictional_A_v0.1.json"));
        let view = send(engine, json!({ "cmd": "accept_handoff" }), &view);
        let view = turn(engine, view, &fixture("Fictional_B_v0.1.json"));
        let view = send(
            engine,
            json!({ "cmd": "submit_reveal", "approve": true }),
            &view,
        );
        let view = send(engine, json!({ "cmd": "accept_handoff" }), &view);
        send(
            engine,
            json!({ "cmd": "submit_reveal", "approve": true }),
            &view,
        )
    }

    fn to_ready(engine: &mut Engine) -> Value {
        let view = to_results(engine);
        let view = send(engine, json!({ "cmd": "propose_export" }), &view);
        let request = json!({
            "cmd": "set_destination", "expectedRevision": view["revision"],
            "displayPath": "Private", "fileName": "Summary.pdf"
        });
        let view = ok(engine.shell(&request.to_string()));
        let mut view = send(engine, json!({ "cmd": "freeze_proposal" }), &view);
        let vote = json!({ "agree": true, "ackPartnerAverages": false, "ackDomains": [] });
        for _ in 0..2 {
            view = send(engine, json!({ "cmd": "accept_handoff" }), &view);
            view = send(
                engine,
                json!({ "cmd": "submit_export_vote", "vote": vote }),
                &view,
            );
        }
        assert_eq!(view["export"]["step"], "ready");
        view
    }

    #[test]
    fn a_whole_session_runs_through_json() {
        let mut engine = Engine::new();
        let view = to_results(&mut engine);
        assert_eq!(view["phase"], "Results");
        assert_eq!(view["results"]["profile"]["pair"], "8.11");
        assert_eq!(view["results"]["individual"]["a"]["mean"], "8.17");
    }

    #[test]
    fn report_bytes_are_released_once_after_the_commit() {
        let mut engine = Engine::new();
        let view = to_ready(&mut engine);
        assert!(engine.take_report().is_none());
        let begin = json!({ "cmd": "begin_save", "expectedRevision": view["revision"] });
        ok(engine.shell(&begin.to_string()));
        assert!(
            engine.take_report().is_none(),
            "nothing leaves before the commit check"
        );
        ok(engine.shell(r#"{"cmd":"commit_save"}"#));
        let bytes = engine.take_report().expect("approved document");
        assert!(bytes.starts_with(b"%PDF-"));
        assert!(engine.take_report().is_none(), "bytes are handed over once");
        let view = ok(engine.shell(r#"{"cmd":"finish_save","outcome":"saved"}"#));
        assert_eq!(view["notice"], "pdfSaved");
    }

    #[test]
    fn ending_the_session_drops_prepared_bytes() {
        let mut engine = Engine::new();
        let view = to_ready(&mut engine);
        let begin = json!({ "cmd": "begin_save", "expectedRevision": view["revision"] });
        ok(engine.shell(&begin.to_string()));
        ok(engine.dispatch(r#"{"cmd":"end"}"#));
        let reply: Value = serde_json::from_str(&engine.shell(r#"{"cmd":"commit_save"}"#)).unwrap();
        assert_eq!(reply["err"]["code"], "Cancelled");
        assert!(engine.take_report().is_none());
    }

    #[test]
    fn malformed_requests_get_a_typed_error() {
        let mut engine = Engine::new();
        for request in [
            "",
            "{",
            r#"{"cmd":"dump"}"#,
            r#"{"cmd":"begin","expectedRevision":"1"}"#,
        ] {
            let reply: Value = serde_json::from_str(&engine.dispatch(request)).unwrap();
            assert_eq!(reply["err"]["code"], "InvalidInput", "request {request:?}");
        }
        // Shell requests are not reachable through the webview entry point.
        let reply: Value =
            serde_json::from_str(&engine.dispatch(r#"{"cmd":"commit_save"}"#)).unwrap();
        assert_eq!(reply["err"]["code"], "InvalidInput");
        assert_eq!(
            ok(engine.shell(r#"{"cmd":"contract_version"}"#)),
            json!(IPC_CONTRACT_VERSION)
        );
    }
}
