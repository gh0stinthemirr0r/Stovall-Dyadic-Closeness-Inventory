//! The sole active session and every permitted transition.
//!
//! Each command is validated against the expected revision, the current phase
//! and the active role before anything changes. A committed transition bumps a
//! process-wide monotonic revision, including a fresh session, so a reply to
//! an older view can never be mistaken for the current one. The role always
//! comes from state. A caller cannot choose whose answers to read.

use std::fmt;

use sdci_core::{
    Answers, DomainId, Partner, Row, Scores, personal,
    report::{Paper, ReportData, ReportScope},
    score,
};
use serde::Deserialize;

use crate::view::{
    DestinationView, Error, ExportView, Notice, PrivateSummary, ProposalView, SharedResults,
    TopicStatus, View, VoteStepView,
};

/// Where an entry move should land.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum EntryTarget {
    Domain { id: u8 },
    Review,
}

/// Saves one domain's six slots and asks for the next view.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MoveEntry {
    pub expected_revision: u64,
    pub from_domain: u8,
    pub ratings: Row,
    pub destination: EntryTarget,
}

/// One person's private decision on a frozen report proposal.
///
/// Approval needs the agreement and an acknowledgement of every extra in the
/// proposal, each given separately. Anything else counts as a decline.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExportVote {
    pub agree: bool,
    pub ack_partner_averages: bool,
    pub ack_domains: Vec<u8>,
}

/// Every command the webview may send.
#[derive(Clone, Deserialize)]
#[serde(
    tag = "cmd",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Command {
    Boot,
    Begin {
        expected_revision: u64,
    },
    Participate {
        expected_revision: u64,
        adult: bool,
        voluntary: bool,
    },
    Decline {
        expected_revision: u64,
    },
    MoveEntry {
        request: MoveEntry,
    },
    ReopenDomain {
        expected_revision: u64,
        domain: u8,
    },
    Finalize {
        expected_revision: u64,
    },
    AcceptHandoff {
        expected_revision: u64,
    },
    SubmitReveal {
        expected_revision: u64,
        approve: bool,
    },
    ProposeExport {
        expected_revision: u64,
    },
    SetExportScope {
        expected_revision: u64,
        partner_averages: bool,
        domains: Vec<u8>,
        paper: Paper,
    },
    FreezeProposal {
        expected_revision: u64,
    },
    SubmitExportVote {
        expected_revision: u64,
        vote: ExportVote,
    },
    CancelExport {
        expected_revision: u64,
    },
    End,
    Restart {
        expected_revision: u64,
    },
}

/// What a finished write reports back.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SaveOutcome {
    Saved,
    Failed,
    /// The file was created but the write did not complete.
    FailedMaybePartial,
}

/// The approved material for one save. Handed to the shell exactly once.
pub struct SaveTicket {
    pub attempt: u64,
    pub report: ReportData,
    pub paper: Paper,
    pub file_name: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VoteStep {
    /// Neutral handoff before `to` decides. `earlier` holds the first decision
    /// once it exists. It never reaches a projection.
    Pass { to: Partner, earlier: Option<bool> },
    Decide {
        voter: Partner,
        earlier: Option<bool>,
    },
}

#[derive(Clone, PartialEq, Eq)]
struct Destination {
    display_path: String,
    file_name: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ExportStep {
    Propose,
    Vote(VoteStep),
    Ready,
    Preparing,
    Committing,
}

#[derive(Clone, PartialEq, Eq)]
struct Export {
    attempt: u64,
    scope: ReportScope,
    paper: Paper,
    destination: Option<Destination>,
    step: ExportStep,
}

#[derive(Clone, PartialEq, Eq)]
enum Phase {
    Welcome,
    Consent(Partner),
    Entry {
        who: Partner,
        domain: DomainId,
        return_to_review: bool,
    },
    Review(Partner),
    Handoff,
    Reveal(VoteStep),
    Results {
        notice: Option<Notice>,
    },
    Export(Export),
    Ended,
}

/// The single in-memory session. Nothing here is ever written to disk.
pub struct Session {
    revision: u64,
    attempts: u64,
    phase: Phase,
    answers: [Answers; 2],
    scores: Option<Scores>,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Session(revision {})", self.revision)
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

type Outcome = Result<View, Error>;

impl Session {
    pub fn new() -> Self {
        Self {
            revision: 1,
            attempts: 0,
            phase: Phase::Welcome,
            answers: [Answers::default(), Answers::default()],
            scores: None,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// The attempt a destination or save belongs to, while a report is open.
    pub fn export_attempt(&self) -> Option<u64> {
        match &self.phase {
            Phase::Export(export) => Some(export.attempt),
            _ => None,
        }
    }

    // ----- helpers ---------------------------------------------------------

    fn check(&self, expected: u64) -> Result<(), Error> {
        if expected == self.revision {
            Ok(())
        } else {
            Err(Error::StaleRevision)
        }
    }

    fn commit(&mut self, phase: Phase) -> View {
        self.phase = phase;
        self.revision += 1;
        self.view()
    }

    /// Discards answers, decisions, results and any open report attempt.
    fn wipe(&mut self) {
        for answers in &mut self.answers {
            answers.clear();
        }
        self.scores = None;
    }

    fn summary(&self, who: Partner) -> PrivateSummary {
        let answers = &self.answers[who.index()];
        let own = personal(answers);
        PrivateSummary {
            complete_count: own.n as u8,
            minimum_for_average: sdci_core::MIN_MATCHED as u8,
            average: own.mean.map(|f| f.display()),
            topics: answers
                .rows()
                .iter()
                .map(|row| {
                    if row.domain_sum().is_some() {
                        TopicStatus::Complete
                    } else if row.is_blank() {
                        TopicStatus::Blank
                    } else {
                        TopicStatus::Partial
                    }
                })
                .collect(),
        }
    }

    fn proposal_view(export: &Export) -> ProposalView {
        ProposalView {
            partner_averages: export.scope.partner_averages,
            domains: export.scope.domains.iter().map(|d| d.get()).collect(),
            paper: export.paper,
            destination: export.destination.as_ref().map(|d| DestinationView {
                display_path: d.display_path.clone(),
                file_name: d.file_name.clone(),
            }),
        }
    }

    fn preview(&self, export: &Export) -> Option<ReportData> {
        ReportData::build(self.scores.as_ref()?, &export.scope).ok()
    }

    // ----- projection ------------------------------------------------------

    /// The view the current phase permits. Contains nothing else.
    pub fn view(&self) -> View {
        let revision = self.revision;
        match &self.phase {
            Phase::Welcome => View::Welcome { revision },
            Phase::Consent(Partner::A) => View::ConsentA { revision },
            Phase::Consent(Partner::B) => View::ConsentB { revision },
            Phase::Entry {
                who,
                domain,
                return_to_review,
            } => {
                let (domain, ratings, return_to_review) = (
                    domain.get(),
                    self.answers[who.index()].row(*domain),
                    *return_to_review,
                );
                match who {
                    Partner::A => View::EntryA {
                        revision,
                        domain,
                        ratings,
                        return_to_review,
                    },
                    Partner::B => View::EntryB {
                        revision,
                        domain,
                        ratings,
                        return_to_review,
                    },
                }
            }
            Phase::Review(Partner::A) => View::ReviewA {
                revision,
                summary: self.summary(Partner::A),
            },
            Phase::Review(Partner::B) => View::ReviewB {
                revision,
                summary: self.summary(Partner::B),
            },
            Phase::Handoff => View::Handoff { revision },
            Phase::Reveal(VoteStep::Decide { voter, .. }) => View::RevealConsent {
                revision,
                step: VoteStepView::Decide,
                partner: *voter,
            },
            Phase::Reveal(VoteStep::Pass { to, .. }) => View::RevealConsent {
                revision,
                step: VoteStepView::Pass,
                partner: *to,
            },
            Phase::Results { notice } => match &self.scores {
                Some(scores) => View::Results {
                    revision,
                    results: Box::new(SharedResults::project(scores)),
                    can_export: ReportData::available(scores),
                    notice: *notice,
                },
                // Unreachable by construction. Fail closed rather than show nothing useful.
                None => View::Ended { revision },
            },
            Phase::Export(export) => {
                let projected = match export.step {
                    ExportStep::Vote(VoteStep::Pass { to, .. }) => {
                        Some(ExportView::Pass { partner: to })
                    }
                    ExportStep::Preparing => Some(ExportView::Saving { cancellable: true }),
                    ExportStep::Committing => Some(ExportView::Saving { cancellable: false }),
                    ExportStep::Propose => {
                        self.preview(export).map(|preview| ExportView::Propose {
                            proposal: Self::proposal_view(export),
                            eligible_domains: self
                                .scores
                                .as_ref()
                                .map(|s| {
                                    ReportData::eligible_domains(s)
                                        .iter()
                                        .map(|d| d.get())
                                        .collect()
                                })
                                .unwrap_or_default(),
                            preview,
                        })
                    }
                    ExportStep::Vote(VoteStep::Decide { voter, .. }) => {
                        self.preview(export).map(|preview| ExportView::Decide {
                            partner: voter,
                            proposal: Self::proposal_view(export),
                            preview,
                        })
                    }
                    ExportStep::Ready => self.preview(export).map(|preview| ExportView::Ready {
                        proposal: Self::proposal_view(export),
                        preview,
                    }),
                };
                match projected {
                    Some(export) => View::ExportConsent {
                        revision,
                        export: Box::new(export),
                    },
                    None => View::Ended { revision },
                }
            }
            Phase::Ended => View::Ended { revision },
        }
    }

    // ----- lifecycle -------------------------------------------------------

    /// Called when the interface starts or reloads. Whatever was open is
    /// discarded. A lost webview ends the session and nothing is restored.
    pub fn boot(&mut self) -> View {
        self.wipe();
        self.commit(Phase::Welcome)
    }

    /// Immediate stop. Permitted from every phase and never needs a revision,
    /// because an explicit stop always takes priority.
    pub fn end(&mut self) -> View {
        self.wipe();
        if self.phase == Phase::Ended {
            self.view()
        } else {
            self.commit(Phase::Ended)
        }
    }

    pub fn restart(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        match self.phase {
            Phase::Ended => {
                self.wipe();
                Ok(self.commit(Phase::Welcome))
            }
            _ => Err(Error::WrongPhase),
        }
    }

    // ----- consent and entry ----------------------------------------------

    pub fn begin(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        match self.phase {
            Phase::Welcome => {
                self.wipe();
                Ok(self.commit(Phase::Consent(Partner::A)))
            }
            _ => Err(Error::WrongPhase),
        }
    }

    /// Explicit adult confirmation and voluntary agreement, both required.
    pub fn participate(&mut self, expected: u64, adult: bool, voluntary: bool) -> Outcome {
        self.check(expected)?;
        let Phase::Consent(who) = self.phase else {
            return Err(Error::WrongPhase);
        };
        if !(adult && voluntary) {
            return Err(Error::InvalidInput);
        }
        Ok(self.commit(Phase::Entry {
            who,
            domain: DomainId::FIRST,
            return_to_review: false,
        }))
    }

    /// Declining ends the session. The end screen gives no reason.
    pub fn decline(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        match self.phase {
            Phase::Consent(_) => Ok(self.end()),
            _ => Err(Error::WrongPhase),
        }
    }

    pub fn move_entry(&mut self, request: MoveEntry) -> Outcome {
        self.check(request.expected_revision)?;
        let Phase::Entry {
            who,
            domain,
            return_to_review,
        } = self.phase
        else {
            return Err(Error::WrongPhase);
        };
        // Validate the whole request before replacing the prior row.
        if request.from_domain != domain.get() {
            return Err(Error::InvalidInput);
        }
        let next = match request.destination {
            EntryTarget::Review => Phase::Review(who),
            EntryTarget::Domain { id } => {
                let domain = DomainId::new(id).ok_or(Error::InvalidInput)?;
                Phase::Entry {
                    who,
                    domain,
                    return_to_review,
                }
            }
        };
        self.answers[who.index()].set_row(domain, request.ratings);
        Ok(self.commit(next))
    }

    /// Reopens one of the active person's own domains from their review.
    pub fn reopen_domain(&mut self, expected: u64, domain: u8) -> Outcome {
        self.check(expected)?;
        let Phase::Review(who) = self.phase else {
            return Err(Error::WrongPhase);
        };
        let domain = DomainId::new(domain).ok_or(Error::InvalidInput)?;
        Ok(self.commit(Phase::Entry {
            who,
            domain,
            return_to_review: true,
        }))
    }

    /// Ends a private turn. After this the person cannot reopen their answers.
    pub fn finalize(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        match self.phase {
            Phase::Review(Partner::A) => Ok(self.commit(Phase::Handoff)),
            Phase::Review(Partner::B) => Ok(self.commit(Phase::Reveal(VoteStep::Decide {
                voter: Partner::B,
                earlier: None,
            }))),
            _ => Err(Error::WrongPhase),
        }
    }

    /// A fresh activation on a neutral screen by the person now holding the device.
    pub fn accept_handoff(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        let next = match &self.phase {
            Phase::Handoff => Phase::Consent(Partner::B),
            Phase::Reveal(VoteStep::Pass { to, earlier }) => Phase::Reveal(VoteStep::Decide {
                voter: *to,
                earlier: *earlier,
            }),
            Phase::Export(export) => match export.step {
                ExportStep::Vote(VoteStep::Pass { to, earlier }) => Phase::Export(Export {
                    step: ExportStep::Vote(VoteStep::Decide { voter: to, earlier }),
                    ..export.clone()
                }),
                _ => return Err(Error::WrongPhase),
            },
            _ => return Err(Error::WrongPhase),
        };
        Ok(self.commit(next))
    }

    // ----- mutual reveal ---------------------------------------------------

    /// One private decision about showing the shared summary.
    ///
    /// The first decision leads to the same neutral handoff either way. After
    /// the second, mutual agreement opens the results. Anything else ends the
    /// session without saying who declined.
    pub fn submit_reveal(&mut self, expected: u64, approve: bool) -> Outcome {
        self.check(expected)?;
        let Phase::Reveal(VoteStep::Decide { voter, earlier }) = self.phase else {
            return Err(Error::WrongPhase);
        };
        match earlier {
            None => Ok(self.commit(Phase::Reveal(VoteStep::Pass {
                to: voter.other(),
                earlier: Some(approve),
            }))),
            Some(first) if first && approve => {
                self.scores = Some(score(&self.answers[0], &self.answers[1]));
                // Raw answers are not needed once the agreed aggregates exist.
                for answers in &mut self.answers {
                    answers.clear();
                }
                Ok(self.commit(Phase::Results { notice: None }))
            }
            Some(_) => Ok(self.end()),
        }
    }

    // ----- optional report -------------------------------------------------

    /// Opens a fresh attempt with the smallest summary and every extra off.
    /// Permission to look together grants no permission to save.
    pub fn propose_export(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        let Phase::Results { .. } = self.phase else {
            return Err(Error::WrongPhase);
        };
        if !self.scores.as_ref().is_some_and(ReportData::available) {
            return Err(Error::WrongPhase);
        }
        self.attempts += 1;
        Ok(self.commit(Phase::Export(Export {
            attempt: self.attempts,
            scope: ReportScope::default(),
            paper: Paper::default(),
            destination: None,
            step: ExportStep::Propose,
        })))
    }

    fn proposing(&self) -> Result<&Export, Error> {
        match &self.phase {
            Phase::Export(export) if export.step == ExportStep::Propose => Ok(export),
            _ => Err(Error::WrongPhase),
        }
    }

    pub fn set_export_scope(
        &mut self,
        expected: u64,
        partner_averages: bool,
        domains: Vec<u8>,
        paper: Paper,
    ) -> Outcome {
        self.check(expected)?;
        let export = self.proposing()?.clone();
        let scores = self.scores.as_ref().ok_or(Error::WrongPhase)?;
        let mut rows = domains
            .into_iter()
            .map(DomainId::new)
            .collect::<Option<Vec<_>>>()
            .ok_or(Error::InvalidInput)?;
        rows.sort_unstable();
        rows.dedup();
        let scope = ReportScope {
            partner_averages,
            domains: rows,
        };
        ReportData::build(scores, &scope).map_err(|_| Error::InvalidInput)?;
        Ok(self.commit(Phase::Export(Export {
            scope,
            paper,
            ..export
        })))
    }

    /// Records where the shell would write. Shell only: the webview never
    /// supplies a path. The session keeps display text; the shell keeps the
    /// handle, bound to the same attempt.
    pub fn set_destination(
        &mut self,
        expected: u64,
        display_path: String,
        file_name: String,
    ) -> Outcome {
        self.check(expected)?;
        let export = self.proposing()?.clone();
        if display_path.is_empty() || file_name.is_empty() {
            return Err(Error::InvalidInput);
        }
        let destination = Some(Destination {
            display_path,
            file_name,
        });
        Ok(self.commit(Phase::Export(Export {
            destination,
            ..export
        })))
    }

    /// Freezes scope, paper size and destination, then starts the private turns.
    pub fn freeze_proposal(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        let export = self.proposing()?.clone();
        if export.destination.is_none() {
            return Err(Error::InvalidInput);
        }
        let step = ExportStep::Vote(VoteStep::Pass {
            to: Partner::A,
            earlier: None,
        });
        Ok(self.commit(Phase::Export(Export { step, ..export })))
    }

    pub fn submit_export_vote(&mut self, expected: u64, vote: ExportVote) -> Outcome {
        self.check(expected)?;
        let Phase::Export(export) = &self.phase else {
            return Err(Error::WrongPhase);
        };
        let ExportStep::Vote(VoteStep::Decide { voter, earlier }) = export.step else {
            return Err(Error::WrongPhase);
        };
        let export = export.clone();
        let mut acknowledged = vote.ack_domains;
        acknowledged.sort_unstable();
        acknowledged.dedup();
        let proposed: Vec<u8> = export.scope.domains.iter().map(|d| d.get()).collect();
        let approved = vote.agree
            && vote.ack_partner_averages == export.scope.partner_averages
            && acknowledged == proposed;
        match earlier {
            None => {
                let step = ExportStep::Vote(VoteStep::Pass {
                    to: voter.other(),
                    earlier: Some(approved),
                });
                Ok(self.commit(Phase::Export(Export { step, ..export })))
            }
            Some(first) if first && approved => Ok(self.commit(Phase::Export(Export {
                step: ExportStep::Ready,
                ..export
            }))),
            Some(_) => Ok(self.commit(Phase::Results {
                notice: Some(Notice::NoPdfSaved),
            })),
        }
    }

    /// Cancels the attempt from a shared step. Both approvals are discarded
    /// and no reason is recorded. During a private turn a person declines
    /// through their vote instead, so that the next screen stays neutral.
    pub fn cancel_export(&mut self, expected: u64) -> Outcome {
        self.check(expected)?;
        match &self.phase {
            Phase::Export(export)
                if matches!(
                    export.step,
                    ExportStep::Propose | ExportStep::Ready | ExportStep::Preparing
                ) =>
            {
                Ok(self.commit(Phase::Results {
                    notice: Some(Notice::NoPdfSaved),
                }))
            }
            _ => Err(Error::WrongPhase),
        }
    }

    /// Consumes both approvals and hands the approved material to the shell.
    /// Shell only. A second call fails, also after a failed save.
    pub fn begin_save(&mut self, expected: u64) -> Result<SaveTicket, Error> {
        self.check(expected)?;
        let Phase::Export(export) = &self.phase else {
            return Err(Error::WrongPhase);
        };
        if export.step != ExportStep::Ready {
            return Err(Error::WrongPhase);
        }
        let export = export.clone();
        let report = self.preview(&export).ok_or(Error::WrongPhase)?;
        let file_name = export
            .destination
            .as_ref()
            .map(|d| d.file_name.clone())
            .ok_or(Error::WrongPhase)?;
        let ticket = SaveTicket {
            attempt: export.attempt,
            report,
            paper: export.paper,
            file_name,
        };
        self.commit(Phase::Export(Export {
            step: ExportStep::Preparing,
            ..export
        }));
        Ok(ticket)
    }

    /// The last check before bytes leave memory. Fails if the attempt was
    /// cancelled or the session ended while the document was being prepared.
    pub fn commit_save(&mut self, attempt: u64) -> Result<(), Error> {
        match &self.phase {
            Phase::Export(export)
                if export.attempt == attempt && export.step == ExportStep::Preparing =>
            {
                let export = export.clone();
                self.commit(Phase::Export(Export {
                    step: ExportStep::Committing,
                    ..export
                }));
                Ok(())
            }
            _ => Err(Error::Cancelled),
        }
    }

    /// Records the result of the write and returns to the results.
    /// A late call for another attempt, or after the session ended, changes nothing.
    pub fn finish_save(&mut self, attempt: u64, outcome: SaveOutcome) -> View {
        match &self.phase {
            Phase::Export(export)
                if export.attempt == attempt && export.step == ExportStep::Committing =>
            {
                let notice = match outcome {
                    SaveOutcome::Saved => Notice::PdfSaved,
                    SaveOutcome::Failed => Notice::SaveFailed,
                    SaveOutcome::FailedMaybePartial => Notice::SaveMayBePartial,
                };
                self.commit(Phase::Results {
                    notice: Some(notice),
                })
            }
            _ => self.view(),
        }
    }

    /// Abandons a save that could not start, for example when the destination
    /// handle is gone. Approvals stay consumed.
    pub fn abort_save(&mut self, attempt: u64) -> View {
        match &self.phase {
            Phase::Export(export)
                if export.attempt == attempt
                    && matches!(export.step, ExportStep::Preparing | ExportStep::Committing) =>
            {
                self.commit(Phase::Results {
                    notice: Some(Notice::SaveFailed),
                })
            }
            _ => self.view(),
        }
    }

    // ----- dispatch --------------------------------------------------------

    /// Routes one webview command to its transition.
    pub fn dispatch(&mut self, command: Command) -> Outcome {
        match command {
            Command::Boot => Ok(self.boot()),
            Command::Begin { expected_revision } => self.begin(expected_revision),
            Command::Participate {
                expected_revision,
                adult,
                voluntary,
            } => self.participate(expected_revision, adult, voluntary),
            Command::Decline { expected_revision } => self.decline(expected_revision),
            Command::MoveEntry { request } => self.move_entry(request),
            Command::ReopenDomain {
                expected_revision,
                domain,
            } => self.reopen_domain(expected_revision, domain),
            Command::Finalize { expected_revision } => self.finalize(expected_revision),
            Command::AcceptHandoff { expected_revision } => self.accept_handoff(expected_revision),
            Command::SubmitReveal {
                expected_revision,
                approve,
            } => self.submit_reveal(expected_revision, approve),
            Command::ProposeExport { expected_revision } => self.propose_export(expected_revision),
            Command::SetExportScope {
                expected_revision,
                partner_averages,
                domains,
                paper,
            } => self.set_export_scope(expected_revision, partner_averages, domains, paper),
            Command::FreezeProposal { expected_revision } => {
                self.freeze_proposal(expected_revision)
            }
            Command::SubmitExportVote {
                expected_revision,
                vote,
            } => self.submit_export_vote(expected_revision, vote),
            Command::CancelExport { expected_revision } => self.cancel_export(expected_revision),
            Command::End => Ok(self.end()),
            Command::Restart { expected_revision } => self.restart(expected_revision),
        }
    }
}
