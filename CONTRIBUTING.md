# Contributing to the SDCI

This repository contains an experimental instrument, a working local browser exercise, printable forms and a guided app in development. Keep these usable independently. A correction to scoring or wording can change what a result means. State which version your change affects.

## Report a problem safely

Describe the affected release, operating system, viewer or browser, the steps you took, the expected behavior and what you observed. Reproduce it using the fictional example or invented ratings. Keep private responses, diaries, real screenshots, identifiers and exported reports out of issues, commits and logs. Avoid posting personal relationship histories.

## Changes to questions and evidence

- Document the construct, relevant evidence, expected interpretation and what might disconfirm it. Provide a stable publication link and distinguish an abstract from a full-text review.
- Review each change with people who may interpret the question differently. Check voluntary skipping, applicability and the meaning of each response anchor. Do not silently reuse v0.1 identifiers after a change to meaning, order, response scale or scoring.
- Update the canonical item bank, offline HTML, blank forms, worked examples, schema, hand calculations, handbook, guided app and test fixtures together. Preserve older versions for reproducibility.
- Explain whether any change affects comparisons across releases. Keep model development, confirmatory evidence and product usability claims separate.

## Run the package checks

Use ordinary Python with assertions enabled. The reference run used CPython 3.12.16 and Node.js 24.24.0. Node is used only by the optional cross-implementation checks. No packages are required for these commands.

```sh
cd 04_Analysis
python -B -m unittest -v
python -B sdci.py Example.csv
python -B simulate.py
python -B Checks/check_parity.py
node Checks/check_flow.cjs
```

1. Compare the scorer’s JSON with [the expected result](04_Analysis/Example_results.json). Review the simulation against [the sensitivity note](04_Analysis/Sensitivity.md). Different Python versions can affect random simulation details.
2. The parity test compares displayed values, withheld results and counts against the Python implementation across 276 synthetic answer sets. The flow test uses a lightweight in-memory stand-in for browser controls. It exercises entry, editing, handoff, consent, refusal, export, invalid input, recombination and clearing. Both execute the repository’s own embedded JavaScript. Review code before running tests from an unfamiliar branch.
3. Use a real browser to test focus, screen readers, mobile widths, 200% zoom, print preview and downloaded files separately. Confirm that the example, shared-device and two-file routes work without network access. Test refusal, refresh, keyboard-only operation and aborted downloads. Check for accidental retention of responses.
4. Print both blank forms. Fill a fresh copy in a form-capable viewer, save it outside the repository, reopen it and check all 72 fields against the ordered question bank. Verify that the tracked original is still blank. Score the [manual example](02_Forms/README.md#check-the-arithmetic) by hand.

## Run the guided app checks

The [guided app](apps/desktop/README.md) has its own checks. They need Rust and Node.js. The Rust core is compared with the Python reference through [synthetic parity cases](fixtures/make_parity_cases.py). Regenerate that fixture when the instrument or the reference scorer changes, and review the difference.

```sh
cd apps/desktop
npm ci
npm run build
cd ../..
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cd apps/desktop
npm run check
npm run test:ci
```

These cover scoring, session rules, the report contents and the browser binding. They do not cover screen readers, zoom, graphics hardware, printing or the installer.

## Licensing of contributions

The software is under the [MIT license](LICENSE). The instrument, the forms, the documents and the images are under [Creative Commons Attribution 4.0](LICENSE-CC-BY-4.0). By contributing, you agree that your contribution is released under the same terms as the part you change. Only contribute work you have the right to release.

## Release review

- [ ] Both blank PDFs remain in `02_Forms` and are reachable from the repository front page. Their instructions and the manual route stand alone.
- [ ] Published sample files contain fictional data only. Inspect tracked files and repository history before publication. Ignore rules cannot protect an overwritten tracked document.
- [ ] Research claims have sources and clearly distinguish synthetic tests from evidence involving people. Version and date agree across documents.
- [ ] Check Markdown links with case-sensitive paths. Extract the release into an empty directory and repeat the example and scoring tests.
- [ ] Record actual testing separately from planned checks. State the status of the guided app accurately.
- [ ] The project owner has decided what reuse terms, attribution and third-party notices to include. Obtain appropriate permissions for any comparator instrument before distributing it.

For an actual study, follow the [validation protocol](03_Research/05_Validation_Protocol.md) and obtain an appropriate ethics determination before recruitment. Keep study responses out of this public repository.
