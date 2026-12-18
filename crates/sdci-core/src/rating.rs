//! Checked ratings and the fixed answer matrix.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use crate::bank::INSTRUMENT;

/// Slots per domain, in order: `x1`, `x2`, `x3`, `ideal`, `guess_now`, `guess_ideal`.
pub const SLOTS: usize = 6;

/// A whole-number answer from 0 through 10.
///
/// The inner value is private. Every instance has passed the range check, both
/// when constructed and when deserialized. A skipped item is `None` in its slot
/// and is never turned into a zero.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rating(u8);

impl Rating {
    pub const MAX: u8 = 10;

    pub const fn new(value: u8) -> Option<Self> {
        if value <= Self::MAX {
            Some(Self(value))
        } else {
            None
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }
}

impl fmt::Debug for Rating {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Rating(_)")
    }
}

impl Serialize for Rating {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.0)
    }
}

impl<'de> Deserialize<'de> for Rating {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = u8::deserialize(deserializer)?;
        Rating::new(value)
            .ok_or_else(|| de::Error::custom("a rating is a whole number from 0 through 10"))
    }
}

/// One domain's six nullable ratings.
#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Row([Option<Rating>; SLOTS]);

impl Row {
    pub const BLANK: Row = Row([None; SLOTS]);

    pub const fn new(slots: [Option<Rating>; SLOTS]) -> Self {
        Self(slots)
    }

    /// Builds a row from plain numbers. Returns `None` if any value is out of range.
    pub fn from_values(values: [Option<u8>; SLOTS]) -> Option<Self> {
        let mut slots = [None; SLOTS];
        for (slot, value) in slots.iter_mut().zip(values) {
            *slot = match value {
                Some(v) => Some(Rating::new(v)?),
                None => None,
            };
        }
        Some(Self(slots))
    }

    pub const fn slots(&self) -> &[Option<Rating>; SLOTS] {
        &self.0
    }

    pub fn x1(&self) -> Option<u8> {
        self.0[0].map(Rating::get)
    }

    pub fn ideal(&self) -> Option<u8> {
        self.0[3].map(Rating::get)
    }

    pub fn guess_now(&self) -> Option<u8> {
        self.0[4].map(Rating::get)
    }

    pub fn guess_ideal(&self) -> Option<u8> {
        self.0[5].map(Rating::get)
    }

    /// Sum of the three experience ratings, 0–30, only when all three are present.
    pub fn domain_sum(&self) -> Option<u8> {
        match (self.0[0], self.0[1], self.0[2]) {
            (Some(a), Some(b), Some(c)) => Some(a.get() + b.get() + c.get()),
            _ => None,
        }
    }

    /// How many of the three experience ratings are present.
    pub fn experience_count(&self) -> usize {
        self.0[..3].iter().flatten().count()
    }

    pub fn is_blank(&self) -> bool {
        self.0.iter().all(Option::is_none)
    }
}

impl fmt::Debug for Row {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Row(..)")
    }
}

/// A domain identifier, 1 through 12, in instrument order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct DomainId(u8);

impl DomainId {
    pub const FIRST: DomainId = DomainId(1);
    pub const LAST: DomainId = DomainId(12);

    pub const fn new(id: u8) -> Option<Self> {
        if id >= 1 && id <= 12 {
            Some(Self(id))
        } else {
            None
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }

    pub const fn index(self) -> usize {
        (self.0 - 1) as usize
    }

    pub fn all() -> impl Iterator<Item = DomainId> {
        (1..=12).map(DomainId)
    }
}

/// One participant's twelve rows.
#[derive(Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Answers([Row; 12]);

impl Answers {
    pub const fn new(rows: [Row; 12]) -> Self {
        Self(rows)
    }

    pub fn row(&self, domain: DomainId) -> Row {
        self.0[domain.index()]
    }

    pub fn set_row(&mut self, domain: DomainId, row: Row) {
        self.0[domain.index()] = row;
    }

    pub fn rows(&self) -> &[Row; 12] {
        &self.0
    }

    /// Overwrites every slot with a blank.
    pub fn clear(&mut self) {
        self.0 = [Row::BLANK; 12];
    }
}

impl fmt::Debug for Answers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Answers(..)")
    }
}

/// The single-participant answer file of the browser prototype.
///
/// Desktop release 1 has no file exchange. This type exists so that tests and
/// development tools can load the fictional fixtures under the exact contract
/// in `fixtures/Answer_v0.1.schema.json`: the format marker, twelve rows
/// of six integer-or-null ratings and no other fields.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerFile {
    format: Format,
    ratings: Answers,
}

impl AnswerFile {
    pub fn into_answers(self) -> Answers {
        let Format = self.format;
        self.ratings
    }
}

struct Format;

impl<'de> Deserialize<'de> for Format {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let marker = String::deserialize(deserializer)?;
        if marker == INSTRUMENT {
            Ok(Format)
        } else {
            Err(de::Error::custom("unsupported answer format"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rating_enforces_the_range() {
        assert_eq!(Rating::new(0).map(Rating::get), Some(0));
        assert_eq!(Rating::new(10).map(Rating::get), Some(10));
        assert!(Rating::new(11).is_none());
        assert!(serde_json::from_str::<Rating>("11").is_err());
        assert!(serde_json::from_str::<Rating>("-1").is_err());
        assert!(serde_json::from_str::<Rating>("7.5").is_err());
        assert!(serde_json::from_str::<Rating>("\"7\"").is_err());
    }

    #[test]
    fn a_blank_is_never_a_zero() {
        let row: Row = serde_json::from_str("[0, null, 3, null, null, null]").unwrap();
        assert_eq!(row.x1(), Some(0));
        assert_eq!(row.domain_sum(), None);
        assert_eq!(row.experience_count(), 2);
        assert_eq!(
            serde_json::to_string(&row).unwrap(),
            "[0,null,3,null,null,null]"
        );
    }

    #[test]
    fn rows_have_exactly_six_slots() {
        assert!(serde_json::from_str::<Row>("[1,2,3,4,5]").is_err());
        assert!(serde_json::from_str::<Row>("[1,2,3,4,5,6,7]").is_err());
    }

    #[test]
    fn debug_output_is_redacted() {
        let row = Row::from_values([Some(9), Some(8), Some(9), None, None, None]).unwrap();
        assert_eq!(format!("{row:?}"), "Row(..)");
        assert_eq!(format!("{:?}", Rating::new(9).unwrap()), "Rating(_)");
        assert_eq!(format!("{:?}", Answers::default()), "Answers(..)");
    }

    #[test]
    fn answer_file_contract_is_strict() {
        let rows = ["[1,2,3,null,null,null]"; 12].join(",");
        let good = format!("{{\"format\":\"SDCI-0.1\",\"ratings\":[{rows}]}}");
        assert!(serde_json::from_str::<AnswerFile>(&good).is_ok());

        let wrong_format = good.replace("SDCI-0.1", "SDCI-0.2");
        assert!(serde_json::from_str::<AnswerFile>(&wrong_format).is_err());

        let extra = good.replacen('{', "{\"name\":\"x\",", 1);
        assert!(serde_json::from_str::<AnswerFile>(&extra).is_err());

        let duplicate = good.replacen('{', "{\"format\":\"SDCI-0.1\",", 1);
        assert!(serde_json::from_str::<AnswerFile>(&duplicate).is_err());

        let eleven = ["[1,2,3,null,null,null]"; 11].join(",");
        let short = format!("{{\"format\":\"SDCI-0.1\",\"ratings\":[{eleven}]}}");
        assert!(serde_json::from_str::<AnswerFile>(&short).is_err());
    }
}
