# Stovall Dyadic Closeness Inventory (SDCI)

**Research prototype · Instrument v0.1 · 17 December 2026**

The SDCI helps two adults compare how close they felt over the same four weeks. Each person answers privately across twelve topics, then decides whether to share a summary. You can use paper, a local HTML file or the guided app. The questionnaire has not been validated in couples.

**Windows x64** · [Download installer](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/download/v0.1.0/SDCI_0.1.0_x64-setup.exe) · [Download portable app](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/download/v0.1.0/sdci-desktop.exe) · [v0.1.0 prerelease and SHA-256 checksums](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/tag/v0.1.0)

Both builds are unsigned. See [Windows requirements](#install-it-on-windows) or [download the source ZIP](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/archive/refs/tags/v0.1.0.zip) for the offline assessment, printable forms and research materials.

![Welcome screen of the guided app. The question “What does feeling close mean to each of you?” sits beside two suspended ribbons, one teal and one copper.](docs/screenshots/welcome.png)

*The guided app’s welcome screen. Every screenshot in this file comes from the desktop program and uses the fictional example pair.*

Two people can both average 8 out of 10 and still be four points apart on every topic. Imagine A rates the first six topics 10 and the last six 6. B does the reverse. Their couple average is 8. Where would they want to start talking?

The SDCI gives each person a voice in that answer. It puts **each partner’s own average**, **a couple score based on the same topics** and **the differences within those topics** side by side. Optional questions explore what each person wanted and what each thought the other would say.

## Contents

- [Start here](#start-here)
- [What this release contains](#what-this-release-contains)
- [The guided app](#the-guided-app)
- [Use the manual forms without an app](#use-the-manual-forms-without-an-app)
- [Use the offline assessment](#use-the-offline-assessment)
- [What the twelve topics cover](#what-the-twelve-topics-cover)
- [How the scoring works](#how-the-scoring-works)
- [What the research supports](#what-the-research-supports)
- [Reproduce the scores](#reproduce-the-scores)
- [Repository layout](#repository-layout)
- [Status and known limits](#status-and-known-limits)
- [Contributing and reporting problems](#contributing-and-reporting-problems)
- [Publication and reuse](#publication-and-reuse)

## Start here

| I want to… | Open |
| --- | --- |
| Do the exercise on paper | [Personal questionnaire · fillable or printable PDF](02_Forms/Personal_Questionnaire.pdf) and [Paper scoring and conversation guide · printable PDF](02_Forms/Paper_Scoring_and_Conversation.pdf) |
| Try it on a computer | [Offline assessment](01_Assessment/SDCI.html) · Download and extract the repository first, then open the HTML file locally. Choose **View example** to explore without entering personal information. |
| Try the guided app | [See its screens](#a-session-screen-by-screen) · [Install it on Windows](#install-it-on-windows) · [Run it from source](#run-it-from-source) · A development build. The installer and the portable program are unsigned. |
| Read the research | [37-page research handbook](03_Research/SDCI_Research_Handbook.pdf) or [evidence review in Markdown](03_Research/02_Evidence_Review.md) |
| Reproduce a result | [Scoring reference and commands](04_Analysis/README.md) · [Fictional input](04_Analysis/Example.csv) · [Expected output](04_Analysis/Example_results.json) |

> **Evidence status**
>
> This is an original, experimental conversation exercise. The questions, four-week window, equal weights and reporting thresholds have yet to be validated in couples. There are no population norms, clinical classifications or predictions of relationship success. No score can establish safety or consent.

## What this release contains

| Part | What it is | State |
| --- | --- | --- |
| [Paper forms](02_Forms/README.md) | Two blank PDFs: a questionnaire for each person and a scoring and conversation guide | Complete. Works without any software |
| [Offline assessment](01_Assessment/SDCI.html) | One HTML file opened locally in a browser | Working. A separate, lighter interface than the guided app |
| [Guided app](apps/desktop/README.md) | A static site and a Windows desktop program built from one codebase | Development build with a Windows installer. Its automated tests pass. Accessibility and graphics-hardware checks are still open |
| [Reference scorer](04_Analysis/README.md) | Python, standard library only, with tests and a simulation | Working. The fictional example is reproducible |
| [Research](03_Research/01_Proposal.md) and [pilot](05_Pilot/) materials | Proposal, evidence review, domain rationale, scoring manual, validation protocol and draft pilot documents | Drafts for review. Nothing here has been tested with couples |

The four ways to do the exercise are independent. Paper needs no computer. The offline assessment needs only a browser. The guided app is the newest and least tested.

## The guided app

The guided app takes two adults through the exercise on one device. Each person answers alone and sees only their own average. Afterwards each decides separately whether to look at a shared summary, and separately again whether to keep a PDF. Answers stay on the device. Ending the session clears the app’s working data. Any PDF you chose to save remains on disk.

One codebase produces a static site and a Windows desktop program. Both run the same Rust session engine: compiled to WebAssembly inside the page for the site, and native behind [Tauri](https://tauri.app) for the desktop program. The interface is Svelte 5 and the artwork is Three.js.

This is a development build. Read [what has been tested](#what-has-been-tested) before relying on it.

### A session, screen by screen

All numbers below belong to the fictional pair in [`fixtures`](fixtures/README.md).

| 1. Each person agrees for themselves | 2. One topic at a time |
| --- | --- |
| ![Consent screen for Partner A with two unchecked confirmations and two equal buttons](docs/screenshots/consent.png) | ![Private answer screen for the first topic with three statements, each rated on a row of buttons from 0 to 10](docs/screenshots/private-answers.png) |
| Nothing is preselected. Each person confirms that they are an adult and taking part by choice. Declining ends the session and no reason is shown. | Three statements rated from 0 to 10, then three optional ratings about the first statement. Every answer can be cleared and any topic can be skipped. Choosing a number never moves the screen on. |

| 3. A private summary | 4. Handing over the device |
| --- | --- |
| ![Private summary showing one person’s own average, their coverage and a list of the twelve topics with an Edit control each](docs/screenshots/private-summary.png) | ![Neutral handoff screen with the sentence “Please pass the device to Partner B” and one button](docs/screenshots/handoff.png) |
| Only the person who answered sees this: their own average and which topics are complete. Any topic can be reopened until the turn is finished. After that, nobody can reopen it. | The first person’s screen is replaced before the device changes hands. This screen carries no answers, counts or hints, and what it receives from the session is two fields: a phase name and a revision number. |

| 5. A private decision about comparing | 6. Two perspectives |
| --- | --- |
| ![Decision screen listing what a shared summary would show and what it never shows, with two equal buttons for yes and no](docs/screenshots/reveal-decision.png) | ![Shared results table with felt emotional closeness, individual averages and matched profile averages for A, B and the pair](docs/screenshots/results.png) |
| Each person decides alone whether to look at a shared summary. The next screen is the same whichever they choose. If either says no, the session ends without saying who declined. | Felt closeness, each person’s own average and the matched profile, with both gap measures named. A value that cannot be calculated is stated in words. It is never shown as zero. |

| 7. Topics and a question to ask | 8. An optional PDF |
| --- | --- |
| ![List of all twelve topics with averages for A and B, midpoint and gap, and a conversation question for the chosen topic](docs/screenshots/topics.png) | ![Report options beside a paper preview. The pair summary is always included and two extras are selected.](docs/screenshots/optional-report.png) |
| All twelve topics in questionnaire order. Choosing one shows its conversation starter. Overall summaries of wishes and guesses sit below, closed until someone opens them. | Finishing without saving is the default. A report starts with the smallest summary and every extra off. Both people privately approve the exact content and folder before one file is written. |

| 9. The saved PDF | 10. A narrow window |
| --- | --- |
| ![One-page PDF titled “Four weeks together” with two summary figures and two small tables](docs/screenshots/report-pdf.png) | ![The private answer screen in a phone-width window, with each rating scale wrapped into two rows](docs/screenshots/narrow.png) |
| The file the desktop program wrote during testing. It is tagged, carries the title as its only metadata and holds no date, path or name. An existing file is never replaced. | The form stacks and each scale wraps into rows of six and five. The artwork steps aside when there is no room for it. |

| 11. The paper route stays in reach | 12. Still art |
| --- | --- |
| ![Manual forms panel offering a blank copy of each form and a table of what to print](docs/screenshots/manual-forms.png) | ![Welcome screen with still art switched on, showing a drawn version of the two ribbons](docs/screenshots/still-art.png) |
| Both blank forms are available from the welcome screen. Opening them needs no name, no permission to share and no session. | Still art replaces the 3D scene with a drawing of the same two ribbons. It is also what appears if 3D graphics cannot start. Reduced-motion settings are respected. |

Each topic has its own setting around the same two ribbons.

![Twelve small views of the two ribbons, one for each topic, each with different surroundings such as stone discs, fins, shelves, floor seams and points of light](docs/screenshots/chapters.png)

The artwork receives a scene name, a topic number and a motion preference, and nothing else. Rating, skipping, revising or leaving a blank cannot change it, and no result moves the ribbons closer together or makes one brighter.

### How a turn stays private

- **Rust owns the session.** The interface holds one six-slot draft for the topic on screen. Both sets of answers, the active role, permissions, rounding and scoring live in the session engine. No command can name whose answers to read.
- **Edits and decisions carry a revision.** A stale or repeated change is rejected, and a late reply is ignored. Either person can end the session at any time.
- **Decisions are private and symmetric.** The first decision leads to the same neutral screen either way. The session never records who declined.
- **Raw answers are short-lived.** They are cleared as soon as the agreed summary exists. The summary carries averages, counts and gaps. It never carries a single answer, or a wish or guess for a single topic.
- **Losing focus covers the screen.** The active view is removed from the page and replaced by a cover until someone continues or ends the session.
- **Answers stay on the device.** The site loads its own files, including the scoring engine. Neither version uploads answers, stores them in browser storage or sends them to analytics. Printing the screen produces a blank page.
- **A PDF needs its own agreement.** Both people approve the same frozen content, paper size and folder. Approvals are used once, also when a save fails.

These measures cannot check who is holding the device, stop someone watching or photographing the screen, or remove traces kept by the operating system. A midpoint can reveal a partner’s score to someone who knows their own. The app says so before anyone answers. If someone fears a reaction, do not use the shared exercise.

### Install it on Windows

Choose one of the two downloads in the [v0.1.0 prerelease](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/tag/v0.1.0). Both have been tried on Windows 11 only.

| File | Size | What it does |
| --- | --- | --- |
| [`SDCI_0.1.0_x64-setup.exe`](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/download/v0.1.0/SDCI_0.1.0_x64-setup.exe) | 301.4 MB | Installs for the current user with a Start menu entry and an uninstaller. Includes the WebView2 runtime for offline installation. |
| [`sdci-desktop.exe`](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/download/v0.1.0/sdci-desktop.exe) | 7.3 MB | Runs directly. Requires the [Microsoft WebView2 runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). |

Neither file is signed. Windows may show an unknown-publisher warning. Before running a file, open PowerShell in the download folder and use the command for that file. Compare the result with the [published SHA-256 checksums](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/tag/v0.1.0).

```powershell
Get-FileHash -Algorithm SHA256 .\SDCI_0.1.0_x64-setup.exe
Get-FileHash -Algorithm SHA256 .\sdci-desktop.exe
```

The installed app is listed as **SDCI**. Its window title says nothing more, on purpose.

### Run it from source

You need Node.js 24 and Rust. The Rust toolchain, including the WebAssembly target, is pinned in [`rust-toolchain.toml`](rust-toolchain.toml) and installs itself on first use.

```sh
cd apps/desktop
npm ci
npm run dev
```

Open `http://localhost:5174`. For the desktop program, use the Tauri command line from the same folder.

```sh
npm run tauri -- dev
npm run tauri -- build
```

`npm run build` writes the static site to `apps/desktop/dist`. `npm run tauri -- build` writes the portable program to `target/release/sdci-desktop.exe` and the installer to `target/release/bundle/nsis`. The [app README](apps/desktop/README.md) covers the checks, the layout of the code and the decisions behind it.

### How it is built

| Path | Responsibility |
| --- | --- |
| [`crates/sdci-core`](crates/sdci-core) | Checked ratings, exact fractions, scoring and display rounding. No I/O |
| [`crates/sdci-session`](crates/sdci-session) | The one session: phases, revision checks, private decisions and the report attempt. Chooses what each screen may receive |
| [`crates/sdci-report`](crates/sdci-report) | Lays out one approved report as a tagged PDF, in memory |
| [`crates/sdci-wasm`](crates/sdci-wasm) | The site’s binding to the same session |
| [`apps/desktop/src-tauri`](apps/desktop/src-tauri) | The desktop shell: commands, the folder picker and file writes |
| [`apps/desktop/src`](apps/desktop/src) | The Svelte interface and the Three.js scene |

The Rust scoring is a port of the [Python reference](04_Analysis/sdci.py) and is compared with it on 97 synthetic answer sets, field by field. Question wording comes from the same [item bank](02_Forms/Item_Bank.json) as the paper forms, and the build stops if that file changes shape.

### What has been tested

| Check | Result |
| --- | --- |
| Rust tests across five crates | 95 passing |
| Parity with the Python reference | 97 synthetic answer sets, 89 fields each, in display and exact modes |
| Interface tests, driving the real engine through WebAssembly | 19 passing |
| A full fictional session in the site and in the desktop program | Reached the published result: 8.17, 8.06 and 8.11 |
| The desktop program’s folder picker, PDF save and blank-form save | Clicked through on a real disk. Nothing was ever replaced |
| The Windows installer | Silent install, a short session in the installed copy, then silent uninstall. Nothing was left behind |

Not yet done: a screen-reader pass, 200% and 400% zoom, high contrast, frame rates on integrated graphics, a printed page, the installer’s own screens, code signing, and any run on a clean or offline Windows profile. The [app README](apps/desktop/README.md#tested-here-and-not-yet-tested) has the full record.

## Use the manual forms without an app

For the paper exercise, you need only the [two blank forms](02_Forms/README.md), a pencil and a calculator. Both PDFs work independently of GitHub and the apps.

1. Choose the same four weeks. Assign A and B in either order. Print the five-page personal questionnaire twice, or save a separate blank copy for each person before filling it in.
2. Work privately. Use a whole number from 0 to 10. Leave any answer blank to skip it. Use 0 only for an actual rating of zero.
3. Print **page 2 of the scoring guide twice**. Each person transfers their first three ratings in each section and computes a personal average. You can stop here and keep it private.
4. If you both want to compare, use **page 3** together. Transfer only the section sums you both agree to share. **Page 4** is optional and involves more disclosure. **Page 5** offers conversation starters even without scores.
5. Decide what to keep. A filled form is a private record. Never save your answers over a repository template or upload them to an issue.

The fillable questionnaire accepts typed entries. Check the range yourself. It does not calculate scores or send answers anywhere. A PDF viewer may store local copies. The paper guide has spaces for handwriting. [See a hand calculation](02_Forms/README.md#check-the-arithmetic).

## Use the offline assessment

Extract the ZIP with its folders intact. Open `01_Assessment/SDCI.html` in a current desktop browser with JavaScript enabled. Opening the source on a repository page will only show the code. There is no install, server, account or automatic save.

- **Begin together** takes one person through all twelve topics, offers a private review, then covers the first person’s answers for the handoff. The second person follows the same steps. Both people choose whether to compare.
- **Answer alone** lets each person work separately and optionally save an unencrypted JSON file. **Combine files** reads two saved files from the same four weeks. For a practice run, import the fictional files for [A](fixtures/Fictional_A_v0.1.json) and [B](fixtures/Fictional_B_v0.1.json).
- **View example** opens the worked report. To finish a real session, use **Clear & finish**. Reloading loses unsaved entries. Clearing the page cannot recall files or printouts.

**What sharing reveals.** The shared browser report displays both personal averages, topic scores and comparisons. Expanding its detail section reveals first-statement ratings, wishes and guesses. **Print or save report** uses the browser print dialog. Inspect the preview before saving. **Export raw CSV** includes every answer. A JSON file contains one person’s raw answers. These files are readable by anyone with access. The [guided app](#the-guided-app) uses a narrower reporting policy.

A shared computer cannot verify who is answering or prevent someone inspecting the page. Checkboxes record choices within the interface. Never pressure a partner to complete, compare or save anything. If someone fears a reaction, stop the shared exercise. A midpoint can reveal another person’s rating to someone who knows their own.

## What the twelve topics cover

| # | Topic | # | Topic |
| --- | --- | --- | --- |
| 01 | Felt emotional closeness | 07 | Conflict repair |
| 02 | Intellectual connection | 08 | Reciprocity |
| 03 | Emotional safety | 09 | Autonomy |
| 04 | Feeling understood | 10 | Shared direction |
| 05 | Shared everyday life | 11 | Adapting to strain |
| 06 | Romantic and physical connection | 12 | Sharing my inner life |

Each partner has 36 experience statements and up to 36 optional ratings. For each statement, ask how true it was over the agreed period. **0** means not at all true, **5** partly true and **10** completely true. Use any whole number in between. Skip the repair section if no disagreement occurred. Skip adapting to strain if there was no strain or disruption.

Three optional ratings refer only to the **first statement** of each topic. How true did I want it to be? How would my partner rate their own experience? How true would they want it to be? Each guess is compared with the other person’s corresponding report. Accurate guesses can reflect shared preferences or chance. These responses never affect the couple average.

The [item bank](02_Forms/Item_Bank.json) contains the ordered wording, notes and conversation prompts. See the [rationale for each domain](03_Research/03_Domain_Rationale.md) for the evidence, assumptions and potential sources of bias.

## How the scoring works

| Result | Calculation | Minimum information |
| --- | --- | --- |
| Personal topic score | Mean of a person’s three experience ratings | All three in that topic |
| Felt closeness | Topic 1 for A and B, with midpoint if both are available | Independent of the broader profile |
| Individual average | Mean of that person’s complete topic scores | 9 of their own 12 topics |
| Matched A and B averages | Recalculate each mean using only the same shared complete topics | 9 shared topics |
| Couple profile | Midpoint of the two unrounded matched averages | 9 shared topics |
| Difference of averages | Absolute difference of the two matched averages | 9 shared topics |
| Average gap within topics | Average of absolute A–B differences on shared topics | 9 shared topics |
| Wishes and guesses | Signed wish gap, absolute mismatch or prediction error, and match out of 10 where applicable | 9 usable first-statement pairs for each comparison separately |

A blank stays missing. Include counts. Keep the full precision until the final display, then round to two decimals with halves away from zero. If too few topics overlap, show available topic scores and withhold the matched summary. A partner’s omissions never change the other person’s own average.

Read emotional safety and respect for boundaries separately. A higher number is not always someone’s goal. A person may be happy with more privacy. Ask what a topic meant to them. The [scoring manual](03_Research/04_Scoring_Manual.md) explains the formulas, alternatives and assumptions.

### A fictional result

| Measure | A | B | Couple |
| --- | ---: | ---: | ---: |
| Felt emotional closeness | 8.67 | 8.00 | 8.33 |
| Individual average | 8.17 | 8.06 | — |
| Matched average across all 12 topics | 8.17 | 8.06 | 8.11 |

The couple score is **584 ÷ 72 = 8.11** after rounding. The matched averages differ by only **0.11**, while the average gap within topics is **0.83**. Their largest difference is in sharing their inner lives. A reports 8.33 and B reports 6.67. One useful question from that section is “Is there something about your week you would enjoy telling me if I just listened?”

## What the research supports

The starting point was the idea that a couple could sum up their relationship with a single number. The [original Relationship Closeness Inventory](https://doi.org/10.1037/0022-3514.57.5.792) addresses interdependence through time, activity diversity and influence. The SDCI uses newly written items and a different scoring model. Its 0–10 profile cannot be converted into the original score.

The [narrative review](03_Research/02_Evidence_Review.md) compares the RCI, Inclusion of Other in the Self Scale, Unidimensional Relationship Closeness Scale, PAIR and Couples Satisfaction Index. It explains why perceived closeness, desired closeness, interdependence and satisfaction can tell different stories. The [proposal](03_Research/01_Proposal.md) identifies which interpretations still need testing.

The [sensitivity analysis](04_Analysis/Sensitivity.md) uses 3,000 fictional couples. With 5% independent omission per experience rating in that particular simulation, only 60.4% of couples retained a shared profile. That is a reason to test the nine-topic rule and display coverage. It is not an estimate of how actual couples will respond.

The [prospective validation protocol](03_Research/05_Validation_Protocol.md) separates comprehension, feasibility, measurement, retesting and replication. The [pilot folder](05_Pilot/) includes draft [consent](05_Pilot/01_Consent_and_Withdrawal.md), [interviews](05_Pilot/02_Interview_Guide.md), a [diary](05_Pilot/03_Diary_Instructions.md) and [preregistration worksheet](05_Pilot/04_Preregistration.md). These require review and completion before recruitment. The home exercise and a confidential research study have different disclosure rules.

## Reproduce the scores

From the repository root, run the following with Python 3.10 or newer. The reference scorer uses only the standard library. On Windows, `py -3` can replace `python`.

```sh
cd 04_Analysis
python -B sdci.py Example.csv
python -B sdci.py Example.csv --exact
python -B -m unittest -v
python -B simulate.py
```

With Node.js also installed, run the optional browser-logic checks from the same directory.

```sh
python -B Checks/check_parity.py
node Checks/check_flow.cjs
```

The checks compare 82 fields across 276 answer sets and simulate the main interactions in memory. They do not test browser rendering, accessibility hardware, PDF printer drivers or a native application. See [contribution and verification guidance](CONTRIBUTING.md) before changing the instrument.

The guided app has its own checks, listed in [its README](apps/desktop/README.md#checks). They need Rust and Node.js.

## Repository layout

```text
01_Assessment/     Offline assessment, one HTML file
02_Forms/          Blank paper forms and the ordered item bank
03_Research/       Proposal, evidence review, domain rationale, scoring manual, protocol, handbook
04_Analysis/       Python reference scorer, tests, simulation and the fictional example
05_Pilot/          Draft consent, interview, diary and preregistration materials
apps/desktop/      Guided app: Svelte interface and Tauri desktop shell
crates/            Rust: scoring core, session engine, PDF report, browser binding
fixtures/          Fictional answer files, the answer-file schema and parity cases
docs/              Screenshots, release notes and the release checklist
```

The numbered folders are the instrument, in reading order. Their paths are part of the published record, so they stay where they are. The code follows the usual Cargo and npm conventions and sits beside them. Everything used only for testing lives in [`fixtures`](fixtures/README.md), and every file there is invented.

## Status and known limits

- **The instrument is unvalidated.** See the evidence status above. Nothing here is a norm, a diagnosis or a prediction.
- **The guided app is a development build.** It has been run on one Windows 11 computer. The installer and the portable program are unsigned, and the accessibility checks have not been done.
- **The site has only been run locally.** It is a static build with a strict content security policy, but nobody has hosted it yet.
- **Reuse is open.** The software is under MIT and everything else under CC BY 4.0. See [Publication and reuse](#publication-and-reuse).
- **Version history** is in the [changelog](CHANGELOG.md).

## Contributing and reporting problems

Read the [contribution and verification guidance](CONTRIBUTING.md) before changing the instrument, the wording or the scoring. Reproduce problems with the fictional example. Never put personal answers, diaries, real screenshots or saved reports in an issue, a commit or a log.

Privacy and security problems in the guided app are covered by the [security policy](SECURITY.md).

## Publication and reuse

Keep the two blank PDFs and their links in every release. Publish only blank instruments, fictional examples and reproducible analysis. Never submit personal answers or completed study materials through GitHub.

### License

Copyright © 2026 Aaron Stovall. You may use, copy, change and share everything in this repository, including commercially.

| What | License | What it asks of you |
| --- | --- | --- |
| The software: `apps`, `crates`, the scripts in `04_Analysis`, the code of the offline assessment and the test fixtures | [MIT](LICENSE) | Keep the copyright and permission notice with any copy |
| Everything else: the instrument and its wording, both forms, the research and pilot documents, the documentation and the screenshots | [Creative Commons Attribution 4.0 International](LICENSE-CC-BY-4.0) | Give credit, link to the license and say whether you changed anything |

The question wording stays under CC BY 4.0 wherever it appears, including inside the software.

A suitable credit line is “Stovall Dyadic Closeness Inventory (SDCI) v0.1 by Aaron Stovall, licensed under CC BY 4.0.” If you change the questions, their order, the response scale or the scoring, say so and give your version another name or number. Scores from a changed version cannot be compared with SDCI 0.1.

Permission to reuse is not an endorsement, and it does not change the evidence status above. Third-party components bundled with the guided app, including the two typefaces, keep their own licenses and are listed in the [third-party notices](THIRD_PARTY_NOTICES.md). Check the rights for any external measures separately.

### Citation

Suggested citation for this version — *Aaron Stovall. Stovall Dyadic Closeness Inventory (SDCI). Research prototype v0.1. Questionnaire, scoring reference and validation proposal. 17 December 2026.* [Software release v0.1.0](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/tag/v0.1.0). The same details are in [`CITATION.cff`](CITATION.cff).
