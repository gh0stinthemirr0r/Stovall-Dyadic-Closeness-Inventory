//! SDCI 0.1 scoring core.
//!
//! This crate validates ratings, calculates exact summaries and produces the
//! deterministic two-decimal displays. It has no Tauri, network, filesystem or
//! clock dependency. The release oracle is `04_Analysis/sdci.py`.
//!
//! Types that can carry a person's answers or scores print a redacted `Debug`
//! form, so an accidental `{:?}` in a log line cannot disclose them.

#![forbid(unsafe_code)]

mod bank;
mod frac;
mod rating;
pub mod report;
mod score;

pub use bank::{DOMAINS, Domain, INSTRUMENT, INSTRUMENT_VERSION};
pub use frac::Frac;
pub use rating::{AnswerFile, Answers, DomainId, Rating, Row, SLOTS};
pub use score::{
    Auxiliary, Comparison, DOMAIN_COUNT, Individual, MIN_MATCHED, Own, Partner, Prediction,
    Profile, Scores, personal, score,
};
