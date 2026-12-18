//! Tests against the fictional pair: what is drawn, where it sits, and what
//! the finished bytes contain.
//!
//! Two views of the output are checked against each other. One is the layout
//! the renderer builds (and the [`drawn_text`] hook that exposes its text).
//! The other reads the PDF bytes back with the small reader at the end of this
//! file: it inflates every stream, follows the fonts' `ToUnicode` maps and
//! decodes the text operators, so it sees what a text extractor would see.

use std::collections::{BTreeMap, BTreeSet};

use sdci_core::{
    AnswerFile, Answers, DOMAINS, DomainId, Row, Scores,
    report::{Card, Paper, ReportData, ReportScope, TableSection},
    score,
};

use crate::{
    drawn_text,
    fonts::Fonts,
    layout::{self, Artifact, Item, Kid, Layout, MARGIN, Mark, Role, TextBlock},
    render,
};

const PAPERS: [Paper; 2] = [Paper::Letter, Paper::A4];
const ALL_ROWS: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

fn fixture(name: &str) -> Answers {
    let path = format!("{}/../../fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("fixture is readable");
    serde_json::from_str::<AnswerFile>(&text)
        .expect("fixture parses")
        .into_answers()
}

fn fictional() -> Scores {
    score(
        &fixture("Fictional_A_v0.1.json"),
        &fixture("Fictional_B_v0.1.json"),
    )
}

fn report_for(scores: &Scores, partner_averages: bool, domains: &[u8]) -> ReportData {
    let domains = domains
        .iter()
        .map(|&id| DomainId::new(id).expect("domain id"))
        .collect();
    ReportData::build(
        scores,
        &ReportScope {
            partner_averages,
            domains,
        },
    )
    .expect("report builds")
}

fn report(partner_averages: bool, domains: &[u8]) -> ReportData {
    report_for(&fictional(), partner_averages, domains)
}

/// The four scopes the release checklist names.
fn scopes() -> Vec<ReportData> {
    vec![
        report(false, &[]),
        report(true, &[]),
        report(true, &[2, 12]),
        report(true, &ALL_ROWS),
    ]
}

fn lay_out(report: &ReportData, paper: Paper) -> Layout {
    layout::lay_out(report, paper, &Fonts::load())
}

fn normalise(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn page_number(page: usize, pages: usize) -> String {
    format!("{:02} / {pages:02}", page + 1)
}

/// Everything a page may show: the report's own strings and its page number.
/// The status is drawn in capitals, so that spelling is allowed as well.
fn allowlist(report: &ReportData, page: usize, pages: usize) -> BTreeSet<String> {
    let mut allowed: BTreeSet<String> = report.all_text().into_iter().map(normalise).collect();
    allowed.insert(normalise(&report.status.to_uppercase()));
    allowed.insert(page_number(page, pages));
    allowed
}

fn text_blocks(page: &layout::Page) -> impl Iterator<Item = &TextBlock> {
    page.items.iter().filter_map(|item| match item {
        Item::Text(block) => Some(block),
        _ => None,
    })
}

fn contains(haystack: &[u8], needle: &str) -> bool {
    find(haystack, needle.as_bytes(), 0).is_some()
}

#[test]
fn the_summary_alone_is_one_page_with_two_figures() {
    let report = report(false, &[]);
    for paper in PAPERS {
        let pages = drawn_text(&report, paper);
        assert_eq!(pages.len(), 1);
        let expected = [
            "SDCI / 0.1",
            "EXPLORATORY EXERCISE",
            "Four weeks together",
            "Two perspectives on the last four weeks / Scores from 0 to 10",
            "Felt emotional closeness",
            "8.33",
            "Three statements per person",
            "Shared profile",
            "8.11",
            "12 of 12 topics in common",
            report.closing.as_str(),
            "Stovall Dyadic Closeness Inventory",
            "01 / 01",
        ];
        assert_eq!(pages[0], expected);
        assert_eq!(read(&render(&report, paper)).pages.len(), 1);
    }
}

#[test]
fn partner_averages_add_one_table_on_page_one() {
    let report = report(true, &[]);
    for paper in PAPERS {
        let pages = drawn_text(&report, paper);
        assert_eq!(pages.len(), 1);
        let text = pages[0].join(" | ");
        assert!(text.contains("Each person\u{2019}s perspective | Average | A | B | Topics"));
        assert!(
            text.contains("Individual | 8.17 | 8.06 | 12 each | Matched | 8.17 | 8.06 | 12 shared")
        );
        assert!(
            text.contains("differ by 0.11 points. The average gap within topics is 0.83 points.")
        );
        assert!(!text.contains("selected comparison"));
    }
}

#[test]
fn two_selected_rows_match_the_illustrated_example() {
    let report = report(true, &[2, 12]);
    for paper in PAPERS {
        let pages = drawn_text(&report, paper);
        assert_eq!(pages.len(), 1, "the illustrated example is a single page");
        let text = pages[0].join(" | ");
        for expected in [
            "Felt emotional closeness | 8.33 | Three statements per person",
            "Shared profile | 8.11 | 12 of 12 topics in common",
            "Individual | 8.17 | 8.06 | 12 each",
            "Matched | 8.17 | 8.06 | 12 shared",
            "Two selected comparisons | Topic | A | B | Midpoint | Gap",
            "Intellectual connection | 7.67 | 9.00 | 8.33 | 1.33",
            "Sharing my inner life | 8.33 | 6.67 | 7.50 | 1.67",
            "Stovall Dyadic Closeness Inventory | 01 / 01",
        ] {
            assert!(text.contains(expected), "missing {expected:?}");
        }
    }
}

#[test]
fn all_twelve_rows_move_to_page_two_unsplit() {
    for partner_averages in [true, false] {
        let report = report(partner_averages, &ALL_ROWS);
        for paper in PAPERS {
            let pages = drawn_text(&report, paper);
            assert_eq!(pages.len(), 2);
            assert_eq!(read(&render(&report, paper)).pages.len(), 2);

            // The summary stays on page one, with nothing of the comparisons.
            let first = pages[0].join(" | ");
            assert!(first.contains("Four weeks together"));
            assert!(first.contains("Felt emotional closeness | 8.33"));
            assert!(first.contains("Shared profile | 8.11"));
            assert_eq!(
                first.contains("Each person\u{2019}s perspective"),
                partner_averages
            );
            assert!(!first.contains("Twelve selected comparisons"));
            assert!(!first.contains(report.closing.as_str()));
            assert!(first.ends_with("Stovall Dyadic Closeness Inventory | 01 / 02"));

            // Page two: running header, heading, header row, all twelve rows
            // in instrument order, the note, the closing, the footer.
            let mut expected = vec!["SDCI / 0.1".to_string(), "EXPLORATORY EXERCISE".to_string()];
            let comparisons = report.comparisons.as_ref().expect("comparisons");
            expected.push("Twelve selected comparisons".into());
            expected.extend(comparisons.columns.iter().cloned());
            expected.extend(comparisons.rows.iter().flatten().cloned());
            expected.push(comparisons.note.clone());
            expected.push(report.closing.clone());
            expected.push("Stovall Dyadic Closeness Inventory".into());
            expected.push("02 / 02".into());
            assert_eq!(pages[1], expected);
            assert_eq!(comparisons.rows.len(), 12);
            assert_eq!(comparisons.rows[5][0], DOMAINS[5].name);
        }
    }
}

#[test]
fn a_table_that_fits_stays_on_page_one() {
    // Without the partner table there is room for nine rows on US Letter
    // and for eleven on the taller A4 page.
    for (paper, fits) in [(Paper::Letter, 9), (Paper::A4, 11)] {
        assert_eq!(
            drawn_text(&report(false, &ALL_ROWS[..fits]), paper).len(),
            1
        );
        assert_eq!(
            drawn_text(&report(false, &ALL_ROWS[..fits + 1]), paper).len(),
            2
        );
    }
    // With it, two rows fit on US Letter, as in the illustrated example.
    assert_eq!(drawn_text(&report(true, &[2, 12]), Paper::Letter).len(), 1);
    assert_eq!(
        drawn_text(&report(true, &[2, 7, 12]), Paper::Letter).len(),
        2
    );
}

#[test]
fn each_paper_size_gets_its_media_box() {
    let report = report(true, &[2, 12]);
    let letter = read(&render(&report, Paper::Letter));
    let a4 = read(&render(&report, Paper::A4));
    assert!(letter.pages[0].dict.contains("/MediaBox [0 0 612 792]"));
    assert!(a4.pages[0].dict.contains("/MediaBox [0 0 595.28 841.89]"));
    assert_ne!(render(&report, Paper::Letter), render(&report, Paper::A4));
}

#[test]
fn rendering_twice_gives_identical_bytes() {
    for report in scopes() {
        for paper in PAPERS {
            assert_eq!(render(&report, paper), render(&report, paper));
        }
    }
}

#[test]
fn the_file_is_a_pdf_without_dates_or_authors() {
    for report in scopes() {
        for paper in PAPERS {
            let bytes = render(&report, paper);
            assert!(bytes.starts_with(b"%PDF-1.7"));
            assert!(bytes.ends_with(b"%%EOF"));
            let file = read(&bytes);
            // Neither the file as written nor any inflated stream names them.
            let streams = file
                .objects
                .values()
                .filter_map(|object| object.stream.as_deref());
            for data in std::iter::once(bytes.as_slice()).chain(streams) {
                for banned in [
                    "CreationDate",
                    "ModDate",
                    "Author",
                    "Producer",
                    "Creator",
                    "xmp",
                    "Metadata",
                ] {
                    assert!(!contains(data, banned), "found {banned}");
                }
            }
        }
    }
}

#[test]
fn the_only_metadata_is_the_title_and_the_language() {
    let report = report(true, &ALL_ROWS);
    let bytes = render(&report, Paper::A4);
    let file = read(&bytes);

    assert_eq!(normalise(&file.info), "<< /Title (Four weeks together) >>");
    for expected in [
        "/Lang (en-US)",
        "/Marked true",
        "/DisplayDocTitle true",
        "/StructTreeRoot",
    ] {
        assert!(file.catalog.contains(expected), "catalog lacks {expected}");
    }
    assert_eq!(file.trailer_keys, ["ID", "Info", "Root", "Size"]);

    // Every string outside the page content is one of these fixed values.
    let fixed = ["Four weeks together", "en-US", "Adobe", "Identity"];
    for object in file.objects.values() {
        for token in tokens(object.dict.as_bytes()) {
            if let Token::Str(bytes) = token {
                let text = String::from_utf8(bytes).expect("ASCII string");
                assert!(fixed.contains(&text.as_str()), "unexpected string {text:?}");
            }
        }
    }

    // Every stream is a page's content or part of an embedded font.
    let mut expected_streams = file.pages.len();
    for font in file.fonts.values() {
        assert!(
            font.base_font.len() > 7 && font.base_font.as_bytes()[6] == b'+',
            "{}",
            font.base_font
        );
        expected_streams += 3;
    }
    assert_eq!(file.fonts.len(), 3);
    assert_eq!(
        file.objects
            .values()
            .filter(|object| object.stream.is_some())
            .count(),
        expected_streams
    );
}

#[test]
fn every_drawn_text_is_on_the_allowlist() {
    for report in scopes() {
        for paper in PAPERS {
            let pages = drawn_text(&report, paper);
            for (index, page) in pages.iter().enumerate() {
                let allowed = allowlist(&report, index, pages.len());
                for text in page {
                    assert!(
                        allowed.contains(&normalise(text)),
                        "not in the report: {text:?}"
                    );
                }
                assert_eq!(page.last(), Some(&page_number(index, pages.len())));
            }
            // Nothing is left out either: every string of the report is drawn.
            let drawn: BTreeSet<String> =
                pages.iter().flatten().map(|text| normalise(text)).collect();
            for text in report.all_text() {
                let shown = drawn.contains(&normalise(text)) || text == report.status;
                assert!(shown, "not drawn: {text:?}");
            }
        }
    }
}

#[test]
fn the_bytes_hold_exactly_the_drawn_text() {
    for report in scopes() {
        for paper in PAPERS {
            let file = read(&render(&report, paper));
            let drawn_pages = drawn_text(&report, paper);
            assert_eq!(file.pages.len(), drawn_pages.len());
            for (index, (page, drawn)) in file.pages.iter().zip(&drawn_pages).enumerate() {
                let blocks: Vec<&Block> = page
                    .blocks
                    .iter()
                    .filter(|block| !block.lines.is_empty())
                    .collect();
                let glyphs: Vec<String> =
                    blocks.iter().map(|block| block.lines.join(" ")).collect();
                assert_eq!(&glyphs, drawn, "the hook and the bytes disagree");

                // What an extractor reads: the replacement text where there is
                // one, otherwise the glyphs. All of it is the report's own.
                let allowed: BTreeSet<String> = report
                    .all_text()
                    .into_iter()
                    .map(normalise)
                    .chain([page_number(index, drawn_pages.len())])
                    .collect();
                for (block, glyphs) in blocks.iter().zip(&glyphs) {
                    let extracted = block.actual_text.as_ref().unwrap_or(glyphs);
                    assert!(
                        allowed.contains(&normalise(extracted)),
                        "not in the report: {extracted:?}"
                    );
                    if let Some(actual) = &block.actual_text {
                        let same_words = glyphs == actual || *glyphs == actual.to_uppercase();
                        assert!(same_words, "{glyphs:?} does not spell {actual:?}");
                    }
                }
                assert!(page.stray_text.is_empty(), "text outside marked content");
            }
        }
    }
}

#[test]
fn extraction_returns_the_typographic_apostrophe() {
    let file = read(&render(&report(true, &[]), Paper::Letter));
    let headings: Vec<&Block> = file.pages[0]
        .blocks
        .iter()
        .filter(|block| block.tag == "H2")
        .collect();
    assert_eq!(headings.len(), 1);
    assert_eq!(headings[0].lines, ["Each person\u{2019}s perspective"]);
}

#[test]
fn the_status_is_capitalised_only_on_the_page() {
    let report = report(false, &[]);
    let layout = lay_out(&report, Paper::Letter);
    let status = text_blocks(&layout.pages[0]).nth(1).expect("status block");
    assert_eq!(status.lines[0].text, "EXPLORATORY EXERCISE");
    assert_eq!(status.actual_text.as_deref(), Some("Exploratory exercise"));
    assert!(status.tracking > 0.0);
}

#[test]
fn text_stays_inside_the_margins_and_clear_of_the_footer() {
    let fonts = Fonts::load();
    for report in scopes() {
        for paper in PAPERS {
            let layout = lay_out(&report, paper);
            let (width, height) = layout::page_size(paper);
            assert_eq!((layout.width, layout.height), (width, height));
            for page in &layout.pages {
                for block in text_blocks(page) {
                    let font = fonts.get(block.font);
                    let footer = block.mark == Mark::Artifact(Artifact::Footer);
                    for line in &block.lines {
                        let right = line.x + font.width(&line.text, block.size, block.tracking);
                        assert!(
                            line.x >= MARGIN - 0.01,
                            "{:?} starts in the margin",
                            line.text
                        );
                        assert!(
                            right <= width - MARGIN + 0.01,
                            "{:?} runs into the margin",
                            line.text
                        );
                        assert!(
                            line.y + 0.75 * block.size <= height - MARGIN,
                            "{:?} is too high",
                            line.text
                        );
                        match footer {
                            true => assert!(line.y >= MARGIN),
                            false => assert!(
                                line.y - 0.3 * block.size >= MARGIN + 24.0,
                                "{:?} is too low",
                                line.text
                            ),
                        }
                    }
                }
                for item in &page.items {
                    match *item {
                        Item::Fill {
                            x,
                            y,
                            width: w,
                            height: h,
                            ..
                        } => {
                            assert!(x >= MARGIN - 0.01 && x + w <= width - MARGIN + 0.01);
                            assert!(y >= MARGIN + 24.0 && y + h <= height - MARGIN);
                        }
                        Item::Rule { x1, x2, y, .. } => {
                            assert!(x1 >= MARGIN - 0.01 && x2 <= width - MARGIN + 0.01);
                            assert!(y >= MARGIN + 24.0 && y <= height - MARGIN);
                        }
                        Item::Text(_) => {}
                    }
                }
            }
        }
    }
}

#[test]
fn text_blocks_do_not_overlap() {
    // Blocks drawn one after another in the same column must step downwards.
    let fonts = Fonts::load();
    for report in scopes() {
        for paper in PAPERS {
            let layout = lay_out(&report, paper);
            for page in &layout.pages {
                let mut boxes: Vec<(f32, f32, f32, f32, &str)> = Vec::new();
                for block in text_blocks(page) {
                    let font = fonts.get(block.font);
                    for line in &block.lines {
                        let right = line.x + font.width(&line.text, block.size, block.tracking);
                        boxes.push((
                            line.x,
                            right,
                            line.y - 0.2 * block.size,
                            line.y + 0.7 * block.size,
                            &line.text,
                        ));
                    }
                }
                for (index, a) in boxes.iter().enumerate() {
                    for b in &boxes[index + 1..] {
                        let apart = a.1 <= b.0 || b.1 <= a.0 || a.3 <= b.2 || b.3 <= a.2;
                        assert!(apart, "{:?} overlaps {:?}", a.4, b.4);
                    }
                }
            }
        }
    }
}

#[test]
fn no_topic_name_wraps_on_either_paper() {
    let report = report(true, &ALL_ROWS);
    for paper in PAPERS {
        let layout = lay_out(&report, paper);
        let cells = layout.pages.iter().flat_map(text_blocks).filter(|block| {
            matches!(
                block.mark,
                Mark::Content {
                    role: Role::RowHeader | Role::Cell | Role::ColumnHeader,
                    ..
                }
            )
        });
        let mut count = 0;
        for cell in cells {
            assert_eq!(cell.lines.len(), 1, "{:?} wrapped", cell.lines[0].text);
            count += 1;
        }
        assert_eq!(count, 4 + 2 * 4 + 5 + 12 * 5);
    }
}

/// The structure tree as nested text, such as `Table(TR(TH TD))`.
fn outline(layout: &Layout, node: usize) -> String {
    let name = match layout.nodes[node].role {
        Role::Document => "Document",
        Role::Div => "Div",
        Role::H1 => "H1",
        Role::H2 => "H2",
        Role::P => "P",
        Role::Table => "Table",
        Role::Row => "TR",
        Role::ColumnHeader => "TH:Column",
        Role::RowHeader => "TH:Row",
        Role::Cell => "TD",
    };
    let kids: Vec<String> = layout.nodes[node]
        .kids
        .iter()
        .filter_map(|kid| match kid {
            Kid::Node(index) => Some(outline(layout, *index)),
            Kid::Content { .. } => None,
        })
        .collect();
    if kids.is_empty() {
        name.to_string()
    } else {
        format!("{name}({})", kids.join(" "))
    }
}

#[test]
fn the_structure_follows_the_reading_order() {
    let card = "Div(P P P)";
    let partner = "H2 Table(TR(TH:Column TH:Column TH:Column TH:Column) TR(TH:Row TD TD TD) TR(TH:Row TD TD TD)) P";
    let row = "TR(TH:Row TD TD TD TD)";
    let head = "TR(TH:Column TH:Column TH:Column TH:Column TH:Column)";

    let summary = lay_out(&report(false, &[]), Paper::Letter);
    assert_eq!(
        outline(&summary, 0),
        format!("Document(P P H1 P {card} {card} P)")
    );

    let full = lay_out(&report(true, &[2, 12]), Paper::Letter);
    assert_eq!(
        outline(&full, 0),
        format!("Document(P P H1 P {card} {card} {partner} H2 Table({head} {row} {row}) P P)")
    );

    // The same tree whether or not the table moved to page two: the running
    // header of page two is an artifact, not a second copy in the tree.
    let rows = [row; 12].join(" ");
    for paper in PAPERS {
        let all = lay_out(&report(true, &ALL_ROWS), paper);
        assert_eq!(
            outline(&all, 0),
            format!("Document(P P H1 P {card} {card} {partner} H2 Table({head} {rows}) P P)")
        );
        let header: Vec<&TextBlock> = text_blocks(&all.pages[1]).take(2).collect();
        assert!(
            header
                .iter()
                .all(|block| block.mark == Mark::Artifact(Artifact::Header))
        );
    }
}

#[test]
fn every_marked_content_number_has_one_owner() {
    for report in scopes() {
        for paper in PAPERS {
            let layout = lay_out(&report, paper);
            for (number, page) in layout.pages.iter().enumerate() {
                let marked: Vec<i32> = text_blocks(page)
                    .filter_map(|block| match block.mark {
                        Mark::Content { mcid, .. } => Some(mcid),
                        Mark::Artifact(_) => None,
                    })
                    .collect();
                assert_eq!(marked, (0..page.owners.len() as i32).collect::<Vec<_>>());
                for (mcid, &owner) in page.owners.iter().enumerate() {
                    let kids = &layout.nodes[owner].kids;
                    let owns = |kid: &Kid| matches!(kid, Kid::Content { page, mcid: id } if *page == number && *id == mcid as i32);
                    assert_eq!(kids.iter().filter(|kid| owns(kid)).count(), 1);
                }
            }
            // Each node is listed once, by its parent.
            for (index, node) in layout.nodes.iter().enumerate().skip(1) {
                let listed = |kid: &&Kid| matches!(kid, Kid::Node(kid) if *kid == index);
                assert_eq!(
                    layout.nodes[node.parent].kids.iter().filter(listed).count(),
                    1
                );
            }
        }
    }
}

#[test]
fn the_file_carries_the_tags_a_reader_needs() {
    let report = report(true, &ALL_ROWS);
    let file = read(&render(&report, Paper::Letter));
    assert_eq!(file.pages.len(), 2);

    let tree = &file.objects[&file.struct_tree_root];
    assert!(tree.dict.contains("/Type /StructTreeRoot"));
    assert_eq!(number_after(&tree.dict, "/ParentTreeNextKey"), Some(2));
    let parents = references(&tree.dict[tree.dict.find("/Nums").expect("parent tree")..]);
    assert_eq!(parents.len(), 2);

    for (index, page) in file.pages.iter().enumerate() {
        assert_eq!(
            number_after(&page.dict, "/StructParents"),
            Some(index as u32)
        );
        assert!(page.dict.contains("/Tabs /S"));

        // Marked-content numbers run from zero, and the parent tree lists a
        // structure element of the matching type for each.
        let marked: Vec<&Block> = page
            .blocks
            .iter()
            .filter(|block| block.mcid.is_some())
            .collect();
        let numbers: Vec<u32> = marked.iter().filter_map(|block| block.mcid).collect();
        assert_eq!(numbers, (0..marked.len() as u32).collect::<Vec<_>>());
        let owners = references(&file.objects[&parents[index]].dict);
        assert_eq!(owners.len(), marked.len());
        for (block, owner) in marked.iter().zip(owners) {
            let element = &file.objects[&owner].dict;
            assert!(element.contains("/Type /StructElem"));
            assert!(
                element.contains(&format!("/S /{}\n", block.tag)),
                "{} is not owned by {element}",
                block.tag
            );
            assert_eq!(number_after(element, "/K ["), block.mcid);
            assert_eq!(number_after(element, "/Pg"), Some(page.number));
        }

        // Everything else on the page is an artifact.
        for block in page.blocks.iter().filter(|block| block.mcid.is_none()) {
            assert_eq!(block.tag, "Artifact");
        }
    }

    let elements: Vec<&str> = file
        .objects
        .values()
        .map(|object| object.dict.as_str())
        .filter(|dict| dict.contains("/Type /StructElem"))
        .collect();
    let count = |needle: &str| elements.iter().filter(|dict| dict.contains(needle)).count();
    assert_eq!(count("/S /Document\n"), 1);
    assert_eq!(count("/S /H1\n"), 1);
    assert_eq!(count("/S /H2\n"), 2);
    assert_eq!(count("/S /Table\n"), 2);
    assert_eq!(count("/S /TR\n"), 3 + 13);
    assert_eq!(count("/Scope /Column"), 4 + 5);
    assert_eq!(count("/Scope /Row"), 2 + 12);
    assert_eq!(count("/S /TD\n"), 2 * 3 + 12 * 4);
    assert!(
        elements
            .iter()
            .filter(|dict| dict.contains("/Scope"))
            .all(|dict| dict.contains("/S /TH\n") && dict.contains("/O /Table"))
    );
}

#[test]
fn a_missing_figure_prints_not_shown() {
    let a = fixture("Fictional_A_v0.1.json");
    let mut b = fixture("Fictional_B_v0.1.json");
    b.set_row(DomainId::FIRST, Row::BLANK);
    let report = report_for(&score(&a, &b), false, &[]);
    assert!(report.cards[0].value.is_none());

    for paper in PAPERS {
        let pages = drawn_text(&report, paper);
        let text = pages[0].join(" | ");
        assert!(
            text.contains("Felt emotional closeness | Not shown | No shared value in this session")
        );
        assert!(text.contains("Shared profile | "));
        assert!(text.contains(" | 11 of 12 topics in common"));
        let allowed = allowlist(&report, 0, 1);
        assert!(
            pages[0]
                .iter()
                .all(|text| allowed.contains(&normalise(text)))
        );
    }
}

/// A report no session would build: odd characters, long words, uneven rows.
fn unusual(rows: usize) -> ReportData {
    let long_word = "incomprehensibilities".repeat(12);
    ReportData {
        kicker:
            "SDCI / 0.1 \u{1F600} and a kicker long enough that it has to wrap onto a second line"
                .into(),
        status: "\u{4E2D}\u{6587} status \u{7} with a bell and enough words to wrap as well".into(),
        title: format!("Title with tab\tnewline\nand {long_word}"),
        subtitle: String::new(),
        cards: [
            Card {
                label: "\u{202E}reversed label".into(),
                value: None,
                caption: long_word.clone(),
            },
            Card {
                label: String::new(),
                value: Some("9.99 \u{2192} 10.00".into()),
                caption: "   ".into(),
            },
        ],
        partner: Some(TableSection {
            heading: "Uneven table".into(),
            columns: vec!["One".into(), "Two".into()],
            rows: vec![
                vec![],
                vec!["only".into()],
                vec!["a".into(), "b".into(), "c".into(), long_word.clone()],
            ],
            note: String::new(),
        }),
        comparisons: Some(TableSection {
            heading: "Long table".into(),
            columns: vec![
                "Topic".into(),
                "A".into(),
                "B".into(),
                "Midpoint".into(),
                "Gap".into(),
            ],
            rows: (0..rows)
                .map(|row| {
                    vec![
                        format!("Row {row}"),
                        "1.00".into(),
                        "2.00".into(),
                        "1.50".into(),
                        "1.00".into(),
                    ]
                })
                .collect(),
            note: "A note. ".repeat(40),
        }),
        closing: "Closing \u{FFFF}.".into(),
        footer: "Footer \u{1F600}".into(),
    }
}

#[test]
fn unusual_text_degrades_to_a_visible_replacement() {
    let report = unusual(3);
    for paper in PAPERS {
        let bytes = render(&report, paper);
        assert!(bytes.starts_with(b"%PDF-"));
        assert_eq!(bytes, render(&report, paper));

        let file = read(&bytes);
        let text: Vec<String> = file
            .pages
            .iter()
            .flat_map(|page| &page.blocks)
            .flat_map(|block| block.lines.clone())
            .collect();
        let text = text.join(" ");
        assert!(text.contains("SDCI / 0.1 \u{FFFD} and a kicker"), "{text}");
        assert!(text.contains("\u{FFFD}\u{FFFD} STATUS \u{FFFD} WITH A BELL"));
        assert!(text.contains("Title with tab newline and incomprehensibilities"));
        assert!(text.contains("\u{FFFD}reversed label"));
        assert!(text.contains("9.99 \u{FFFD} 10.00"));
        assert!(text.contains("Closing \u{FFFD}."));
        for original in [
            '\u{1F600}',
            '\u{4E2D}',
            '\u{7}',
            '\u{202E}',
            '\u{2192}',
            '\u{FFFF}',
            '\t',
            '\n',
        ] {
            assert!(!text.contains(original), "{original:?} was not replaced");
        }
    }
}

#[test]
fn a_table_longer_than_a_page_continues_with_its_header_repeated() {
    let report = unusual(70);
    for paper in PAPERS {
        let layout = lay_out(&report, paper);
        assert!(layout.pages.len() >= 3, "{} pages", layout.pages.len());

        // Every row is whole: all its cells are on one page.
        let rows: Vec<&layout::Node> = layout
            .nodes
            .iter()
            .filter(|node| node.role == Role::Row)
            .collect();
        assert_eq!(rows.len(), 1 + 3 + 1 + 70);
        for row in rows {
            let pages: BTreeSet<usize> = row
                .kids
                .iter()
                .filter_map(|kid| match kid {
                    Kid::Node(cell) => Some(&layout.nodes[*cell]),
                    Kid::Content { .. } => None,
                })
                .flat_map(|cell| &cell.kids)
                .filter_map(|kid| match kid {
                    Kid::Content { page, .. } => Some(*page),
                    Kid::Node(_) => None,
                })
                .collect();
            assert!(pages.len() <= 1, "a row was split across pages {pages:?}");
        }

        // Each continuation page starts the table with a repeated header row,
        // kept out of the structure tree.
        let continued = layout.pages.iter().filter(|page| {
            let repeats =
                text_blocks(page).filter(|block| block.mark == Mark::Artifact(Artifact::Repeat));
            repeats
                .map(|block| block.lines[0].text.as_str())
                .collect::<Vec<_>>()
                == ["Topic", "A", "B", "Midpoint", "Gap"]
        });
        assert!(continued.count() >= 1);

        let bytes = render(&report, paper);
        let file = read(&bytes);
        assert_eq!(file.pages.len(), layout.pages.len());
        let last = drawn_text(&report, paper).pop().expect("last page");
        assert_eq!(
            last.last(),
            Some(&page_number(layout.pages.len() - 1, layout.pages.len()))
        );
    }
}

// ---------------------------------------------------------------------------
// A reader for the files this crate writes. It is not a general PDF parser: it
// relies on the plain object layout `pdf-writer` produces.
// ---------------------------------------------------------------------------

struct Object {
    dict: String,
    /// The stream data, inflated.
    stream: Option<Vec<u8>>,
}

struct Block {
    /// The marked-content tag: a structure type or `Artifact`.
    tag: String,
    mcid: Option<u32>,
    actual_text: Option<String>,
    /// One decoded string per line shown.
    lines: Vec<String>,
}

struct PageData {
    number: u32,
    dict: String,
    blocks: Vec<Block>,
    /// Text shown outside any marked-content sequence. Always empty.
    stray_text: Vec<String>,
}

struct FontData {
    base_font: String,
}

struct File {
    objects: BTreeMap<u32, Object>,
    catalog: String,
    info: String,
    trailer_keys: Vec<String>,
    struct_tree_root: u32,
    pages: Vec<PageData>,
    /// By resource name, such as `F1`.
    fonts: BTreeMap<String, FontData>,
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|at| at + from)
}

/// The first whole number after `key`.
fn number_after(text: &str, key: &str) -> Option<u32> {
    let rest = text[text.find(key)? + key.len()..].trim_start();
    let digits = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..digits].parse().ok()
}

/// Every `N 0 R` reference in `text`, in order.
fn references(text: &str) -> Vec<u32> {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || "[]<>".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    words
        .windows(3)
        .filter(|w| w[1] == "0" && w[2] == "R")
        .filter_map(|w| w[0].parse().ok())
        .collect()
}

enum Token {
    Name(String),
    Str(Vec<u8>),
    /// A number, an operator or a bracket.
    Word(String),
}

fn tokens(data: &[u8]) -> Vec<Token> {
    let delimiter = |byte: u8| byte.is_ascii_whitespace() || b"()<>[]/".contains(&byte);
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        match data[at] {
            byte if byte.is_ascii_whitespace() => at += 1,
            b'(' => {
                let mut bytes = Vec::new();
                let mut depth = 1;
                at += 1;
                while depth > 0 {
                    match data[at] {
                        b'\\' => {
                            at += 1;
                            match data[at] {
                                b'n' => bytes.push(b'\n'),
                                b'r' => bytes.push(b'\r'),
                                b't' => bytes.push(b'\t'),
                                b'b' => bytes.push(8),
                                b'f' => bytes.push(12),
                                b'0'..=b'7' => {
                                    let digits = data[at..]
                                        .iter()
                                        .take(3)
                                        .take_while(|b| matches!(b, b'0'..=b'7'))
                                        .count();
                                    let text = std::str::from_utf8(&data[at..at + digits])
                                        .expect("octal digits");
                                    bytes.push(u8::from_str_radix(text, 8).expect("octal byte"));
                                    at += digits - 1;
                                }
                                other => bytes.push(other),
                            }
                        }
                        b'(' => {
                            depth += 1;
                            bytes.push(b'(');
                        }
                        b')' => {
                            depth -= 1;
                            if depth > 0 {
                                bytes.push(b')');
                            }
                        }
                        byte => bytes.push(byte),
                    }
                    at += 1;
                }
                out.push(Token::Str(bytes));
            }
            b'<' if data.get(at + 1) != Some(&b'<') => {
                let end = find(data, b">", at).expect("hex string ends");
                let digits: Vec<u8> = data[at + 1..end]
                    .iter()
                    .copied()
                    .filter(u8::is_ascii_hexdigit)
                    .collect();
                let bytes = digits.chunks(2).map(|pair| {
                    u8::from_str_radix(std::str::from_utf8(pair).expect("hex digits"), 16)
                        .expect("hex byte")
                });
                out.push(Token::Str(bytes.collect()));
                at = end + 1;
            }
            b'<' | b'>' => {
                out.push(Token::Word(
                    String::from_utf8_lossy(&data[at..at + 2]).into_owned(),
                ));
                at += 2;
            }
            b'[' | b']' => {
                out.push(Token::Word(char::from(data[at]).to_string()));
                at += 1;
            }
            first => {
                let start = at;
                at += 1;
                while at < data.len() && !delimiter(data[at]) {
                    at += 1;
                }
                let text = String::from_utf8_lossy(&data[start..at]).into_owned();
                out.push(if first == b'/' {
                    Token::Name(text[1..].to_string())
                } else {
                    Token::Word(text)
                });
            }
        }
    }
    out
}

/// A text string from a dictionary: UTF-16 with a byte order mark, or ASCII.
fn text_string(bytes: &[u8]) -> String {
    match bytes.strip_prefix(&[0xFE, 0xFF]) {
        Some(utf16) => {
            let units: Vec<u16> = utf16
                .chunks(2)
                .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
                .collect();
            String::from_utf16(&units).expect("UTF-16 text")
        }
        None => String::from_utf8(bytes.to_vec()).expect("ASCII text"),
    }
}

/// The code-to-text table of a `ToUnicode` map.
fn unicode_map(cmap: &str) -> BTreeMap<u16, String> {
    let mut map = BTreeMap::new();
    let mut inside = false;
    for line in cmap.lines() {
        if line.ends_with("beginbfchar") {
            inside = true;
        } else if line == "endbfchar" {
            inside = false;
        } else if inside {
            let mut parts = line.split(['<', '>', ' ']).filter(|part| !part.is_empty());
            let code = u16::from_str_radix(parts.next().expect("code"), 16).expect("hex code");
            let hex = parts.next().expect("text").as_bytes();
            let units: Vec<u16> = hex
                .chunks(4)
                .map(|unit| {
                    u16::from_str_radix(std::str::from_utf8(unit).expect("hex"), 16)
                        .expect("hex unit")
                })
                .collect();
            assert!(
                map.insert(code, String::from_utf16(&units).expect("UTF-16 text"))
                    .is_none()
            );
        }
    }
    map
}

/// Decodes one content stream into its marked-content sequences.
fn page_blocks(
    content: &[u8],
    maps: &BTreeMap<String, BTreeMap<u16, String>>,
) -> (Vec<Block>, Vec<String>) {
    let mut blocks = Vec::new();
    let mut stray = Vec::new();
    let mut current: Option<Block> = None;
    let (mut depth, mut dict_depth) = (0, 0);
    let (mut operand, mut font) = (String::new(), String::new());
    let (mut mcid, mut actual) = (None, None);
    let mut previous: Option<&Token> = None;
    let tokens = tokens(content);

    for token in &tokens {
        match token {
            Token::Name(name) if dict_depth == 0 => operand = name.clone(),
            Token::Word(word) => match (word.as_str(), previous) {
                ("<<", _) => dict_depth += 1,
                (">>", _) => dict_depth -= 1,
                (number, Some(Token::Name(key))) if dict_depth > 0 && key == "MCID" => {
                    mcid = number.parse().ok()
                }
                ("Tf", _) => font = operand.clone(),
                ("BDC", _) => {
                    depth += 1;
                    if depth == 1 {
                        current = Some(Block {
                            tag: operand.clone(),
                            mcid: mcid.take(),
                            actual_text: None,
                            lines: Vec::new(),
                        });
                    }
                    if let (Some(block), Some(text)) = (current.as_mut(), actual.take()) {
                        block.actual_text = Some(text);
                    }
                }
                ("EMC", _) => {
                    depth -= 1;
                    if depth == 0 {
                        blocks.extend(current.take());
                    }
                }
                ("Tj", Some(Token::Str(codes))) => {
                    let map = &maps[&font];
                    let text: String = codes
                        .chunks(2)
                        .map(|code| map[&u16::from_be_bytes([code[0], code[1]])].as_str())
                        .collect();
                    match current.as_mut() {
                        Some(block) => block.lines.push(text),
                        None => stray.push(text),
                    }
                }
                ("TJ" | "'" | "\"", _) => panic!("unexpected text operator {word}"),
                _ => {}
            },
            Token::Str(bytes) => {
                if let (true, Some(Token::Name(key))) = (dict_depth > 0, previous)
                    && key == "ActualText"
                {
                    actual = Some(text_string(bytes));
                }
            }
            Token::Name(_) => {}
        }
        previous = Some(token);
    }
    assert_eq!((depth, dict_depth), (0, 0), "unbalanced marked content");
    (blocks, stray)
}

/// Reads a file written by [`render`] back into its parts.
fn read(pdf: &[u8]) -> File {
    let mut objects = BTreeMap::new();
    let mut at = 0;
    while let Some(header) = find(pdf, b" 0 obj\n", at) {
        let digits = pdf[..header]
            .iter()
            .rev()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let number: u32 = std::str::from_utf8(&pdf[header - digits..header])
            .expect("digits")
            .parse()
            .expect("number");
        let body = header + b" 0 obj\n".len();
        let end = find(pdf, b"\nendobj\n", body).expect("object ends");
        let object = match find(pdf, b"\nstream\n", body).filter(|&stream| stream < end) {
            Some(stream) => {
                let dict = String::from_utf8(pdf[body..stream].to_vec()).expect("ASCII dictionary");
                let start = stream + b"\nstream\n".len();
                let length = number_after(&dict, "/Length ").expect("stream length") as usize;
                at = start + length;
                assert!(pdf[at..].starts_with(b"\nendstream\nendobj\n"));
                assert!(
                    dict.contains("/Filter /FlateDecode"),
                    "every stream is compressed"
                );
                let data = miniz_oxide::inflate::decompress_to_vec_zlib(&pdf[start..at])
                    .expect("stream inflates");
                Object {
                    dict,
                    stream: Some(data),
                }
            }
            None => {
                at = end;
                Object {
                    dict: String::from_utf8(pdf[body..end].to_vec()).expect("ASCII dictionary"),
                    stream: None,
                }
            }
        };
        assert!(
            objects.insert(number, object).is_none(),
            "object {number} written twice"
        );
    }

    let trailer = std::str::from_utf8(&pdf[find(pdf, b"trailer\n", at).expect("trailer")..])
        .expect("ASCII trailer");
    let trailer_keys = tokens(trailer.as_bytes())
        .into_iter()
        .filter_map(|token| match token {
            Token::Name(name) => Some(name),
            _ => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let catalog = objects[&number_after(trailer, "/Root").expect("root")]
        .dict
        .clone();
    let info = objects[&number_after(trailer, "/Info").expect("info")]
        .dict
        .clone();
    let struct_tree_root = number_after(&catalog, "/StructTreeRoot").expect("structure tree");

    let mut fonts = BTreeMap::new();
    let mut maps = BTreeMap::new();
    let mut pages = Vec::new();
    for (&number, object) in &objects {
        if !object.dict.contains("/Type /Page\n") {
            continue;
        }
        for name in ["F1", "F2", "F3"] {
            let Some(font) = number_after(&object.dict, &format!("/{name} ")) else {
                continue;
            };
            let dict = &objects[&font].dict;
            let to_unicode = &objects[&number_after(dict, "/ToUnicode").expect("ToUnicode")];
            let cmap = String::from_utf8(to_unicode.stream.clone().expect("cmap stream"))
                .expect("ASCII cmap");
            maps.insert(name.to_string(), unicode_map(&cmap));
            let base_font = dict[dict.find("/BaseFont /").expect("BaseFont") + 11..]
                .lines()
                .next()
                .expect("name");
            fonts.insert(
                name.to_string(),
                FontData {
                    base_font: base_font.to_string(),
                },
            );
        }
        let content = &objects[&number_after(&object.dict, "/Contents").expect("contents")];
        let (blocks, stray_text) =
            page_blocks(content.stream.as_deref().expect("content stream"), &maps);
        pages.push(PageData {
            number,
            dict: object.dict.clone(),
            blocks,
            stray_text,
        });
    }

    File {
        objects,
        catalog,
        info,
        trailer_keys,
        struct_tree_root,
        pages,
        fonts,
    }
}
