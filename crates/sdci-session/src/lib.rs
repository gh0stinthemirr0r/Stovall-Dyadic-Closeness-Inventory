//! SDCI session engine.
//!
//! Owns the sole active session, both response sets, permissions and the
//! release decisions. It selects the fields each phase may show and performs
//! no I/O: a shell (the Tauri app, or the browser binding) supplies dialogs
//! and writes files, and reports back through a few shell-only methods.
//!
//! Phases: Welcome → ConsentA → EntryA ⇄ ReviewA → Handoff → ConsentB →
//! EntryB ⇄ ReviewB → RevealConsent → Results ⇄ ExportConsent → Ended.
//! `end` is permitted from every phase.

#![forbid(unsafe_code)]

mod session;
mod view;

pub use sdci_core::{Partner, Row, report::Paper};
pub use session::{Command, EntryTarget, ExportVote, MoveEntry, SaveOutcome, SaveTicket, Session};
pub use view::{
    AuxiliaryView, ComparisonView, DestinationView, Error, ExportView, IPC_CONTRACT_VERSION,
    IndividualView, Notice, OwnView, PairOf, PredictionView, PrivateSummary, ProfileView,
    ProposalView, SharedResults, TopicStatus, View, VoteStepView,
};

#[cfg(test)]
mod tests;
