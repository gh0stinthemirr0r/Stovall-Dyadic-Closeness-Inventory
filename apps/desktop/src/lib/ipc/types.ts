// Transport contract with the Rust session engine.
//
// These types mirror `crates/sdci-session/src/view.rs` and the `Command` enum
// in `session.rs`. The interface renders one discriminated view at a time and
// holds no scoring formulas or answer history.

/** Must equal `IPC_CONTRACT_VERSION` in the session crate. Checked at startup. */
export const IPC_CONTRACT_VERSION = 1;

export type Partner = 'A' | 'B';
export type Rating = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | null;
/** `x1`, `x2`, `x3`, `ideal`, `guess_now`, `guess_ideal`. */
export type Row = [Rating, Rating, Rating, Rating, Rating, Rating];
export type Paper = 'Letter' | 'A4';
export type TopicStatus = 'complete' | 'partial' | 'blank';
export type Notice = 'pdfSaved' | 'noPdfSaved' | 'saveFailed' | 'saveMayBePartial';
export type ErrorCode = 'StaleRevision' | 'InvalidInput' | 'WrongPhase' | 'Cancelled' | 'WriteFailed';

export interface PrivateSummary {
  completeCount: number;
  minimumForAverage: number;
  average: string | null;
  topics: TopicStatus[];
}

export interface ComparisonView {
  a: string | null;
  b: string | null;
  pair: string | null;
  gap: string | null;
}

export interface IndividualView {
  n: number;
  mean: string | null;
}

export interface ProfileView {
  n: number;
  sharedDomains: number[];
  a: string | null;
  b: string | null;
  pair: string | null;
  differenceOfMeans: string | null;
  meanDomainGap: string | null;
}

export interface OwnView {
  n: number;
  actual: string | null;
  ideal: string | null;
  signed: string | null;
  mismatch: string | null;
  fit: string | null;
}

export interface PredictionView {
  n: number;
  mae: string | null;
  tenMinusMae: string | null;
}

export interface AuxiliaryView {
  own: OwnView;
  predictNow: PredictionView;
  predictIdeal: PredictionView;
}

export interface SharedResults {
  minimumMatched: number;
  feltCloseness: ComparisonView;
  individual: { a: IndividualView; b: IndividualView };
  profile: ProfileView;
  domains: ComparisonView[];
  auxiliary: { a: AuxiliaryView; b: AuxiliaryView };
}

export interface ReportCard {
  label: string;
  value: string | null;
  caption: string;
}

export interface ReportTable {
  heading: string;
  columns: string[];
  rows: string[][];
  note: string;
}

/** Every visible string of the optional PDF. The preview renders exactly this. */
export interface ReportData {
  kicker: string;
  status: string;
  title: string;
  subtitle: string;
  cards: [ReportCard, ReportCard];
  partner: ReportTable | null;
  comparisons: ReportTable | null;
  closing: string;
  footer: string;
}

export interface Proposal {
  partnerAverages: boolean;
  domains: number[];
  paper: Paper;
  destination: { displayPath: string; fileName: string } | null;
}

export type ExportView =
  | { step: 'propose'; proposal: Proposal; eligibleDomains: number[]; preview: ReportData }
  | { step: 'pass'; partner: Partner }
  | { step: 'decide'; partner: Partner; proposal: Proposal; preview: ReportData }
  | { step: 'ready'; proposal: Proposal; preview: ReportData }
  | { step: 'saving'; cancellable: boolean };

export type ViewDto =
  | { phase: 'Welcome'; revision: number }
  | { phase: 'ConsentA' | 'ConsentB'; revision: number }
  | { phase: 'EntryA' | 'EntryB'; revision: number; domain: number; ratings: Row; returnToReview: boolean }
  | { phase: 'ReviewA' | 'ReviewB'; revision: number; summary: PrivateSummary }
  | { phase: 'Handoff'; revision: number }
  | { phase: 'RevealConsent'; revision: number; step: 'decide' | 'pass'; partner: Partner }
  | { phase: 'Results'; revision: number; results: SharedResults; canExport: boolean; notice: Notice | null }
  | { phase: 'ExportConsent'; revision: number; export: ExportView }
  | { phase: 'Ended'; revision: number };

export type Phase = ViewDto['phase'];
export type EntryView = Extract<ViewDto, { phase: 'EntryA' | 'EntryB' }>;
export type ReviewView = Extract<ViewDto, { phase: 'ReviewA' | 'ReviewB' }>;
export type ResultsView = Extract<ViewDto, { phase: 'Results' }>;
export type ExportConsentView = Extract<ViewDto, { phase: 'ExportConsent' }>;

export type EntryTarget = { kind: 'domain'; id: number } | { kind: 'review' };

export interface MoveEntry {
  expectedRevision: number;
  fromDomain: number;
  ratings: Row;
  destination: EntryTarget;
}

export interface ExportVote {
  agree: boolean;
  ackPartnerAverages: boolean;
  ackDomains: number[];
}

/** Every command the interface may send. The role is never part of a command. */
export type Command =
  | { cmd: 'begin'; expectedRevision: number }
  | { cmd: 'participate'; expectedRevision: number; adult: boolean; voluntary: boolean }
  | { cmd: 'decline'; expectedRevision: number }
  | { cmd: 'move_entry'; request: MoveEntry }
  | { cmd: 'reopen_domain'; expectedRevision: number; domain: number }
  | { cmd: 'finalize'; expectedRevision: number }
  | { cmd: 'accept_handoff'; expectedRevision: number }
  | { cmd: 'submit_reveal'; expectedRevision: number; approve: boolean }
  | { cmd: 'propose_export'; expectedRevision: number }
  | { cmd: 'set_export_scope'; expectedRevision: number; partnerAverages: boolean; domains: number[]; paper: Paper }
  | { cmd: 'freeze_proposal'; expectedRevision: number }
  | { cmd: 'submit_export_vote'; expectedRevision: number; vote: ExportVote }
  | { cmd: 'cancel_export'; expectedRevision: number }
  | { cmd: 'end' }
  | { cmd: 'restart'; expectedRevision: number };

export type BlankForm = 'questionnaire' | 'guide';

/** Result of asking for a fresh blank copy of a paper form. */
export type BlankFormResult = 'saved' | 'cancelled' | 'exists' | 'failed';

/** A typed failure. Never carries payloads, paths or platform text. */
export class EngineError extends Error {
  readonly code: ErrorCode | 'Unavailable';

  constructor(code: ErrorCode | 'Unavailable') {
    super(code);
    this.name = 'EngineError';
    this.code = code;
  }
}

/** The one adapter every call goes through. */
export interface Engine {
  readonly shell: 'tauri' | 'web';
  /** Starts from an empty session. Whatever was open before is discarded. */
  boot(): Promise<ViewDto>;
  send(command: Command): Promise<ViewDto>;
  /** Opens the shell's folder picker and records the destination for this attempt. */
  chooseDestination(expectedRevision: number): Promise<ViewDto>;
  /** Runs the single authorized save. */
  saveReport(expectedRevision: number): Promise<ViewDto>;
  /** Closes the window where the shell can. */
  close?: () => Promise<void>;
}

export function isEntry(view: ViewDto): view is EntryView {
  return view.phase === 'EntryA' || view.phase === 'EntryB';
}

export function isReview(view: ViewDto): view is ReviewView {
  return view.phase === 'ReviewA' || view.phase === 'ReviewB';
}

/** The person whose private turn or decision this view belongs to, if any. */
export function activePartner(view: ViewDto): Partner | null {
  switch (view.phase) {
    case 'ConsentA':
    case 'EntryA':
    case 'ReviewA':
      return 'A';
    case 'ConsentB':
    case 'EntryB':
    case 'ReviewB':
      return 'B';
    case 'RevealConsent':
      return view.partner;
    case 'ExportConsent':
      return view.export.step === 'pass' || view.export.step === 'decide' ? view.export.partner : null;
    default:
      return null;
  }
}
