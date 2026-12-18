//! Serialises a [`Layout`] as a tagged PDF 1.7 file.
//!
//! The file holds a catalog, one content stream per page, the embedded fonts
//! and the structure tree. The only metadata is the document title and
//! language: there is no date, author, producer, XMP packet or path. The file
//! identifier in the trailer is a checksum of the document's own bytes, so the
//! same report always yields the same file.
//!
//! Text is written with composite fonts. Each face numbers the characters the
//! document uses from 1, in code point order. A `CIDToGIDMap` takes those
//! numbers to glyphs and a `ToUnicode` map takes them back to characters, so
//! text extraction returns exactly the characters that were drawn.

use std::collections::{BTreeMap, BTreeSet};

use pdf_writer::{
    Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr,
    types::{
        ArtifactSubtype, ArtifactType, CidFontType, FontFlags, StructRole, SystemInfo, TabOrder,
        TableHeaderScope, UnicodeCmap,
    },
    writers::StructTreeRoot,
};

use crate::{
    fonts::{Font, FontId, Fonts},
    layout::{Artifact, Item, Kid, Layout, Mark, Node, Page, RULE_WIDTH, Role, TextBlock},
};

/// The document language. Every string of the report is English.
const LANGUAGE: &str = "en-US";

fn deflate(data: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(data, 9)
}

const FNV_BASIS: u64 = 0xCBF2_9CE4_8422_2325;

/// The 64-bit FNV-1a checksum of `bytes`, started from `basis`.
fn fnv1a(basis: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(basis, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01B3)
    })
}

/// Sixteen bytes that depend only on the document's own bytes: two checksums
/// with different starting values. Not a secret and not tied to a person,
/// device or time.
fn file_id(bytes: &[u8]) -> Vec<u8> {
    let halves = [fnv1a(FNV_BASIS, bytes), fnv1a(!FNV_BASIS, bytes)];
    halves.into_iter().flat_map(u64::to_be_bytes).collect()
}

/// The six capitals that mark an embedded font as a subset, derived from the
/// characters it covers.
fn subset_tag(font: FontId, chars: &BTreeSet<char>) -> String {
    let covered: String = chars.iter().collect();
    let mut hash = fnv1a(
        FNV_BASIS,
        format!("{}{covered}", font.postscript_name()).as_bytes(),
    );
    let mut tag = String::new();
    for _ in 0..6 {
        tag.push(char::from(b'A' + (hash % 26) as u8));
        hash /= 26;
    }
    tag
}

/// One face as used by this document.
struct Embedded<'a> {
    font: &'a Font,
    /// The characters in use, numbered from 1 in code point order.
    codes: BTreeMap<char, u16>,
    name: String,
    type0: Ref,
}

impl Embedded<'_> {
    /// The two-byte codes for one line of text.
    fn encode(&self, text: &str) -> Vec<u8> {
        text.chars()
            .flat_map(|c| self.codes.get(&c).copied().unwrap_or(0).to_be_bytes())
            .collect()
    }
}

/// Hands out object numbers.
struct Numbers(Ref);

impl Numbers {
    fn next(&mut self) -> Ref {
        self.0.bump()
    }
}

const fn struct_role(role: Role) -> StructRole {
    match role {
        Role::Document => StructRole::Document,
        Role::Div => StructRole::Div,
        Role::H1 => StructRole::H1,
        Role::H2 => StructRole::H2,
        Role::P => StructRole::P,
        Role::Table => StructRole::Table,
        Role::Row => StructRole::TR,
        Role::ColumnHeader | Role::RowHeader => StructRole::TH,
        Role::Cell => StructRole::TD,
    }
}

/// PDF numbers with three decimals: far finer than a printer, and short.
fn pt(value: f32) -> f32 {
    (value * 1000.0).round() / 1000.0
}

/// Writes the whole document.
pub(crate) fn write(layout: &Layout, fonts: &Fonts, title: &str) -> Vec<u8> {
    let mut numbers = Numbers(Ref::new(1));
    let catalog = numbers.next();
    let info = numbers.next();
    let page_tree = numbers.next();
    let tree_root = numbers.next();

    // The characters each face has to show.
    let mut used: [BTreeSet<char>; 3] = Default::default();
    for item in layout.pages.iter().flat_map(|page| &page.items) {
        if let Item::Text(block) = item {
            used[block.font.index()].extend(block.lines.iter().flat_map(|line| line.text.chars()));
        }
    }
    let embedded: Vec<Embedded> = FontId::ALL
        .into_iter()
        .filter(|id| !used[id.index()].is_empty())
        .map(|id| {
            let chars = &used[id.index()];
            // A face shows far fewer characters than there are two-byte codes.
            let codes = chars.iter().copied().zip(1..=u16::MAX).collect();
            let name = format!("{}+{}", subset_tag(id, chars), id.postscript_name());
            Embedded {
                font: fonts.get(id),
                codes,
                name,
                type0: numbers.next(),
            }
        })
        .collect();

    let page_refs: Vec<Ref> = layout.pages.iter().map(|_| numbers.next()).collect();
    let node_refs: Vec<Ref> = layout.nodes.iter().map(|_| numbers.next()).collect();
    let node_ref = |index: usize| node_refs.get(index).copied().unwrap_or(tree_root);

    let mut pdf = Pdf::new();

    let mut root = pdf.catalog(catalog);
    root.pages(page_tree);
    root.lang(TextStr(LANGUAGE));
    root.mark_info().marked(true);
    root.viewer_preferences().display_doc_title(true);
    root.pair(Name(b"StructTreeRoot"), tree_root);
    root.finish();

    pdf.document_info(info).title(TextStr(title));

    pdf.pages(page_tree)
        .kids(page_refs.iter().copied())
        .count(i32::try_from(page_refs.len()).unwrap_or(i32::MAX));

    // Pages, their content, and for each the list of structure elements that
    // own its marked content, in marked-content order.
    let mut parent_arrays = Vec::new();
    for (index, (page, &page_ref)) in layout.pages.iter().zip(&page_refs).enumerate() {
        let key = i32::try_from(index).unwrap_or(i32::MAX);
        let content_ref = numbers.next();
        let parents_ref = numbers.next();

        let mut writer = pdf.page(page_ref);
        writer.parent(page_tree);
        writer.media_box(Rect::new(0.0, 0.0, layout.width, layout.height));
        writer.contents(content_ref);
        writer.struct_parents(key);
        writer.tab_order(TabOrder::StructureOrder);
        let mut resources = writer.resources();
        let mut font_names = resources.fonts();
        for face in &embedded {
            font_names.pair(Name(face.font.id().resource_name()), face.type0);
        }
        font_names.finish();
        resources.finish();
        writer.finish();

        pdf.stream(content_ref, &deflate(&page_content(page, &embedded)))
            .filter(Filter::FlateDecode);
        pdf.indirect(parents_ref)
            .array()
            .items(page.owners.iter().map(|&node| node_ref(node)));
        parent_arrays.push((key, parents_ref));
    }

    for face in &embedded {
        write_font(&mut pdf, &mut numbers, face);
    }

    // The structure tree: reading order, independent of drawing order.
    let mut root = pdf.indirect(tree_root).start::<StructTreeRoot>();
    root.child(node_ref(0));
    let mut parent_tree = root.parent_tree();
    let mut entries = parent_tree.nums();
    for (key, array) in &parent_arrays {
        entries.insert(*key, *array);
    }
    entries.finish();
    parent_tree.finish();
    root.parent_tree_next_key(i32::try_from(parent_arrays.len()).unwrap_or(i32::MAX));
    root.finish();

    for (index, node) in layout.nodes.iter().enumerate() {
        let parent = if index == 0 {
            tree_root
        } else {
            node_ref(node.parent)
        };
        write_node(
            &mut pdf,
            node,
            node_ref(index),
            parent,
            &page_refs,
            &node_ref,
        );
    }

    let id = file_id(pdf.as_bytes());
    pdf.set_file_id((id.clone(), id));
    pdf.finish()
}

fn write_node(
    pdf: &mut Pdf,
    node: &Node,
    id: Ref,
    parent: Ref,
    page_refs: &[Ref],
    node_ref: &dyn Fn(usize) -> Ref,
) {
    let mut element = pdf.struct_element(id);
    element.kind(struct_role(node.role));
    element.parent(parent);

    // The page that holds the element's own content. Content on any other
    // page (none in practice) names its page itself.
    let own_page = node.kids.iter().find_map(|kid| match kid {
        Kid::Content { page, .. } => page_refs.get(*page).copied(),
        Kid::Node(_) => None,
    });
    if let Some(page) = own_page {
        element.page(page);
    }

    let mut kids = element.children();
    for kid in &node.kids {
        match kid {
            Kid::Node(index) => {
                kids.struct_element(node_ref(*index));
            }
            Kid::Content { page, mcid } => match page_refs.get(*page).copied() {
                Some(page) if Some(page) != own_page => {
                    kids.marked_content_ref()
                        .page(page)
                        .marked_content_id(*mcid);
                }
                _ => {
                    kids.marked_content_id(*mcid);
                }
            },
        }
    }
    kids.finish();

    let scope = match node.role {
        Role::ColumnHeader => Some(TableHeaderScope::Column),
        Role::RowHeader => Some(TableHeaderScope::Row),
        _ => None,
    };
    if let Some(scope) = scope {
        element.attributes().push().table().scope(scope);
    }
}

/// Writes one face: the composite font, its descendant, the descriptor, the
/// reduced font program and the two character maps.
fn write_font(pdf: &mut Pdf, numbers: &mut Numbers, face: &Embedded) {
    let (descendant, descriptor, program, glyph_map, unicode_map) = (
        numbers.next(),
        numbers.next(),
        numbers.next(),
        numbers.next(),
        numbers.next(),
    );
    let name = Name(face.name.as_bytes());

    pdf.type0_font(face.type0)
        .base_font(name)
        .encoding_predefined(Name(b"Identity-H"))
        .descendant_font(descendant)
        .to_unicode(unicode_map);

    // Code 0 is never drawn. It maps to the font's "missing" glyph.
    let glyphs: Vec<u16> = std::iter::once(0)
        .chain(face.codes.keys().map(|&c| face.font.glyph(c)))
        .collect();
    let system_info = SystemInfo {
        registry: Str(b"Adobe"),
        ordering: Str(b"Identity"),
        supplement: 0,
    };
    let mut cid_font = pdf.cid_font(descendant);
    cid_font.subtype(CidFontType::Type2);
    cid_font.base_font(name);
    cid_font.system_info(system_info);
    cid_font.font_descriptor(descriptor);
    cid_font.default_width(pt(face.font.glyph_width(0)));
    cid_font.widths().consecutive(
        1,
        glyphs
            .iter()
            .skip(1)
            .map(|&glyph| pt(face.font.glyph_width(glyph))),
    );
    cid_font.cid_to_gid_map_stream(glyph_map);
    cid_font.finish();

    let metrics = face.font.metrics();
    let mut flags = FontFlags::NON_SYMBOLIC;
    if face.font.id().is_serif() {
        flags |= FontFlags::SERIF;
    }
    let [x_min, y_min, x_max, y_max] = metrics.bbox.map(pt);
    pdf.font_descriptor(descriptor)
        .name(name)
        .flags(flags)
        .bbox(Rect::new(x_min, y_min, x_max, y_max))
        .italic_angle(0.0)
        .ascent(pt(metrics.ascent))
        .descent(pt(metrics.descent))
        .cap_height(pt(metrics.cap_height))
        .stem_v(pt(metrics.stem_v))
        .font_file2(program);

    let font_program = face.font.program(&glyphs.iter().copied().collect());
    pdf.stream(program, &deflate(&font_program))
        .filter(Filter::FlateDecode)
        .pair(
            Name(b"Length1"),
            i32::try_from(font_program.len()).unwrap_or(i32::MAX),
        );

    let glyph_bytes: Vec<u8> = glyphs
        .iter()
        .flat_map(|glyph| glyph.to_be_bytes())
        .collect();
    pdf.stream(glyph_map, &deflate(&glyph_bytes))
        .filter(Filter::FlateDecode);

    let unicode_info = SystemInfo {
        registry: Str(b"Adobe"),
        ordering: Str(b"UCS"),
        supplement: 0,
    };
    let mut cmap = UnicodeCmap::<u16>::new(Name(b"Adobe-Identity-UCS"), unicode_info);
    for (&c, &code) in &face.codes {
        cmap.pair(code, c);
    }
    pdf.stream(unicode_map, &deflate(cmap.finish().as_slice()))
        .filter(Filter::FlateDecode);
}

/// The drawing instructions for one page. Runs of fills and rules are
/// grouped as layout artifacts. Each text block is one marked-content sequence.
fn page_content(page: &Page, embedded: &[Embedded]) -> Vec<u8> {
    let mut content = Content::new();
    let mut in_shapes = false;
    let mut tracking = 0.0;

    for item in &page.items {
        let shape = !matches!(item, Item::Text(_));
        if shape && !in_shapes {
            content
                .begin_marked_content_with_properties(Name(b"Artifact"))
                .properties()
                .artifact()
                .kind(ArtifactType::Layout);
        } else if !shape && in_shapes {
            content.end_marked_content();
        }
        in_shapes = shape;

        match *item {
            Item::Fill {
                x,
                y,
                width,
                height,
                color: [r, g, b],
            } => {
                content.set_fill_rgb(r, g, b);
                content.rect(pt(x), pt(y), pt(width), pt(height));
                content.fill_nonzero();
            }
            Item::Rule {
                x1,
                x2,
                y,
                color: [r, g, b],
            } => {
                content.set_line_width(RULE_WIDTH);
                content.set_stroke_rgb(r, g, b);
                content.move_to(pt(x1), pt(y));
                content.line_to(pt(x2), pt(y));
                content.stroke();
            }
            Item::Text(ref block) => {
                if let Some(face) = embedded.iter().find(|face| face.font.id() == block.font) {
                    show_text(&mut content, block, face, &mut tracking);
                }
            }
        }
    }
    if in_shapes {
        content.end_marked_content();
    }
    content.finish().into_vec()
}

/// Writes one text block. `tracking` is the letter spacing left in force by
/// the blocks before it on the same page.
fn show_text(content: &mut Content, block: &TextBlock, face: &Embedded, tracking: &mut f32) {
    match block.mark {
        Mark::Content { role, mcid } => {
            content
                .begin_marked_content_with_properties(struct_role(role).to_name())
                .properties()
                .identify(mcid);
        }
        Mark::Artifact(artifact) => {
            let mut mark = content.begin_marked_content_with_properties(Name(b"Artifact"));
            let mut properties = mark.properties().artifact();
            properties.kind(ArtifactType::Pagination);
            match artifact {
                Artifact::Header => properties.subtype(ArtifactSubtype::Header),
                Artifact::Footer => properties.subtype(ArtifactSubtype::Footer),
                Artifact::Repeat => &mut properties,
            };
        }
    }
    // Display text that is letter-spaced or capitalised carries its plain
    // words, so that extraction and screen readers do not have to guess.
    if let Some(actual) = &block.actual_text {
        content
            .begin_marked_content_with_properties(Name(b"Span"))
            .properties()
            .actual_text(TextStr(actual));
    }

    let [r, g, b] = block.color;
    content.set_fill_rgb(r, g, b);
    content.begin_text();
    content.set_font(Name(block.font.resource_name()), block.size);
    if block.tracking != *tracking {
        *tracking = block.tracking;
        content.set_char_spacing(block.tracking);
    }
    for line in &block.lines {
        content.set_text_matrix([1.0, 0.0, 0.0, 1.0, pt(line.x), pt(line.y)]);
        content.show(Str(&face.encode(&line.text)));
    }
    content.end_text();

    if block.actual_text.is_some() {
        content.end_marked_content();
    }
    content.end_marked_content();
}
