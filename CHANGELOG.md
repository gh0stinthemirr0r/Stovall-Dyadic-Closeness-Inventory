# Changelog

Notable changes to the instrument, the forms, the analysis and the software. The instrument and the guided app are versioned separately. A change to question order, wording, response scale or scoring needs a new instrument version.

## [0.1.0](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/tag/v0.1.0) · 18 December 2026 · prerelease

First public version. Instrument SDCI 0.1, dated 17 December 2026.

### Instrument and forms

- Twelve topics with three experience statements each, rated 0 to 10 over an agreed four weeks, plus three optional ratings about the first statement of each topic.
- An ordered item bank with wording, notes and conversation prompts.
- Two blank PDFs: a personal questionnaire that can be printed or typed into, and a paper scoring and conversation guide.

### Scoring and analysis

- A Python reference scorer using exact fractions, with unit tests, a simulation and a sensitivity note.
- A fictional example with its expected output.
- Checks that compare the offline assessment's scoring with the reference across 276 synthetic answer sets.

### Offline assessment

- A single HTML file for use in a local browser: shared-device, answer-alone and combine-files routes, with a worked example.

### Research and pilot materials

- Proposal, evidence review, domain rationale, scoring manual, validation protocol and a research handbook.
- Draft consent, interview, diary and preregistration materials. These need review and completion before any recruitment.

### Guided app, development build

- A static site and a Windows desktop program built from one codebase. The session engine is Rust: WebAssembly in the site, native behind Tauri in the desktop program.
- Two private turns, a private summary for each person, a neutral handoff, separate decisions about comparing, shared results, and an optional PDF that both people approve.
- Twelve topic settings in Three.js, a still-art mode and a narrow layout.
- A Windows installer that works with no internet connection, and a portable program.
- Rust scoring compared with the Python reference on 97 synthetic answer sets.

### License

- Copyright Aaron Stovall. The software is under the MIT license. The instrument, the forms, the documents and the images are under Creative Commons Attribution 4.0 International.

### Known limits

- The instrument has not been validated in couples. There are no norms, classifications or predictions.
- The guided app has been run on Windows 11 only. The installer and the portable program are not signed, and the installer has not been run on a clean or offline machine. Screen-reader, zoom, high-contrast, printing and graphics-hardware checks have not been done.
