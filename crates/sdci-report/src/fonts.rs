//! The embedded typefaces: measuring text and preparing font programs.
//!
//! Three OFL-licensed faces are compiled into the crate from `fonts/`: Lora
//! Regular for the title, headings and figures, and DM Sans Regular and Bold
//! for everything else. `fonts/convert_woff.py` documents where they come
//! from. Nothing is read from the system at run time.
//!
//! A character that a face cannot show is replaced before layout by U+FFFD,
//! which is drawn with the face's own "missing glyph" box. Measuring, drawing
//! and text extraction therefore always agree.

use std::collections::BTreeSet;

use ttf_parser::{Face, Tag};

/// A typeface role in the report.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum FontId {
    /// Lora Regular.
    Serif,
    /// DM Sans Regular.
    Sans,
    /// DM Sans Bold.
    SansBold,
}

impl FontId {
    pub(crate) const ALL: [Self; 3] = [Self::Serif, Self::Sans, Self::SansBold];

    pub(crate) const fn index(self) -> usize {
        self as usize
    }

    /// The PostScript name recorded in the PDF font dictionaries.
    pub(crate) const fn postscript_name(self) -> &'static str {
        match self {
            Self::Serif => "Lora-Regular",
            Self::Sans => "DMSans-Regular",
            Self::SansBold => "DMSans-Bold",
        }
    }

    /// The name of the font in each page's resource dictionary.
    pub(crate) const fn resource_name(self) -> &'static [u8] {
        match self {
            Self::Serif => b"F1",
            Self::Sans => b"F2",
            Self::SansBold => b"F3",
        }
    }

    pub(crate) const fn is_serif(self) -> bool {
        matches!(self, Self::Serif)
    }

    const fn data(self) -> &'static [u8] {
        match self {
            Self::Serif => include_bytes!("../fonts/Lora-Regular.ttf"),
            Self::Sans => include_bytes!("../fonts/DMSans-Regular.ttf"),
            Self::SansBold => include_bytes!("../fonts/DMSans-Bold.ttf"),
        }
    }
}

/// Font-wide measurements in thousandths of an em, as PDF descriptors want.
pub(crate) struct Metrics {
    pub ascent: f32,
    pub descent: f32,
    pub cap_height: f32,
    pub bbox: [f32; 4],
    pub stem_v: f32,
}

/// Stands in for any character a face cannot show.
pub(crate) const REPLACEMENT: char = '\u{FFFD}';

/// One parsed typeface.
pub(crate) struct Font {
    id: FontId,
    face: Face<'static>,
    units_per_em: f32,
}

impl Font {
    fn load(id: FontId) -> Self {
        // The bytes are compiled in and covered by `every_embedded_font_parses`,
        // so this cannot fail for any report.
        let face = Face::parse(id.data(), 0).expect("embedded font is a valid TrueType file");
        let units_per_em = f32::from(face.units_per_em().max(1));
        Self {
            id,
            face,
            units_per_em,
        }
    }

    pub(crate) const fn id(&self) -> FontId {
        self.id
    }

    /// The glyph for a character. Anything the face lacks, [`REPLACEMENT`]
    /// included, gets glyph 0: the box a font draws for a missing character.
    pub(crate) fn glyph(&self, c: char) -> u16 {
        self.face.glyph_index(c).map_or(0, |glyph| glyph.0)
    }

    /// The advance of one glyph in thousandths of an em.
    pub(crate) fn glyph_width(&self, glyph: u16) -> f32 {
        let units = self
            .face
            .glyph_hor_advance(ttf_parser::GlyphId(glyph))
            .unwrap_or(0);
        f32::from(units) * 1000.0 / self.units_per_em
    }

    /// The width of one line in points. `tracking` is added between glyphs.
    pub(crate) fn width(&self, text: &str, size: f32, tracking: f32) -> f32 {
        let mut thousandths = 0.0;
        let mut gaps = 0.0;
        for (index, c) in text.chars().enumerate() {
            thousandths += self.glyph_width(self.glyph(c));
            if index > 0 {
                gaps += tracking;
            }
        }
        thousandths * size / 1000.0 + gaps
    }

    /// Text as it will be drawn: runs of whitespace become single spaces, the
    /// ends are trimmed, and a character the face cannot show becomes
    /// [`REPLACEMENT`].
    pub(crate) fn clean(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for word in text.split(|c: char| c.is_whitespace() && c != '\u{A0}') {
            if word.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push(' ');
            }
            out.extend(word.chars().map(|c| {
                let shown = !c.is_control() && self.glyph(c) != 0;
                if shown { c } else { REPLACEMENT }
            }));
        }
        out
    }

    /// Breaks text into lines no wider than `max_width`, measuring real glyph
    /// advances. A single word wider than the line is split between characters.
    pub(crate) fn wrap(&self, text: &str, size: f32, tracking: f32, max_width: f32) -> Vec<String> {
        let fits = |line: &str| self.width(line, size, tracking) <= max_width;
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in self.clean(text).split(' ') {
            let start = line.len();
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
            if fits(&line) {
                continue;
            }
            line.truncate(start);
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                line.push(c);
                if !fits(&line) && line.chars().nth(1).is_some() {
                    line.pop();
                    lines.push(std::mem::replace(&mut line, c.to_string()));
                }
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }

    pub(crate) fn metrics(&self) -> Metrics {
        let scale = 1000.0 / self.units_per_em;
        let bbox = self.face.global_bounding_box();
        let ascent = f32::from(self.face.ascender()) * scale;
        let weight = f32::from(self.face.weight().to_number());
        Metrics {
            ascent,
            descent: f32::from(self.face.descender()) * scale,
            cap_height: self
                .face
                .capital_height()
                .map_or(ascent, |h| f32::from(h) * scale),
            bbox: [bbox.x_min, bbox.y_min, bbox.x_max, bbox.y_max].map(|v| f32::from(v) * scale),
            // TrueType has no stem width. This is the usual estimate from weight.
            stem_v: 50.0 + (weight / 65.0) * (weight / 65.0),
        }
    }

    /// The font program to embed: only the tables a viewer needs to draw
    /// TrueType outlines, and only the outlines of the glyphs in `used`.
    ///
    /// Glyph numbers and advances are unchanged, so the layout measured on the
    /// full face stays valid. Naming, copyright and layout tables are left out.
    /// If the face has an unexpected shape, the whole file is embedded instead.
    pub(crate) fn program(&self, used: &BTreeSet<u16>) -> Vec<u8> {
        subset(&self.face, used).unwrap_or_else(|| self.id.data().to_vec())
    }
}

/// The parsed faces, one per [`FontId`].
pub(crate) struct Fonts([Font; 3]);

impl Fonts {
    pub(crate) fn load() -> Self {
        Self(FontId::ALL.map(Font::load))
    }

    pub(crate) fn get(&self, id: FontId) -> &Font {
        &self.0[id.index()]
    }
}

fn be16(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

fn be32(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

/// The sfnt checksum: the wrapping sum of big-endian 32-bit words.
fn checksum(data: &[u8]) -> u32 {
    data.chunks(4).fold(0, |sum, chunk| {
        let mut word = [0; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

/// The glyph numbers a composite glyph is assembled from.
fn components(glyph: &[u8]) -> Vec<u16> {
    let mut out = Vec::new();
    // A negative contour count marks a composite. Its parts start at byte 10.
    if be16(glyph, 0).is_none_or(|contours| contours < 0x8000) {
        return out;
    }
    let mut at = 10;
    while let (Some(flags), Some(id)) = (be16(glyph, at), be16(glyph, at + 2)) {
        out.push(id);
        // Arguments are two words or two bytes, then an optional transform.
        at += if flags & 0x0001 != 0 { 8 } else { 6 };
        at += match flags {
            f if f & 0x0008 != 0 => 2,
            f if f & 0x0040 != 0 => 4,
            f if f & 0x0080 != 0 => 8,
            _ => 0,
        };
        if flags & 0x0020 == 0 {
            break;
        }
    }
    out
}

/// Rebuilds a TrueType file around the outlines of the glyphs in `used`.
fn subset(face: &Face<'_>, used: &BTreeSet<u16>) -> Option<Vec<u8>> {
    let raw = face.raw_face();
    let table = |tag: &[u8; 4]| raw.table(Tag::from_bytes(tag));
    let (head, maxp, loca, glyf) = (
        table(b"head")?,
        table(b"maxp")?,
        table(b"loca")?,
        table(b"glyf")?,
    );
    if head.len() < 54 {
        return None;
    }

    // Where each glyph's outline sits in `glyf`.
    let long_offsets = be16(head, 50)? != 0;
    let offset = |index: usize| {
        if long_offsets {
            usize::try_from(be32(loca, index.checked_mul(4)?)?).ok()
        } else {
            Some(usize::from(be16(loca, index.checked_mul(2)?)?) * 2)
        }
    };
    let outlines = (0..usize::from(be16(maxp, 4)?))
        .map(|glyph| glyf.get(offset(glyph)?..offset(glyph + 1)?))
        .collect::<Option<Vec<&[u8]>>>()?;

    // Keep the glyphs in use, the "missing" glyph and the parts of composites.
    let mut kept = vec![false; outlines.len()];
    let mut queue: Vec<u16> = used.iter().copied().chain([0]).collect();
    while let Some(glyph) = queue.pop() {
        let index = usize::from(glyph);
        if let (Some(slot), Some(outline)) = (kept.get_mut(index), outlines.get(index))
            && !*slot
        {
            *slot = true;
            queue.extend(components(outline));
        }
    }

    let mut new_glyf = Vec::new();
    let mut new_loca = Vec::with_capacity(4 * (outlines.len() + 1));
    for (outline, keep) in outlines.iter().zip(&kept) {
        new_loca.extend(u32::try_from(new_glyf.len()).ok()?.to_be_bytes());
        if *keep {
            new_glyf.extend_from_slice(outline);
            new_glyf.resize(new_glyf.len().next_multiple_of(4), 0);
        }
    }
    new_loca.extend(u32::try_from(new_glyf.len()).ok()?.to_be_bytes());

    // Long `loca` offsets, and a whole-file checksum to be filled in below.
    let mut new_head = head.to_vec();
    new_head.get_mut(8..12)?.fill(0);
    new_head
        .get_mut(50..52)?
        .copy_from_slice(&1u16.to_be_bytes());

    // The tables a PDF viewer reads from a TrueType program behind a composite
    // font (ISO 32000-1, 9.9), in tag order as the file format asks.
    let mut tables: Vec<(&[u8; 4], &[u8])> = Vec::new();
    for tag in [b"cvt ", b"fpgm"] {
        tables.extend(table(tag).map(|data| (tag, data)));
    }
    tables.push((b"glyf", &new_glyf));
    tables.push((b"head", &new_head));
    tables.push((b"hhea", table(b"hhea")?));
    tables.push((b"hmtx", table(b"hmtx")?));
    tables.push((b"loca", &new_loca));
    tables.push((b"maxp", maxp));
    tables.extend(table(b"prep").map(|data| (b"prep", data)));

    let count = u16::try_from(tables.len()).ok()?;
    let entry_selector = u16::try_from(count.checked_ilog2()?).ok()?;
    let search_range = 16u16 << entry_selector;
    let mut out = Vec::new();
    out.extend(0x0001_0000u32.to_be_bytes());
    for field in [
        count,
        search_range,
        entry_selector,
        16 * count - search_range,
    ] {
        out.extend(field.to_be_bytes());
    }
    let mut at = 12 + 16 * tables.len();
    let mut head_at = 0;
    for (tag, data) in &tables {
        if *tag == b"head" {
            head_at = at;
        }
        out.extend(*tag);
        out.extend(checksum(data).to_be_bytes());
        out.extend(u32::try_from(at).ok()?.to_be_bytes());
        out.extend(u32::try_from(data.len()).ok()?.to_be_bytes());
        at += data.len().next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend_from_slice(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let adjustment = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
    out.get_mut(head_at + 8..head_at + 12)?
        .copy_from_slice(&adjustment.to_be_bytes());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_font_parses() {
        let fonts = Fonts::load();
        for id in FontId::ALL {
            let font = fonts.get(id);
            assert_eq!(font.id(), id);
            assert_eq!(font.units_per_em, 1000.0);
            // Everything the fixed report wording needs, including U+2019.
            for c in ('!'..='~').chain(['\u{2019}', ' ']) {
                assert_ne!(font.glyph(c), 0, "{} lacks {c:?}", id.postscript_name());
            }
            assert!(font.glyph_width(font.glyph('8')) > 0.0);
        }
    }

    #[test]
    fn unsupported_characters_become_a_visible_replacement() {
        let fonts = Fonts::load();
        for id in FontId::ALL {
            let font = fonts.get(id);
            // U+FFFF is a trap: the fonts' character maps end on it.
            let cleaned = font.clean("  a\u{4E2D}b\u{1F600}\u{7}\u{FFFF}\n\tc  ");
            assert_eq!(cleaned, "a\u{FFFD}b\u{FFFD}\u{FFFD}\u{FFFD} c");
            assert_eq!(font.clean(&cleaned), cleaned);

            // The replacement is drawn with the font's "missing glyph" box,
            // which has a real outline and a real width in all three faces.
            assert_eq!(font.glyph(REPLACEMENT), 0);
            assert!(
                font.face
                    .glyph_bounding_box(ttf_parser::GlyphId(0))
                    .is_some()
            );
            assert!(font.width("\u{FFFD}", 10.0, 0.0) > 4.0);
        }
    }

    #[test]
    fn wrapping_respects_the_measured_width() {
        let fonts = Fonts::load();
        let font = fonts.get(FontId::Sans);
        let text = "The matched averages differ by 0.11 points. The average gap within topics is 0.83 points.";
        let lines = font.wrap(text, 11.0, 0.0, 120.0);
        assert!(lines.len() > 3);
        assert!(
            lines
                .iter()
                .all(|line| font.width(line, 11.0, 0.0) <= 120.0)
        );
        assert_eq!(lines.join(" "), text);

        // One unbreakable word is split rather than allowed to overflow.
        let long = "x".repeat(200);
        let lines = font.wrap(&long, 11.0, 0.0, 120.0);
        assert!(lines.len() > 1);
        assert!(
            lines
                .iter()
                .all(|line| font.width(line, 11.0, 0.0) <= 120.0)
        );
        assert_eq!(lines.concat(), long);

        assert!(font.wrap(" \n ", 11.0, 0.0, 120.0).is_empty());
        // Even an impossible width makes progress, one character per line.
        assert_eq!(font.wrap("abc", 11.0, 0.0, 0.0), ["a", "b", "c"]);
    }

    #[test]
    fn tracking_widens_only_the_gaps_between_glyphs() {
        let fonts = Fonts::load();
        let font = fonts.get(FontId::SansBold);
        let plain = font.width("SDCI", 10.0, 0.0);
        assert!((font.width("SDCI", 10.0, 2.0) - plain - 6.0).abs() < 1e-3);
        assert_eq!(font.width("", 10.0, 2.0), 0.0);
    }

    #[test]
    fn the_embedded_program_keeps_used_outlines_and_drops_the_rest() {
        let fonts = Fonts::load();
        for id in FontId::ALL {
            let font = fonts.get(id);
            let used: BTreeSet<u16> = "Four weeks 8.33\u{2019}"
                .chars()
                .map(|c| font.glyph(c))
                .collect();
            let program = font.program(&used);
            assert!(
                program.len() < id.data().len() / 3,
                "{} was not reduced",
                id.postscript_name()
            );
            assert_eq!(checksum(&program), 0xB1B0_AFBA);
            for banned in [&b"name"[..], b"Copyright", b"http"] {
                assert!(!program.windows(banned.len()).any(|w| w == banned));
            }

            let reduced = Face::parse(&program, 0).expect("reduced font parses");
            assert_eq!(reduced.number_of_glyphs(), font.face.number_of_glyphs());
            for glyph in 0..font.face.number_of_glyphs() {
                let glyph = ttf_parser::GlyphId(glyph);
                assert_eq!(
                    reduced.glyph_hor_advance(glyph),
                    font.face.glyph_hor_advance(glyph)
                );
                let original = font.face.glyph_bounding_box(glyph);
                if used.contains(&glyph.0) || glyph.0 == 0 {
                    assert_eq!(reduced.glyph_bounding_box(glyph), original);
                }
            }
            let unused = font.glyph('Z');
            assert!(!used.contains(&unused));
            assert_eq!(
                reduced.glyph_bounding_box(ttf_parser::GlyphId(unused)),
                None
            );
        }
    }

    #[test]
    fn composite_glyphs_keep_their_parts() {
        let fonts = Fonts::load();
        for id in FontId::ALL {
            let font = fonts.get(id);
            // An accented letter is normally assembled from a base and a mark.
            let glyph = font.glyph('\u{E9}');
            assert_ne!(glyph, 0);
            let program = font.program(&BTreeSet::from([glyph]));
            let reduced = Face::parse(&program, 0).expect("reduced font parses");
            let glyph = ttf_parser::GlyphId(glyph);
            assert_eq!(
                reduced.glyph_bounding_box(glyph),
                font.face.glyph_bounding_box(glyph)
            );
            assert!(reduced.glyph_bounding_box(glyph).is_some());
        }
    }
}
