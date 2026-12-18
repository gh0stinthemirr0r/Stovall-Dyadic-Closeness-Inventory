//! Exact SDCI 0.1 scoring. A line-for-line port of `04_Analysis/sdci.py`.
//!
//! A completed domain is its integer sum, 0–30. Every output is a signed
//! integer numerator over a positive denominator until it is rendered. No
//! penalty, diagnostic tier or percentile enters any calculation.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{
    frac::Frac,
    rating::{Answers, DomainId},
};

pub const DOMAIN_COUNT: usize = 12;
/// Minimum number of complete domains, or of matched pairs, before an overall
/// value is reported. A provisional design decision of the instrument.
pub const MIN_MATCHED: usize = 9;

/// Response order only. No association with gender, rank or temperament.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Partner {
    A,
    B,
}

impl Partner {
    pub const fn other(self) -> Partner {
        match self {
            Partner::A => Partner::B,
            Partner::B => Partner::A,
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Partner::A => 0,
            Partner::B => 1,
        }
    }
}

/// Two values on one measure, with a midpoint and absolute gap when both exist.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Comparison {
    pub a: Option<Frac>,
    pub b: Option<Frac>,
    pub pair: Option<Frac>,
    pub gap: Option<Frac>,
}

/// One person's own average. Independent of the other person's omissions.
#[derive(Clone, PartialEq, Eq)]
pub struct Individual {
    pub n: usize,
    pub domains: Vec<u8>,
    pub mean: Option<Frac>,
}

/// The matched profile on the domains both people completed.
#[derive(Clone, PartialEq, Eq)]
pub struct Profile {
    pub n: usize,
    pub shared_domains: Vec<u8>,
    pub a: Option<Frac>,
    pub b: Option<Frac>,
    pub pair: Option<Frac>,
    pub difference_of_means: Option<Frac>,
    pub mean_domain_gap: Option<Frac>,
}

/// A person's experience against their own wish, on first statements.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Own {
    pub n: usize,
    pub actual: Option<Frac>,
    pub ideal: Option<Frac>,
    /// Desired minus experienced.
    pub signed: Option<Frac>,
    pub mismatch: Option<Frac>,
    pub fit: Option<Frac>,
}

/// A person's guesses against the other person's own reports.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Prediction {
    pub n: usize,
    pub mae: Option<Frac>,
    pub ten_minus_mae: Option<Frac>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Auxiliary {
    pub own: Own,
    pub predict_now: Prediction,
    pub predict_ideal: Prediction,
}

/// The full calculated result for one pair.
#[derive(Clone, PartialEq, Eq)]
pub struct Scores {
    pub felt_closeness: Comparison,
    pub individual: [Individual; 2],
    pub profile: Profile,
    pub domains: [Comparison; DOMAIN_COUNT],
    pub auxiliary: [Auxiliary; 2],
}

macro_rules! redacted_debug {
    ($($name:ident),+) => {$(
        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(concat!(stringify!($name), "(..)"))
            }
        }
    )+};
}
redacted_debug!(
    Comparison, Individual, Profile, Own, Prediction, Auxiliary, Scores
);

fn compare(a: Option<u8>, b: Option<u8>) -> Comparison {
    let mean = |sum: u8| Frac::new(i64::from(sum), 3);
    let (pair, gap) = match (a, b) {
        (Some(x), Some(y)) => {
            let (x, y) = (i64::from(x), i64::from(y));
            (Some(Frac::new(x + y, 6)), Some(Frac::new((x - y).abs(), 3)))
        }
        _ => (None, None),
    };
    Comparison {
        a: a.map(mean),
        b: b.map(mean),
        pair,
        gap,
    }
}

fn sums(answers: &Answers) -> [Option<u8>; DOMAIN_COUNT] {
    let mut out = [None; DOMAIN_COUNT];
    for (slot, row) in out.iter_mut().zip(answers.rows()) {
        *slot = row.domain_sum();
    }
    out
}

fn individual(sums: &[Option<u8>; DOMAIN_COUNT]) -> Individual {
    let domains: Vec<u8> = DomainId::all()
        .filter(|d| sums[d.index()].is_some())
        .map(DomainId::get)
        .collect();
    let n = domains.len();
    let total: i64 = sums.iter().flatten().map(|&s| i64::from(s)).sum();
    let mean = (n >= MIN_MATCHED).then(|| Frac::new(total, 3 * n as i64));
    Individual { n, domains, mean }
}

/// One person's own summary, for the private review. Uses only their answers.
pub fn personal(answers: &Answers) -> Individual {
    individual(&sums(answers))
}

/// Matched `(left, right)` pairs across the twelve first-statement slots.
fn matched(
    left: impl Fn(DomainId) -> Option<u8>,
    right: impl Fn(DomainId) -> Option<u8>,
) -> Vec<(i64, i64)> {
    DomainId::all()
        .filter_map(|d| Some((i64::from(left(d)?), i64::from(right(d)?))))
        .collect()
}

fn prediction(pairs: &[(i64, i64)]) -> Prediction {
    let n = pairs.len();
    if n < MIN_MATCHED {
        return Prediction {
            n,
            mae: None,
            ten_minus_mae: None,
        };
    }
    let count = n as i64;
    let error: i64 = pairs.iter().map(|(x, y)| (x - y).abs()).sum();
    Prediction {
        n,
        mae: Some(Frac::new(error, count)),
        ten_minus_mae: Some(Frac::new(10 * count - error, count)),
    }
}

fn auxiliary(me: &Answers, other: &Answers) -> Auxiliary {
    let own_pairs = matched(|d| me.row(d).x1(), |d| me.row(d).ideal());
    let n = own_pairs.len();
    let own = if n >= MIN_MATCHED {
        let count = n as i64;
        let actual: i64 = own_pairs.iter().map(|p| p.0).sum();
        let ideal: i64 = own_pairs.iter().map(|p| p.1).sum();
        let mismatch: i64 = own_pairs.iter().map(|(x, y)| (x - y).abs()).sum();
        Own {
            n,
            actual: Some(Frac::new(actual, count)),
            ideal: Some(Frac::new(ideal, count)),
            signed: Some(Frac::new(ideal - actual, count)),
            mismatch: Some(Frac::new(mismatch, count)),
            fit: Some(Frac::new(10 * count - mismatch, count)),
        }
    } else {
        Own {
            n,
            actual: None,
            ideal: None,
            signed: None,
            mismatch: None,
            fit: None,
        }
    };
    Auxiliary {
        own,
        predict_now: prediction(&matched(|d| me.row(d).guess_now(), |d| other.row(d).x1())),
        predict_ideal: prediction(&matched(
            |d| me.row(d).guess_ideal(),
            |d| other.row(d).ideal(),
        )),
    }
}

/// Scores a pair. Exact rational values are kept through the final operation.
pub fn score(a: &Answers, b: &Answers) -> Scores {
    let (sums_a, sums_b) = (sums(a), sums(b));
    let mut domains = [Comparison::default(); DOMAIN_COUNT];
    for (index, slot) in domains.iter_mut().enumerate() {
        *slot = compare(sums_a[index], sums_b[index]);
    }

    let shared: Vec<DomainId> = DomainId::all()
        .filter(|d| sums_a[d.index()].is_some() && sums_b[d.index()].is_some())
        .collect();
    let n = shared.len();
    let mut profile = Profile {
        n,
        shared_domains: shared.iter().map(|d| d.get()).collect(),
        a: None,
        b: None,
        pair: None,
        difference_of_means: None,
        mean_domain_gap: None,
    };
    if n >= MIN_MATCHED {
        let count = n as i64;
        let pick = |sums: &[Option<u8>; DOMAIN_COUNT], d: &DomainId| {
            i64::from(sums[d.index()].unwrap_or(0))
        };
        let total_a: i64 = shared.iter().map(|d| pick(&sums_a, d)).sum();
        let total_b: i64 = shared.iter().map(|d| pick(&sums_b, d)).sum();
        let gaps: i64 = shared
            .iter()
            .map(|d| (pick(&sums_a, d) - pick(&sums_b, d)).abs())
            .sum();
        profile.a = Some(Frac::new(total_a, 3 * count));
        profile.b = Some(Frac::new(total_b, 3 * count));
        profile.pair = Some(Frac::new(total_a + total_b, 6 * count));
        profile.difference_of_means = Some(Frac::new((total_a - total_b).abs(), 3 * count));
        profile.mean_domain_gap = Some(Frac::new(gaps, 3 * count));
    }

    Scores {
        felt_closeness: domains[0],
        individual: [individual(&sums_a), individual(&sums_b)],
        profile,
        domains,
        auxiliary: [auxiliary(a, b), auxiliary(b, a)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rating::{AnswerFile, Row};

    fn fixture(name: &str) -> Answers {
        let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        let raw = std::fs::read_to_string(path).expect("fictional fixture");
        serde_json::from_str::<AnswerFile>(&raw)
            .expect("valid answer file")
            .into_answers()
    }

    fn fictional() -> (Answers, Answers) {
        (
            fixture("Fictional_A_v0.1.json"),
            fixture("Fictional_B_v0.1.json"),
        )
    }

    fn show(value: Option<Frac>) -> Option<String> {
        value.map(|f| f.display())
    }

    fn without_third_rating(mut answers: Answers, domains: &[u8]) -> Answers {
        for &id in domains {
            let domain = DomainId::new(id).unwrap();
            let mut slots = *answers.row(domain).slots();
            slots[2] = None;
            answers.set_row(domain, Row::new(slots));
        }
        answers
    }

    #[test]
    fn the_fictional_pair_gives_the_published_numbers() {
        let (a, b) = fictional();
        let s = score(&a, &b);
        assert_eq!(show(s.individual[0].mean).as_deref(), Some("8.17"));
        assert_eq!(show(s.individual[1].mean).as_deref(), Some("8.06"));
        assert_eq!(show(s.profile.pair).as_deref(), Some("8.11"));
        assert_eq!(show(s.felt_closeness.a).as_deref(), Some("8.67"));
        assert_eq!(show(s.felt_closeness.b).as_deref(), Some("8.00"));
        assert_eq!(show(s.felt_closeness.pair).as_deref(), Some("8.33"));
        assert_eq!(show(s.profile.difference_of_means).as_deref(), Some("0.11"));
        assert_eq!(show(s.profile.mean_domain_gap).as_deref(), Some("0.83"));
        assert_eq!(s.profile.pair.unwrap().exact(), "73/9"); // 584/72 before rounding
    }

    #[test]
    fn nine_shared_domains_keep_the_profile_and_a_keeps_their_average() {
        let (a, b) = fictional();
        let b = without_third_rating(b, &[1, 2, 3]);
        let s = score(&a, &b);
        assert_eq!(show(s.individual[0].mean).as_deref(), Some("8.17"));
        assert_eq!(show(s.felt_closeness.a).as_deref(), Some("8.67"));
        assert!(s.felt_closeness.b.is_none());
        assert!(s.felt_closeness.pair.is_none());
        assert!(s.felt_closeness.gap.is_none());
        assert_eq!(s.profile.n, 9);
        assert_eq!(s.profile.shared_domains, vec![4, 5, 6, 7, 8, 9, 10, 11, 12]);
        assert!(s.profile.pair.is_some());
    }

    #[test]
    fn eight_shared_domains_withhold_the_profile_only() {
        let (a, b) = fictional();
        let b = without_third_rating(b, &[1, 2, 3, 4]);
        let s = score(&a, &b);
        assert_eq!(show(s.individual[0].mean).as_deref(), Some("8.17"));
        assert_eq!(s.profile.n, 8);
        assert!(s.profile.a.is_none());
        assert!(s.profile.b.is_none());
        assert!(s.profile.pair.is_none());
        assert!(s.profile.difference_of_means.is_none());
        assert!(s.profile.mean_domain_gap.is_none());
        assert_eq!(s.individual[1].n, 8);
        assert!(s.individual[1].mean.is_none());
        // Domain-level comparisons that exist are still reported.
        assert_eq!(show(s.domains[4].pair).as_deref(), Some("8.33"));
    }

    #[test]
    fn prediction_coverage_is_independent_of_experience_coverage() {
        let (a, b) = fictional();
        // Removing second and third items has no bearing on first-statement comparisons.
        let mut thin = a.clone();
        for domain in DomainId::all() {
            let mut slots = *thin.row(domain).slots();
            slots[1] = None;
            slots[2] = None;
            thin.set_row(domain, Row::new(slots));
        }
        let s = score(&thin, &b);
        assert_eq!(s.individual[0].n, 0);
        assert!(s.individual[0].mean.is_none());
        assert_eq!(s.auxiliary[0].own.n, 12);
        assert_eq!(show(s.auxiliary[0].own.signed).as_deref(), Some("0.50"));
        assert_eq!(
            show(s.auxiliary[0].predict_now.mae).as_deref(),
            Some("0.92")
        );

        // Each of the six sets has its own minimum of nine.
        let mut gaps = a.clone();
        for id in 1..=4 {
            let domain = DomainId::new(id).unwrap();
            let mut slots = *gaps.row(domain).slots();
            slots[4] = None; // guess_now
            gaps.set_row(domain, Row::new(slots));
        }
        let s = score(&gaps, &b);
        assert_eq!(s.auxiliary[0].predict_now.n, 8);
        assert!(s.auxiliary[0].predict_now.mae.is_none());
        assert_eq!(s.auxiliary[0].predict_ideal.n, 12);
        assert!(s.auxiliary[0].predict_ideal.mae.is_some());
        assert_eq!(s.auxiliary[1].predict_now.n, 12);
    }

    #[test]
    fn all_blank_yields_counts_and_no_values() {
        let s = score(&Answers::default(), &Answers::default());
        assert_eq!(s.individual[0].n, 0);
        assert_eq!(s.profile.n, 0);
        assert!(
            s.domains
                .iter()
                .all(|d| d.a.is_none() && d.b.is_none() && d.pair.is_none())
        );
        assert_eq!(s.auxiliary[0].own.n, 0);
    }

    #[test]
    fn swapping_roles_keeps_the_pair_values() {
        let (a, b) = fictional();
        let (ab, ba) = (score(&a, &b), score(&b, &a));
        assert_eq!(ab.profile.pair, ba.profile.pair);
        assert_eq!(ab.profile.mean_domain_gap, ba.profile.mean_domain_gap);
        assert_eq!(ab.profile.a, ba.profile.b);
        assert_eq!(ab.auxiliary[0], ba.auxiliary[1]);
    }

    #[test]
    fn personal_matches_the_pair_calculation() {
        let (a, b) = fictional();
        assert!(personal(&a) == score(&a, &b).individual[0]);
        assert!(personal(&b) == score(&a, &b).individual[1]);
        // The other person's omissions cannot change it.
        assert!(personal(&a) == score(&a, &Answers::default()).individual[0]);
    }

    #[test]
    fn matches_the_expected_results_file() {
        let (a, b) = fictional();
        let s = score(&a, &b);
        let path = format!(
            "{}/../../04_Analysis/Example_results.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let expected: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();

        for (index, domain) in s.domains.iter().enumerate() {
            let row = &expected["domains"][(index + 1).to_string()];
            assert_eq!(show(domain.a).as_deref(), row["A"].as_str());
            assert_eq!(show(domain.b).as_deref(), row["B"].as_str());
            assert_eq!(show(domain.pair).as_deref(), row["pair"].as_str());
            assert_eq!(show(domain.gap).as_deref(), row["absolute_gap"].as_str());
        }
        for (partner, key) in [(0, "A"), (1, "B")] {
            let aux = &expected["auxiliary"][key];
            let got = &s.auxiliary[partner];
            assert_eq!(got.own.n as u64, aux["own"]["n"].as_u64().unwrap());
            assert_eq!(
                show(got.own.actual).as_deref(),
                aux["own"]["actual_x1"].as_str()
            );
            assert_eq!(show(got.own.ideal).as_deref(), aux["own"]["ideal"].as_str());
            assert_eq!(
                show(got.own.signed).as_deref(),
                aux["own"]["signed_ideal_minus_actual"].as_str()
            );
            assert_eq!(
                show(got.own.mismatch).as_deref(),
                aux["own"]["mean_absolute_mismatch"].as_str()
            );
            assert_eq!(show(got.own.fit).as_deref(), aux["own"]["fit"].as_str());
            assert_eq!(
                show(got.predict_now.mae).as_deref(),
                aux["predict_now"]["mae"].as_str()
            );
            assert_eq!(
                show(got.predict_now.ten_minus_mae).as_deref(),
                aux["predict_now"]["ten_minus_mae"].as_str()
            );
            assert_eq!(
                show(got.predict_ideal.mae).as_deref(),
                aux["predict_ideal"]["mae"].as_str()
            );
            assert_eq!(
                show(got.predict_ideal.ten_minus_mae).as_deref(),
                aux["predict_ideal"]["ten_minus_mae"].as_str()
            );
        }
        assert_eq!(
            show(s.profile.a).as_deref(),
            expected["profile"]["A"].as_str()
        );
        assert_eq!(
            show(s.profile.b).as_deref(),
            expected["profile"]["B"].as_str()
        );
        assert_eq!(
            show(s.profile.pair).as_deref(),
            expected["profile"]["pair"].as_str()
        );
    }
}
