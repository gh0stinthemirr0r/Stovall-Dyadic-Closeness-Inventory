//! Transport projections.
//!
//! Only these types cross to the webview. Each phase has its own projection
//! holding the least that phase needs: one domain during entry, one person's
//! own counts during review, nothing at all during a handoff. Serialization is
//! derived for projections only. The session itself is never serialized.

use std::fmt;

use sdci_core::{
    Frac, MIN_MATCHED, Partner, Row, Scores,
    report::{Paper, ReportData},
};
use serde::{Deserialize, Serialize};

/// Bumped whenever a projection or command changes shape. The frontend checks
/// it at startup.
pub const IPC_CONTRACT_VERSION: u32 = 1;

/// The one view the interface may render, tagged by phase.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "phase", rename_all_fields = "camelCase")]
pub enum View {
    Welcome {
        revision: u64,
    },
    ConsentA {
        revision: u64,
    },
    ConsentB {
        revision: u64,
    },
    EntryA {
        revision: u64,
        domain: u8,
        ratings: Row,
        return_to_review: bool,
    },
    EntryB {
        revision: u64,
        domain: u8,
        ratings: Row,
        return_to_review: bool,
    },
    ReviewA {
        revision: u64,
        summary: PrivateSummary,
    },
    ReviewB {
        revision: u64,
        summary: PrivateSummary,
    },
    Handoff {
        revision: u64,
    },
    RevealConsent {
        revision: u64,
        step: VoteStepView,
        partner: Partner,
    },
    Results {
        revision: u64,
        results: Box<SharedResults>,
        can_export: bool,
        notice: Option<Notice>,
    },
    ExportConsent {
        revision: u64,
        export: Box<ExportView>,
    },
    Ended {
        revision: u64,
    },
}

impl View {
    pub fn revision(&self) -> u64 {
        match self {
            View::Welcome { revision }
            | View::ConsentA { revision }
            | View::ConsentB { revision }
            | View::EntryA { revision, .. }
            | View::EntryB { revision, .. }
            | View::ReviewA { revision, .. }
            | View::ReviewB { revision, .. }
            | View::Handoff { revision }
            | View::RevealConsent { revision, .. }
            | View::Results { revision, .. }
            | View::ExportConsent { revision, .. }
            | View::Ended { revision } => *revision,
        }
    }

    pub fn phase(&self) -> &'static str {
        match self {
            View::Welcome { .. } => "Welcome",
            View::ConsentA { .. } => "ConsentA",
            View::ConsentB { .. } => "ConsentB",
            View::EntryA { .. } => "EntryA",
            View::EntryB { .. } => "EntryB",
            View::ReviewA { .. } => "ReviewA",
            View::ReviewB { .. } => "ReviewB",
            View::Handoff { .. } => "Handoff",
            View::RevealConsent { .. } => "RevealConsent",
            View::Results { .. } => "Results",
            View::ExportConsent { .. } => "ExportConsent",
            View::Ended { .. } => "Ended",
        }
    }
}

/// Prints the phase and revision only, never the content.
impl fmt::Debug for View {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "View::{}(revision {})", self.phase(), self.revision())
    }
}

/// A private decision is either being made or the device is being passed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum VoteStepView {
    Decide,
    Pass,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum TopicStatus {
    /// All three experience ratings present.
    Complete,
    /// Some left blank.
    Partial,
    /// Nothing entered.
    Blank,
}

/// One person's own coverage and average. Shown only to that person.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrivateSummary {
    pub complete_count: u8,
    pub minimum_for_average: u8,
    pub average: Option<String>,
    /// Twelve entries in instrument order.
    pub topics: Vec<TopicStatus>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct PairOf<T> {
    #[serde(rename = "a")]
    pub a: T,
    #[serde(rename = "b")]
    pub b: T,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct ComparisonView {
    pub a: Option<String>,
    pub b: Option<String>,
    pub pair: Option<String>,
    pub gap: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct IndividualView {
    pub n: u8,
    pub mean: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileView {
    pub n: u8,
    pub shared_domains: Vec<u8>,
    pub a: Option<String>,
    pub b: Option<String>,
    pub pair: Option<String>,
    pub difference_of_means: Option<String>,
    pub mean_domain_gap: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct OwnView {
    pub n: u8,
    pub actual: Option<String>,
    pub ideal: Option<String>,
    /// Desired minus experienced.
    pub signed: Option<String>,
    pub mismatch: Option<String>,
    pub fit: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PredictionView {
    pub n: u8,
    pub mae: Option<String>,
    pub ten_minus_mae: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuxiliaryView {
    pub own: OwnView,
    pub predict_now: PredictionView,
    pub predict_ideal: PredictionView,
}

/// The aggregates both people agreed to see together.
///
/// Final two-decimal strings from the scoring engine. No item responses,
/// per-topic wishes, guesses or reasons for skipping.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedResults {
    pub minimum_matched: u8,
    pub felt_closeness: ComparisonView,
    pub individual: PairOf<IndividualView>,
    pub profile: ProfileView,
    /// Twelve entries in instrument order.
    pub domains: Vec<ComparisonView>,
    pub auxiliary: PairOf<AuxiliaryView>,
}

fn show(value: Option<Frac>) -> Option<String> {
    value.map(|f| f.display())
}

impl SharedResults {
    pub(crate) fn project(scores: &Scores) -> Self {
        let comparison = |c: &sdci_core::Comparison| ComparisonView {
            a: show(c.a),
            b: show(c.b),
            pair: show(c.pair),
            gap: show(c.gap),
        };
        let individual = |i: &sdci_core::Individual| IndividualView {
            n: i.n as u8,
            mean: show(i.mean),
        };
        let prediction = |p: &sdci_core::Prediction| PredictionView {
            n: p.n as u8,
            mae: show(p.mae),
            ten_minus_mae: show(p.ten_minus_mae),
        };
        let auxiliary = |x: &sdci_core::Auxiliary| AuxiliaryView {
            own: OwnView {
                n: x.own.n as u8,
                actual: show(x.own.actual),
                ideal: show(x.own.ideal),
                signed: show(x.own.signed),
                mismatch: show(x.own.mismatch),
                fit: show(x.own.fit),
            },
            predict_now: prediction(&x.predict_now),
            predict_ideal: prediction(&x.predict_ideal),
        };
        Self {
            minimum_matched: MIN_MATCHED as u8,
            felt_closeness: comparison(&scores.felt_closeness),
            individual: PairOf {
                a: individual(&scores.individual[0]),
                b: individual(&scores.individual[1]),
            },
            profile: ProfileView {
                n: scores.profile.n as u8,
                shared_domains: scores.profile.shared_domains.clone(),
                a: show(scores.profile.a),
                b: show(scores.profile.b),
                pair: show(scores.profile.pair),
                difference_of_means: show(scores.profile.difference_of_means),
                mean_domain_gap: show(scores.profile.mean_domain_gap),
            },
            domains: scores.domains.iter().map(comparison).collect(),
            auxiliary: PairOf {
                a: auxiliary(&scores.auxiliary[0]),
                b: auxiliary(&scores.auxiliary[1]),
            },
        }
    }
}

/// What happened to the last report attempt. Never says who decided what.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Notice {
    PdfSaved,
    NoPdfSaved,
    SaveFailed,
    /// The write failed after the file was created. A partial file may remain.
    SaveMayBePartial,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DestinationView {
    pub display_path: String,
    pub file_name: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProposalView {
    pub partner_averages: bool,
    pub domains: Vec<u8>,
    pub paper: Paper,
    pub destination: Option<DestinationView>,
}

/// The current step of one report attempt.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "step",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ExportView {
    /// The pair settles scope, paper size and destination together.
    Propose {
        proposal: ProposalView,
        eligible_domains: Vec<u8>,
        preview: ReportData,
    },
    /// Neutral handoff. Carries no proposal and no earlier decision.
    Pass {
        partner: Partner,
    },
    /// One person privately inspects the frozen proposal.
    Decide {
        partner: Partner,
        proposal: ProposalView,
        preview: ReportData,
    },
    /// Both approved the same frozen proposal. One save is enabled.
    Ready {
        proposal: ProposalView,
        preview: ReportData,
    },
    Saving {
        cancellable: bool,
    },
}

/// A typed failure. Carries no answer values, file paths or platform text.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "code")]
pub enum Error {
    StaleRevision,
    InvalidInput,
    WrongPhase,
    Cancelled,
    WriteFailed,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::StaleRevision => "stale revision",
            Error::InvalidInput => "invalid input",
            Error::WrongPhase => "wrong phase",
            Error::Cancelled => "cancelled",
            Error::WriteFailed => "write failed",
        })
    }
}

impl std::error::Error for Error {}
