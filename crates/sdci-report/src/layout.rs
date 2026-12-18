//! Page layout: one [`ReportData`] becomes positioned text, fills and rules,
//! together with the logical structure a screen reader follows.
//!
//! The layout is a single top-to-bottom flow. Page one always carries the
//! header, title and the two summary cards. Each optional section (a heading,
//! a table and a note) is kept whole: when a section, with the closing
//! paragraph if it is the last one, does not fit below what is already on the
//! page, it starts a new page. A table too long for one page continues on the
//! next with its header row drawn again, and a row is never split.
//!
//! Every string drawn comes from the report. The only text added here is the
//! page number.

use sdci_core::report::{Paper, ReportData, TableSection};

use crate::fonts::{FontId, Fonts};

/// An RGB colour with components from 0 to 1.
pub(crate) type Rgb = [f32; 3];

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

// All of these keep their contrast when printed in grey.
const INK: Rgb = rgb(19, 45, 57);
const TEAL: Rgb = rgb(8, 120, 101);
const MUTED: Rgb = rgb(75, 98, 107);
const HAIRLINE: Rgb = rgb(195, 217, 212);
const CARD_TINT: Rgb = rgb(232, 244, 239);
const ROW_TINT: Rgb = rgb(244, 247, 246);
const WHITE: Rgb = [1.0, 1.0, 1.0];

/// Page margin on all four sides: 18 mm.
pub(crate) const MARGIN: f32 = 18.0 * 72.0 / 25.4;
/// Stroke width of every rule.
pub(crate) const RULE_WIDTH: f32 = 0.65;

#[derive(Clone, Copy)]
struct Style {
    font: FontId,
    size: f32,
    leading: f32,
    color: Rgb,
    /// Extra space between letters, in points.
    tracking: f32,
}

const fn style(font: FontId, size: f32, leading: f32, color: Rgb) -> Style {
    Style {
        font,
        size,
        leading,
        color,
        tracking: 0.0,
    }
}

const KICKER: Style = Style {
    tracking: 2.4,
    ..style(FontId::SansBold, 11.0, 13.2, TEAL)
};
const STATUS: Style = Style {
    tracking: 2.0,
    ..style(FontId::SansBold, 9.0, 10.8, MUTED)
};
const TITLE: Style = style(FontId::Serif, 29.0, 34.8, INK);
const SUBTITLE: Style = style(FontId::Sans, 11.2, 14.5, MUTED);
const CARD_LABEL: Style = style(FontId::SansBold, 11.6, 14.5, INK);
const CARD_VALUE: Style = style(FontId::Serif, 24.0, 28.8, TEAL);
const CARD_CAPTION: Style = style(FontId::Sans, 10.1, 13.1, MUTED);
const HEADING: Style = style(FontId::Serif, 17.0, 20.4, INK);
const TABLE_HEAD: Style = style(FontId::SansBold, 10.6, 13.2, WHITE);
const TABLE_CELL: Style = style(FontId::Sans, 11.0, 13.2, INK);
const BODY: Style = style(FontId::Sans, 11.25, 15.525, INK);
const FOOTER: Style = style(FontId::SansBold, 9.6, 11.52, MUTED);
const PAGE_NUMBER: Style = style(FontId::Sans, 9.6, 11.52, MUTED);

// Vertical rhythm, in points. Distances run from the bottom edge of the
// previous block (for a paragraph, a little below its last baseline).
const HEADER_BASELINE: f32 = 11.0;
const HEADER_RULE_GAP: f32 = 16.0;
const TITLE_GAP: f32 = 42.0;
const SUBTITLE_GAP: f32 = 25.0;
const CARDS_GAP: f32 = 22.0;
const CARD_PAD: f32 = 16.0;
const HEADING_GAP: f32 = 36.0;
const TABLE_GAP: f32 = 14.0;
const CONTINUED_TABLE_GAP: f32 = 24.0;
const ROW_HEIGHT: f32 = 25.0;
const ROW_BASELINE: f32 = 16.8;
const CELL_PAD: f32 = 9.0;
const NOTE_GAP: f32 = 25.25;
const DESCENT: f32 = 3.0;
const CLOSING_RULE_GAP: f32 = 29.2;
const CLOSING_GAP: f32 = 27.25;
const FOOTER_BASELINE: f32 = 5.0;
const FOOTER_CLEARANCE: f32 = 20.0;

/// The place of a piece of text in the document's logical structure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Role {
    Document,
    /// A group: one summary card.
    Div,
    H1,
    H2,
    P,
    Table,
    Row,
    /// A header cell that names its column.
    ColumnHeader,
    /// A header cell that names its row.
    RowHeader,
    Cell,
}

/// Page furniture that is not part of the reading order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Artifact {
    /// The running header on pages after the first.
    Header,
    /// The footer line and the page number.
    Footer,
    /// A table header row drawn again where a table continues.
    Repeat,
}

/// How a text block is marked in the page content.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Mark {
    /// Real content: marked-content number `mcid`, owned by a structure node.
    Content {
        role: Role,
        mcid: i32,
    },
    Artifact(Artifact),
}

/// One node of the structure tree. Node 0 is the document.
pub(crate) struct Node {
    pub role: Role,
    pub parent: usize,
    pub kids: Vec<Kid>,
}

pub(crate) enum Kid {
    Node(usize),
    Content { page: usize, mcid: i32 },
}

/// One line of text. `x` and `y` are the PDF coordinates of its baseline start.
pub(crate) struct Line {
    pub x: f32,
    pub y: f32,
    pub text: String,
}

/// A paragraph, heading or cell: one or more lines in one style.
pub(crate) struct TextBlock {
    pub mark: Mark,
    pub font: FontId,
    pub size: f32,
    pub color: Rgb,
    pub tracking: f32,
    pub lines: Vec<Line>,
    /// The words to hand to text extraction when the drawn glyphs differ from
    /// them: letter-spaced or capitalised display text.
    pub actual_text: Option<String>,
}

/// Something drawn on a page, in PDF coordinates (origin bottom left).
pub(crate) enum Item {
    Fill {
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: Rgb,
    },
    Rule {
        x1: f32,
        x2: f32,
        y: f32,
        color: Rgb,
    },
    Text(TextBlock),
}

#[derive(Default)]
pub(crate) struct Page {
    pub items: Vec<Item>,
    /// The structure node that owns each marked-content number of this page.
    pub owners: Vec<usize>,
}

pub(crate) struct Layout {
    pub width: f32,
    pub height: f32,
    pub pages: Vec<Page>,
    pub nodes: Vec<Node>,
}

/// Portrait page size in points.
pub(crate) const fn page_size(paper: Paper) -> (f32, f32) {
    match paper {
        Paper::Letter => (612.0, 792.0),
        Paper::A4 => (595.28, 841.89),
    }
}

/// Lays the report out on as many pages as it needs.
pub(crate) fn lay_out(report: &ReportData, paper: Paper, fonts: &Fonts) -> Layout {
    let (width, height) = page_size(paper);
    let mut flow = Flow::new(report, fonts, width, height);
    flow.first_page();

    let sections: Vec<&TableSection> = [&report.partner, &report.comparisons]
        .into_iter()
        .flatten()
        .collect();
    let closing = flow.closing_height();
    for (index, section) in sections.iter().enumerate() {
        let last = index + 1 == sections.len();
        flow.section(section, if last { closing } else { 0.0 });
    }
    flow.closing();
    flow.finish();

    Layout {
        width,
        height,
        pages: flow.pages,
        nodes: flow.nodes,
    }
}

const DOCUMENT: usize = 0;

/// How a block is tagged: as a new element under `parent`, or as an artifact.
#[derive(Clone, Copy)]
enum Target {
    Element { parent: usize, role: Role },
    Artifact(Artifact),
}

/// A new element directly under the document.
const fn top_level(role: Role) -> Target {
    Target::Element {
        parent: DOCUMENT,
        role,
    }
}

/// Where a block starts: an edge and the first baseline, measured down from
/// the top of the page.
#[derive(Clone, Copy)]
struct At {
    x: f32,
    baseline: f32,
    /// Lines end at `x` instead of starting there.
    flush_right: bool,
}

const fn left(x: f32, baseline: f32) -> At {
    At {
        x,
        baseline,
        flush_right: false,
    }
}

const fn right(x: f32, baseline: f32) -> At {
    At {
        x,
        baseline,
        flush_right: true,
    }
}

/// The lines after the first, as a multiplier for the leading.
fn extra(lines: &[String]) -> f32 {
    lines.len().saturating_sub(1) as f32
}

/// A table with its text already wrapped to the column widths.
struct TablePlan {
    /// Left and right edge of each column.
    columns: Vec<(f32, f32)>,
    head: Vec<Vec<String>>,
    head_height: f32,
    rows: Vec<RowPlan>,
}

struct RowPlan {
    cells: Vec<Vec<String>>,
    height: f32,
}

/// The share of the table width each column takes. The first column holds
/// words and the others hold figures. The five-column split keeps the longest
/// topic name of the instrument on one line on both paper sizes.
fn column_shares(count: usize) -> Vec<f32> {
    match count {
        0 => Vec::new(),
        1 => vec![1.0],
        4 => vec![0.40, 0.165, 0.165, 0.27],
        5 => vec![0.42, 0.125, 0.125, 0.18, 0.15],
        _ => {
            let mut shares = vec![0.6 / (count - 1) as f32; count];
            shares[0] = 0.4;
            shares
        }
    }
}

fn row_height(cells: &[Vec<String>], style: Style) -> f32 {
    let tallest = cells.iter().map(|lines| extra(lines)).fold(0.0, f32::max);
    ROW_HEIGHT + tallest * style.leading
}

struct Flow<'a> {
    report: &'a ReportData,
    fonts: &'a Fonts,
    height: f32,
    left: f32,
    right: f32,
    /// The lowest point body content may reach, measured down from the top.
    limit: f32,
    /// The bottom edge of the last block on this page, measured down from the top.
    cursor: f32,
    /// True while the current page holds nothing but its header.
    fresh: bool,
    footer: Vec<String>,
    /// The page being filled. Finished pages are in `pages`.
    current: Page,
    pages: Vec<Page>,
    nodes: Vec<Node>,
}

impl<'a> Flow<'a> {
    fn new(report: &'a ReportData, fonts: &'a Fonts, width: f32, height: f32) -> Self {
        let (left, right) = (MARGIN, width - MARGIN);
        let footer_font = fonts.get(FOOTER.font);
        let footer = footer_font.wrap(&report.footer, FOOTER.size, 0.0, (right - left) * 0.7);
        let footer_top = FOOTER_BASELINE + extra(&footer) * FOOTER.leading + FOOTER.size * 0.75;
        let document = Node {
            role: Role::Document,
            parent: DOCUMENT,
            kids: Vec::new(),
        };
        Self {
            report,
            fonts,
            height,
            left,
            right,
            limit: height - MARGIN - footer_top - FOOTER_CLEARANCE,
            cursor: MARGIN,
            fresh: true,
            footer,
            current: Page::default(),
            pages: Vec::new(),
            nodes: vec![document],
        }
    }

    fn content_width(&self) -> f32 {
        self.right - self.left
    }

    fn wrap(&self, text: &str, style: Style, max_width: f32) -> Vec<String> {
        let font = self.fonts.get(style.font);
        font.wrap(text, style.size, style.tracking, max_width)
    }

    fn add_node(&mut self, parent: usize, role: Role) -> usize {
        let index = self.nodes.len();
        let kids = Vec::new();
        self.nodes.push(Node { role, parent, kids });
        if let Some(parent) = self.nodes.get_mut(parent) {
            parent.kids.push(Kid::Node(index));
        }
        index
    }

    /// A full-width band of colour, `height` tall, starting at `top`.
    fn fill(&mut self, top: f32, height: f32, color: Rgb) {
        let (x, y, width) = (self.left, self.height - top - height, self.content_width());
        let band = Item::Fill {
            x,
            y,
            width,
            height,
            color,
        };
        self.current.items.push(band);
    }

    /// A full-width hairline.
    fn rule(&mut self, top: f32) {
        let (x1, x2, y, color) = (self.left, self.right, self.height - top, HAIRLINE);
        self.current.items.push(Item::Rule { x1, x2, y, color });
    }

    /// Puts lines on the current page. An element is added to the structure
    /// even when it has no text, so a table row keeps one cell per column.
    fn place(&mut self, target: Target, style: Style, lines: Vec<String>, at: At) {
        self.place_as(target, style, lines, at, None);
    }

    /// Like [`Self::place`], for display text whose glyphs are not the words
    /// to read out: `actual_text` is what text extraction receives instead.
    fn place_as(
        &mut self,
        target: Target,
        style: Style,
        lines: Vec<String>,
        at: At,
        actual_text: Option<String>,
    ) {
        let mark = match target {
            Target::Artifact(artifact) => Mark::Artifact(artifact),
            Target::Element { parent, role } => {
                let node = self.add_node(parent, role);
                if lines.is_empty() {
                    return;
                }
                let page = self.pages.len();
                let mcid = i32::try_from(self.current.owners.len()).unwrap_or(i32::MAX);
                self.current.owners.push(node);
                if let Some(node) = self.nodes.get_mut(node) {
                    node.kids.push(Kid::Content { page, mcid });
                }
                Mark::Content { role, mcid }
            }
        };
        if lines.is_empty() {
            return;
        }
        let font = self.fonts.get(style.font);
        let mut y = self.height - at.baseline;
        let mut placed = Vec::with_capacity(lines.len());
        for text in lines {
            let x = match at.flush_right {
                true => at.x - font.width(&text, style.size, style.tracking),
                false => at.x,
            };
            placed.push(Line { x, y, text });
            y -= style.leading;
        }
        self.current.items.push(Item::Text(TextBlock {
            mark,
            font: style.font,
            size: style.size,
            color: style.color,
            tracking: style.tracking,
            lines: placed,
            actual_text,
        }));
    }

    /// The instrument line, the status and a rule. Real content on page one,
    /// a running header after that. Returns the position of the rule.
    fn header(&mut self, first: bool) -> f32 {
        let width = self.content_width();
        let (kicker_font, status_font) = (self.fonts.get(KICKER.font), self.fonts.get(STATUS.font));
        // The status is drawn in capitals and both lines are letter-spaced.
        // Text extraction is handed the plain words instead.
        let kicker = self.wrap(&self.report.kicker, KICKER, width * 0.45);
        let status = self.wrap(&self.report.status.to_uppercase(), STATUS, width * 0.5);
        let kicker_words = Some(kicker_font.clean(&self.report.kicker));
        let status_words = Some(status_font.clean(&self.report.status));

        let baseline = MARGIN + HEADER_BASELINE;
        let depth = (extra(&kicker) * KICKER.leading).max(extra(&status) * STATUS.leading);
        let target = match first {
            true => top_level(Role::P),
            false => Target::Artifact(Artifact::Header),
        };
        let (start, end) = (left(self.left, baseline), right(self.right, baseline));
        self.place_as(target, KICKER, kicker, start, kicker_words);
        self.place_as(target, STATUS, status, end, status_words);

        let rule = baseline + depth + HEADER_RULE_GAP;
        self.rule(rule);
        rule
    }

    /// The header, the title, the subtitle and the two summary cards.
    fn first_page(&mut self) {
        let width = self.content_width();
        let rule = self.header(true);

        let title = self.wrap(&self.report.title, TITLE, width);
        let baseline = rule + TITLE_GAP;
        let bottom = baseline + extra(&title) * TITLE.leading;
        self.place(top_level(Role::H1), TITLE, title, left(self.left, baseline));

        let subtitle = self.wrap(&self.report.subtitle, SUBTITLE, width);
        let baseline = bottom + SUBTITLE_GAP;
        let bottom = baseline + extra(&subtitle) * SUBTITLE.leading;
        self.place(
            top_level(Role::P),
            SUBTITLE,
            subtitle,
            left(self.left, baseline),
        );

        self.cards(bottom + CARDS_GAP);
        self.fresh = false;
    }

    /// Two cards side by side in one tinted box: label, figure, caption.
    fn cards(&mut self, top: f32) {
        let half = self.content_width() / 2.0;
        let inner = half - 2.0 * CARD_PAD;
        let columns = [self.left + CARD_PAD, self.left + half + CARD_PAD];

        let mut cards = Vec::new();
        for card in &self.report.cards {
            let value = card.value.as_deref().unwrap_or(ReportData::not_shown());
            cards.push([
                self.wrap(&card.label, CARD_LABEL, inner),
                self.wrap(value, CARD_VALUE, inner),
                self.wrap(&card.caption, CARD_CAPTION, inner),
            ]);
        }
        // Both cards share their baselines, set by the taller of each part.
        let tallest = |part: usize| {
            cards
                .iter()
                .map(|card| extra(&card[part]))
                .fold(0.0, f32::max)
        };
        let label = top + 23.0;
        let value = label + tallest(0) * CARD_LABEL.leading + 31.0;
        let caption = value + tallest(1) * CARD_VALUE.leading + 20.0;
        let bottom = caption + tallest(2) * CARD_CAPTION.leading + 13.0;

        self.fill(top, bottom - top, CARD_TINT);
        for (card, x) in cards.into_iter().zip(columns) {
            let parent = self.add_node(DOCUMENT, Role::Div);
            let paragraph = Target::Element {
                parent,
                role: Role::P,
            };
            let [label_lines, value_lines, caption_lines] = card;
            self.place(paragraph, CARD_LABEL, label_lines, left(x, label));
            self.place(paragraph, CARD_VALUE, value_lines, left(x, value));
            self.place(paragraph, CARD_CAPTION, caption_lines, left(x, caption));
        }
        self.cursor = bottom;
    }

    fn plan_table(&self, section: &TableSection) -> TablePlan {
        // A row may be longer than the header: nothing it holds is dropped.
        let longest_row = section.rows.iter().map(Vec::len).max().unwrap_or(0);
        let mut edge = self.left;
        let mut columns = Vec::new();
        for share in column_shares(section.columns.len().max(longest_row)) {
            let start = edge;
            edge += share * self.content_width();
            columns.push((start, edge));
        }
        let wrap_row = |cells: &[String], style: Style| -> Vec<Vec<String>> {
            let widths = columns
                .iter()
                .map(|(start, end)| end - start - 2.0 * CELL_PAD);
            let wrapped = cells
                .iter()
                .zip(widths)
                .map(|(cell, width)| self.wrap(cell, style, width));
            wrapped.collect()
        };
        let head = wrap_row(&section.columns, TABLE_HEAD);
        let mut rows = Vec::new();
        for row in &section.rows {
            let cells = wrap_row(row, TABLE_CELL);
            let height = row_height(&cells, TABLE_CELL);
            rows.push(RowPlan { cells, height });
        }
        TablePlan {
            head_height: row_height(&head, TABLE_HEAD),
            columns,
            head,
            rows,
        }
    }

    /// Draws the cells of one row. Words sit left in the first column and
    /// figures sit right in the others.
    fn table_cells(
        &mut self,
        plan: &TablePlan,
        cells: &[Vec<String>],
        style: Style,
        top: f32,
        target: impl Fn(usize) -> Target,
    ) {
        let baseline = top + ROW_BASELINE;
        for (index, (lines, (start, end))) in cells.iter().zip(&plan.columns).enumerate() {
            let at = match index {
                0 => left(start + CELL_PAD, baseline),
                _ => right(end - CELL_PAD, baseline),
            };
            self.place(target(index), style, lines.clone(), at);
        }
    }

    /// The dark header row. With a table node it is the table's own header.
    /// Without one it is the repeat drawn where a table continues.
    fn table_head(&mut self, plan: &TablePlan, top: f32, table: Option<usize>) {
        self.fill(top, plan.head_height, INK);
        let row = table.map(|table| self.add_node(table, Role::Row));
        self.table_cells(plan, &plan.head, TABLE_HEAD, top, |_| match row {
            Some(parent) => Target::Element {
                parent,
                role: Role::ColumnHeader,
            },
            None => Target::Artifact(Artifact::Repeat),
        });
        self.rule(top + plan.head_height);
    }

    /// A heading, a table and a note. `tail` is the room to leave below for
    /// what must stay on the same page: the closing, after the last section.
    fn section(&mut self, section: &TableSection, tail: f32) {
        let width = self.content_width();
        let heading = self.wrap(&section.heading, HEADING, width);
        let note = self.wrap(&section.note, BODY, width);
        let plan = self.plan_table(section);

        let heading_height = HEADING_GAP + extra(&heading) * HEADING.leading;
        let rows_height: f32 = plan.rows.iter().map(|row| row.height).sum();
        let table_height = match plan.columns.is_empty() {
            true => 0.0,
            false => TABLE_GAP + plan.head_height + rows_height,
        };
        let note_height = match note.is_empty() {
            true => 0.0,
            false => NOTE_GAP + extra(&note) * BODY.leading + DESCENT,
        };
        let needed = heading_height + table_height + note_height + tail;
        if !self.fresh && self.cursor + needed > self.limit {
            self.new_page();
        }

        let baseline = self.cursor + HEADING_GAP;
        self.cursor = baseline + extra(&heading) * HEADING.leading;
        self.fresh = false;
        self.place(
            top_level(Role::H2),
            HEADING,
            heading,
            left(self.left, baseline),
        );

        if !plan.columns.is_empty() {
            let table = self.add_node(DOCUMENT, Role::Table);
            let mut top = self.cursor + TABLE_GAP;
            self.table_head(&plan, top, Some(table));
            top += plan.head_height;
            let mut rows_on_page = 0;
            for (index, row) in plan.rows.iter().enumerate() {
                // Only a table taller than a whole page ever continues.
                if rows_on_page > 0 && top + row.height > self.limit {
                    self.new_page();
                    self.fresh = false;
                    top = self.cursor + CONTINUED_TABLE_GAP;
                    self.table_head(&plan, top, None);
                    top += plan.head_height;
                    rows_on_page = 0;
                }
                if index % 2 == 1 {
                    self.fill(top, row.height, ROW_TINT);
                }
                let parent = self.add_node(table, Role::Row);
                self.table_cells(&plan, &row.cells, TABLE_CELL, top, |column| {
                    let role = match column {
                        0 => Role::RowHeader,
                        _ => Role::Cell,
                    };
                    Target::Element { parent, role }
                });
                top += row.height;
                self.rule(top);
                rows_on_page += 1;
            }
            self.cursor = top;
        }

        if !note.is_empty() {
            if !self.fresh && self.cursor + note_height > self.limit {
                self.new_page();
            }
            let baseline = self.cursor + NOTE_GAP;
            self.cursor = baseline + extra(&note) * BODY.leading + DESCENT;
            self.fresh = false;
            self.place(top_level(Role::P), BODY, note, left(self.left, baseline));
        }
    }

    /// The room the closing needs below the block before it.
    fn closing_height(&self) -> f32 {
        let lines = self.wrap(&self.report.closing, BODY, self.content_width());
        match lines.is_empty() {
            true => 0.0,
            false => CLOSING_RULE_GAP + CLOSING_GAP + extra(&lines) * BODY.leading + DESCENT,
        }
    }

    /// A rule and the closing paragraph, after whatever came last.
    fn closing(&mut self) {
        let lines = self.wrap(&self.report.closing, BODY, self.content_width());
        if lines.is_empty() {
            return;
        }
        if !self.fresh && self.cursor + self.closing_height() > self.limit {
            self.new_page();
        }
        let mut top = self.cursor;
        if !self.fresh {
            top += CLOSING_RULE_GAP;
            self.rule(top);
        }
        let baseline = top + CLOSING_GAP;
        self.cursor = baseline + extra(&lines) * BODY.leading + DESCENT;
        self.fresh = false;
        self.place(top_level(Role::P), BODY, lines, left(self.left, baseline));
    }

    fn new_page(&mut self) {
        self.pages.push(std::mem::take(&mut self.current));
        self.cursor = self.header(false);
        self.fresh = true;
    }

    /// Closes the last page, then adds the footer and the page number to
    /// every page now that the page count is known.
    fn finish(&mut self) {
        self.pages.push(std::mem::take(&mut self.current));
        let total = self.pages.len();
        let last_baseline = self.height - MARGIN - FOOTER_BASELINE;
        let first_baseline = last_baseline - extra(&self.footer) * FOOTER.leading;
        let footer = Target::Artifact(Artifact::Footer);
        for number in 1..=total {
            let name = self.footer.clone();
            let page_number = vec![format!("{number:02} / {total:02}")];
            self.place(footer, FOOTER, name, left(self.left, first_baseline));
            self.place(
                footer,
                PAGE_NUMBER,
                page_number,
                right(self.right, last_baseline),
            );
            // `place` drew on the spare page. Move the result where it belongs.
            if let Some(page) = self.pages.get_mut(number - 1) {
                page.items.append(&mut self.current.items);
            }
        }
    }
}
