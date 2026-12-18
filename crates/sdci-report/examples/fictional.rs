//! Writes sample reports for the fictional pair.
//!
//! ```text
//! cargo run -p sdci-report --example fictional -- <output directory>
//! ```
//!
//! The directory receives `summary.pdf` (the smallest summary), `full.pdf`
//! (partner averages and two comparison rows, US Letter) and
//! `all_rows_a4.pdf` (partner averages and all twelve rows, A4). The answers
//! come from the invented fixtures in `fixtures`. Keep real reports out
//! of the repository.

use std::{env, error::Error, fs, path::PathBuf};

use sdci_core::{
    AnswerFile, Answers, DomainId,
    report::{Paper, ReportData, ReportScope},
    score,
};

fn answers(name: &str) -> Result<Answers, Box<dyn Error>> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    Ok(serde_json::from_str::<AnswerFile>(&fs::read_to_string(path)?)?.into_answers())
}

fn main() -> Result<(), Box<dyn Error>> {
    let directory = PathBuf::from(
        env::args()
            .nth(1)
            .ok_or("usage: fictional <output directory>")?,
    );
    fs::create_dir_all(&directory)?;

    let scores = score(
        &answers("Fictional_A_v0.1.json")?,
        &answers("Fictional_B_v0.1.json")?,
    );
    let domains = |ids: &[u8]| {
        ids.iter()
            .filter_map(|&id| DomainId::new(id))
            .collect::<Vec<_>>()
    };
    let samples = [
        ("summary.pdf", ReportScope::default(), Paper::Letter),
        (
            "full.pdf",
            ReportScope {
                partner_averages: true,
                domains: domains(&[2, 12]),
            },
            Paper::Letter,
        ),
        (
            "all_rows_a4.pdf",
            ReportScope {
                partner_averages: true,
                domains: DomainId::all().collect(),
            },
            Paper::A4,
        ),
    ];

    for (name, scope, paper) in samples {
        let report =
            ReportData::build(&scores, &scope).map_err(|error| format!("{name}: {error:?}"))?;
        let bytes = sdci_report::render(&report, paper);
        let path = directory.join(name);
        fs::write(&path, &bytes)?;
        println!("{} ({} bytes)", path.display(), bytes.len());
    }
    Ok(())
}
