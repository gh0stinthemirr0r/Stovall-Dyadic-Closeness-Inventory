//! The narrow report object for the optional PDF.
//!
//! A [`ReportData`] is built from the scoring result and one approved scope.
//! It carries every visible string of the document and nothing else. The PDF
//! renderer and the on-screen preview both read this object, so what a person
//! approves is what gets written.
//!
//! Never in this object: raw responses, ideals, guesses, prediction or fit
//! scores, timestamps, names, paths, identifiers or consent records.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    bank::{DOMAINS, INSTRUMENT_VERSION},
    rating::DomainId,
    score::{MIN_MATCHED, Scores},
};

pub const TITLE: &str = "Four weeks together";
pub const SUBTITLE: &str = "Two perspectives on the last four weeks / Scores from 0 to 10";
pub const STATUS: &str = "Exploratory exercise";
pub const FOOTER: &str = "Stovall Dyadic Closeness Inventory";
pub const CLOSING: &str = "Each person can decide what these answers mean to them. They describe the last \
four weeks. This experimental exercise cannot establish safety, rank a relationship or predict its future. \
A small difference can occur at any level of closeness.";
const NOT_SHOWN: &str = "Not shown";

/// Paper size of the optional PDF. Portrait, 18 mm margins.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Paper {
    #[default]
    Letter,
    A4,
}

/// What the pair proposes to include beyond the smallest summary.
///
/// Each attempt starts from [`ReportScope::default`], with every extra off.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ReportScope {
    pub partner_averages: bool,
    /// Complete shared domains to show as rows. Sorted, unique, instrument order.
    pub domains: Vec<DomainId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReportError {
    /// Neither summary midpoint is available, so there is nothing to report.
    NothingToReport,
    /// A requested row is not a domain both people completed, or rows repeat.
    InvalidScope,
}

/// One summary figure with its label and caption. `value` is absent when the
/// figure is unavailable, and the caption then says so in plain language.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub label: String,
    pub value: Option<String>,
    pub caption: String,
}

/// A heading, a table and one explanatory note. The first column is text and
/// the rest are right-aligned figures.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableSection {
    pub heading: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub note: String,
}

/// Everything the optional report may contain, as final display strings.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportData {
    pub kicker: String,
    pub status: String,
    pub title: String,
    pub subtitle: String,
    pub cards: [Card; 2],
    pub partner: Option<TableSection>,
    pub comparisons: Option<TableSection>,
    pub closing: String,
    pub footer: String,
}

impl fmt::Debug for ReportData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReportData(..)")
    }
}

fn count_word(n: usize) -> &'static str {
    const WORDS: [&str; 13] = [
        "No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight", "Nine", "Ten",
        "Eleven", "Twelve",
    ];
    WORDS.get(n).copied().unwrap_or("Several")
}

impl ReportData {
    /// A report can be offered only when at least one summary midpoint exists.
    pub fn available(scores: &Scores) -> bool {
        scores.felt_closeness.pair.is_some() || scores.profile.pair.is_some()
    }

    /// Complete shared domains, the only rows a pair may choose to add.
    pub fn eligible_domains(scores: &Scores) -> Vec<DomainId> {
        DomainId::all()
            .filter(|d| scores.domains[d.index()].pair.is_some())
            .collect()
    }

    /// Builds the report for one approved scope.
    ///
    /// Uses the scoring engine's final two-decimal strings. Selecting rows
    /// never changes the domains used for the summary.
    pub fn build(scores: &Scores, scope: &ReportScope) -> Result<Self, ReportError> {
        if !Self::available(scores) {
            return Err(ReportError::NothingToReport);
        }
        let eligible = Self::eligible_domains(scores);
        let ordered = scope.domains.windows(2).all(|pair| pair[0] < pair[1]);
        if !ordered || scope.domains.iter().any(|d| !eligible.contains(d)) {
            return Err(ReportError::InvalidScope);
        }

        let shared = scores.profile.n;
        let felt = Card {
            label: "Felt emotional closeness".into(),
            value: scores.felt_closeness.pair.map(|f| f.display()),
            caption: match scores.felt_closeness.pair {
                Some(_) => "Three statements per person".into(),
                None => "No shared value in this session".into(),
            },
        };
        let profile = Card {
            label: "Shared profile".into(),
            value: scores.profile.pair.map(|f| f.display()),
            caption: match scores.profile.pair {
                Some(_) => format!("{shared} of 12 topics in common"),
                None => format!(
                    "{shared} of 12 topics in common. A shared profile needs {MIN_MATCHED}."
                ),
            },
        };

        let partner = scope.partner_averages.then(|| {
            let show = |value: Option<crate::Frac>| value.map_or_else(|| NOT_SHOWN.to_string(), |f| f.display());
            let [a, b] = &scores.individual;
            let coverage = if a.n == b.n { format!("{} each", a.n) } else { format!("{} and {}", a.n, b.n) };
            let note = match (scores.profile.difference_of_means, scores.profile.mean_domain_gap) {
                (Some(difference), Some(gap)) => format!(
                    "The matched averages differ by {} points. The average gap within topics is {} points. \
                     Differences in opposite directions can cancel out when we average across topics. \
                     An individual average needs {MIN_MATCHED} complete topics.",
                    difference.display(),
                    gap.display()
                ),
                _ => format!(
                    "Matched averages use only the topics you both completed and need {MIN_MATCHED} of them. \
                     An individual average needs {MIN_MATCHED} complete topics."
                ),
            };
            TableSection {
                heading: "Each person’s perspective".into(),
                columns: vec!["Average".into(), "A".into(), "B".into(), "Topics".into()],
                rows: vec![
                    vec!["Individual".into(), show(a.mean), show(b.mean), coverage],
                    vec!["Matched".into(), show(scores.profile.a), show(scores.profile.b), format!("{shared} shared")],
                ],
                note,
            }
        });

        let comparisons = (!scope.domains.is_empty()).then(|| {
            let rows = scope
                .domains
                .iter()
                .map(|d| {
                    let c = &scores.domains[d.index()];
                    let show = |value: Option<crate::Frac>| value.map_or_else(String::new, |f| f.display());
                    vec![DOMAINS[d.index()].name.to_string(), show(c.a), show(c.b), show(c.pair), show(c.gap)]
                })
                .collect::<Vec<_>>();
            let n = rows.len();
            TableSection {
                heading: format!(
                    "{} selected comparison{}",
                    count_word(n),
                    if n == 1 { "" } else { "s" }
                ),
                columns: vec!["Topic".into(), "A".into(), "B".into(), "Midpoint".into(), "Gap".into()],
                rows,
                note: "Both people and every shared topic have equal weight in the profile. Choosing topics \
                       to show here leaves that calculation unchanged. All numbers are rounded after calculation."
                    .into(),
            }
        });

        Ok(Self {
            kicker: format!("SDCI / {INSTRUMENT_VERSION}"),
            status: STATUS.into(),
            title: TITLE.into(),
            subtitle: SUBTITLE.into(),
            cards: [felt, profile],
            partner,
            comparisons,
            closing: CLOSING.into(),
            footer: FOOTER.into(),
        })
    }

    /// Every visible string in reading order. Used by output allowlist tests.
    pub fn all_text(&self) -> Vec<&str> {
        let mut out = vec![
            self.kicker.as_str(),
            &self.status,
            &self.title,
            &self.subtitle,
        ];
        for card in &self.cards {
            out.push(&card.label);
            out.push(card.value.as_deref().unwrap_or(NOT_SHOWN));
            out.push(&card.caption);
        }
        for section in [&self.partner, &self.comparisons].into_iter().flatten() {
            out.push(&section.heading);
            out.extend(section.columns.iter().map(String::as_str));
            out.extend(section.rows.iter().flatten().map(String::as_str));
            out.push(&section.note);
        }
        out.push(&self.closing);
        out.push(&self.footer);
        out
    }

    /// The words used for an unavailable figure.
    pub const fn not_shown() -> &'static str {
        NOT_SHOWN
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        rating::{AnswerFile, Answers, Row},
        score::score,
    };

    fn fixture(name: &str) -> Answers {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str::<AnswerFile>(&std::fs::read_to_string(path).unwrap())
            .unwrap()
            .into_answers()
    }

    fn fictional() -> Scores {
        score(
            &fixture("Fictional_A_v0.1.json"),
            &fixture("Fictional_B_v0.1.json"),
        )
    }

    fn ids(values: &[u8]) -> Vec<DomainId> {
        values.iter().map(|&v| DomainId::new(v).unwrap()).collect()
    }

    #[test]
    fn the_smallest_summary_has_two_figures_and_no_extras() {
        let report = ReportData::build(&fictional(), &ReportScope::default()).unwrap();
        assert_eq!(report.cards[0].value.as_deref(), Some("8.33"));
        assert_eq!(report.cards[1].value.as_deref(), Some("8.11"));
        assert_eq!(report.cards[1].caption, "12 of 12 topics in common");
        assert!(report.partner.is_none());
        assert!(report.comparisons.is_none());
        let text = report.all_text().join(" ");
        for individual in ["8.17", "8.06", "8.67", "8.00"] {
            assert!(!text.contains(individual), "summary leaked {individual}");
        }
    }

    #[test]
    fn the_fictional_report_matches_the_illustrated_example() {
        let scope = ReportScope {
            partner_averages: true,
            domains: ids(&[2, 12]),
        };
        let report = ReportData::build(&fictional(), &scope).unwrap();
        let partner = report.partner.as_ref().unwrap();
        assert_eq!(partner.rows[0], ["Individual", "8.17", "8.06", "12 each"]);
        assert_eq!(partner.rows[1], ["Matched", "8.17", "8.06", "12 shared"]);
        assert!(partner.note.contains("differ by 0.11 points"));
        assert!(partner.note.contains("is 0.83 points"));
        let comparisons = report.comparisons.as_ref().unwrap();
        assert_eq!(comparisons.heading, "Two selected comparisons");
        assert_eq!(
            comparisons.rows[0],
            ["Intellectual connection", "7.67", "9.00", "8.33", "1.33"]
        );
        assert_eq!(
            comparisons.rows[1],
            ["Sharing my inner life", "8.33", "6.67", "7.50", "1.67"]
        );
    }

    #[test]
    fn rows_must_be_ordered_unique_and_complete_for_both() {
        let scores = fictional();
        let reversed = ReportScope {
            partner_averages: false,
            domains: ids(&[12, 2]),
        };
        assert_eq!(
            ReportData::build(&scores, &reversed).unwrap_err(),
            ReportError::InvalidScope
        );
        let repeated = ReportScope {
            partner_averages: false,
            domains: ids(&[2, 2]),
        };
        assert_eq!(
            ReportData::build(&scores, &repeated).unwrap_err(),
            ReportError::InvalidScope
        );

        let a = fixture("Fictional_A_v0.1.json");
        let mut b = fixture("Fictional_B_v0.1.json");
        b.set_row(DomainId::new(5).unwrap(), Row::BLANK);
        let scores = score(&a, &b);
        let incomplete = ReportScope {
            partner_averages: false,
            domains: ids(&[5]),
        };
        assert_eq!(
            ReportData::build(&scores, &incomplete).unwrap_err(),
            ReportError::InvalidScope
        );
        assert!(!ReportData::eligible_domains(&scores).contains(&DomainId::new(5).unwrap()));
    }

    #[test]
    fn missing_felt_closeness_leaves_the_profile_and_the_reverse() {
        let a = fixture("Fictional_A_v0.1.json");
        let mut b = fixture("Fictional_B_v0.1.json");
        b.set_row(DomainId::FIRST, Row::BLANK);
        let report = ReportData::build(&score(&a, &b), &ReportScope::default()).unwrap();
        assert!(report.cards[0].value.is_none());
        assert_eq!(report.cards[1].caption, "11 of 12 topics in common");
        assert!(report.cards[1].value.is_some());

        // Eight shared domains including the first: felt closeness only.
        let mut b = fixture("Fictional_B_v0.1.json");
        for id in 2..=5 {
            b.set_row(DomainId::new(id).unwrap(), Row::BLANK);
        }
        let report = ReportData::build(&score(&a, &b), &ReportScope::default()).unwrap();
        assert_eq!(report.cards[0].value.as_deref(), Some("8.33"));
        assert!(report.cards[1].value.is_none());
        assert!(
            report.cards[1]
                .caption
                .starts_with("8 of 12 topics in common")
        );
    }

    #[test]
    fn no_midpoint_means_no_report() {
        let a = fixture("Fictional_A_v0.1.json");
        let scores = score(&a, &Answers::default());
        assert!(!ReportData::available(&scores));
        assert_eq!(
            ReportData::build(&scores, &ReportScope::default()).unwrap_err(),
            ReportError::NothingToReport
        );
    }

    #[test]
    fn the_report_never_carries_wishes_or_guesses() {
        let scope = ReportScope {
            partner_averages: true,
            domains: ids(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        };
        let report = ReportData::build(&fictional(), &scope).unwrap();
        let text = report.all_text().join(" ");
        // Auxiliary values of the fictional pair that appear nowhere else.
        for auxiliary in [
            "8.25", "8.75", "0.50", "8.92", "9.08", "9.67", "0.42", "9.58", "9.42",
        ] {
            assert!(
                !text.contains(auxiliary),
                "report leaked auxiliary value {auxiliary}"
            );
        }
        let json = serde_json::to_string(&report).unwrap();
        for field in ["ideal", "guess", "fit", "mae", "rating"] {
            assert!(!json.contains(field), "report JSON has a {field} field");
        }
    }
}
