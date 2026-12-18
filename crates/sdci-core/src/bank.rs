//! The ordered item bank, generated at build time from `02_Forms/Item_Bank.json`.

/// Instrument identifier shared with the answer-file format.
pub const INSTRUMENT: &str = "SDCI-0.1";
/// Instrument version as printed in reports. Versioned apart from the app.
pub const INSTRUMENT_VERSION: &str = "0.1";

/// One topic of the instrument. Identifiers 1–12 are frozen for SDCI 0.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Domain {
    pub id: u8,
    pub name: &'static str,
    pub items: [&'static str; 3],
    pub note: &'static str,
    pub prompt: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/item_bank.rs"));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_is_twelve_ordered_domains() {
        assert_eq!(DOMAINS.len(), 12);
        for (index, domain) in DOMAINS.iter().enumerate() {
            assert_eq!(usize::from(domain.id), index + 1);
            assert!(domain.items.iter().all(|s| !s.is_empty()));
        }
        assert_eq!(DOMAINS[0].name, "Felt emotional closeness");
        assert_eq!(DOMAINS[2].name, "Emotional safety");
        assert_eq!(DOMAINS[11].name, "Sharing my inner life");
    }

    #[test]
    fn occasion_dependent_guidance_is_kept() {
        assert!(DOMAINS[6].note.contains("skip this whole section"));
        assert!(DOMAINS[10].note.contains("skip this whole section"));
    }
}
