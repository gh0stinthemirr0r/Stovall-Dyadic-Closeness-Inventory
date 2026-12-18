//! The optional SDCI summary as a PDF.
//!
//! [`render`] turns one approved [`ReportData`] into the bytes of a one- or
//! two-page PDF. It is a pure function: it reads no file, clock, random source
//! or environment, so the same report and paper size always give the same
//! bytes, on the desktop and in WebAssembly alike.
//!
//! What the file contains:
//!
//! - Exactly the strings of the report, and a page number such as `01 / 01`.
//!   The status line is drawn in capitals. Nothing else is changed.
//! - No date, author, producer, path or other identifying metadata. The title
//!   is the report's title and the language is `en-US`. The trailer's file
//!   identifier is a checksum of the document's own bytes.
//! - Embedded fonts (Lora and DM Sans, SIL Open Font License, see `fonts/`)
//!   reduced to the glyphs in use, with character maps, so the text can be
//!   selected, searched and extracted.
//! - Tags for assistive technology: a heading order, paragraphs, and tables
//!   with column and row headers. Rules, backgrounds, the running header of
//!   later pages and the footer are marked as artifacts. This has not been
//!   checked against PDF/UA and makes no conformance claim.
//!
//! Layout: US Letter or A4 portrait with 18 mm margins. The header, title and
//! the two summary figures stay on page one. An optional section that does not
//! fit below them, together with the closing paragraph, moves whole to the
//! next page. A table row is never split.

#![forbid(unsafe_code)]

mod fonts;
mod layout;
mod pdf;

use sdci_core::report::{Paper, ReportData};

/// Renders the report as a PDF and returns the file's bytes.
///
/// A character the embedded fonts cannot show is drawn as the font's "missing
/// character" box and extracts as U+FFFD. The function does not fail and does
/// not panic on any report.
pub fn render(report: &ReportData, paper: Paper) -> Vec<u8> {
    let fonts = fonts::Fonts::load();
    let layout = layout::lay_out(report, paper, &fonts);
    pdf::write(&layout, &fonts, &report.title)
}

/// Every piece of text [`render`] draws, grouped by page, in drawing order.
///
/// Each entry is one block (a paragraph, heading, table cell or footer item)
/// exactly as its glyphs spell it, with wrapped lines joined by single spaces.
/// The status therefore appears in capitals, and the last entry of each page
/// is its page number. This is the hook for output allowlist tests and is not
/// part of the stable API.
#[doc(hidden)]
pub fn drawn_text(report: &ReportData, paper: Paper) -> Vec<Vec<String>> {
    let fonts = fonts::Fonts::load();
    let layout = layout::lay_out(report, paper, &fonts);
    let page_text = |page: &layout::Page| {
        let blocks = page.items.iter().filter_map(|item| match item {
            layout::Item::Text(block) => Some(block),
            _ => None,
        });
        let joined = blocks.map(|block| {
            let lines: Vec<&str> = block.lines.iter().map(|line| line.text.as_str()).collect();
            lines.join(" ")
        });
        joined.collect()
    };
    layout.pages.iter().map(page_text).collect()
}

#[cfg(test)]
mod tests;
