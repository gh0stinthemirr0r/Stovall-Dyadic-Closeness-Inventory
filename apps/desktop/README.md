# SDCI guided app

**First implementation · instrument SDCI 0.1 · Rust · Tauri 2 · Svelte 5 · TypeScript · Three.js**

Two adults take separate turns on one device. Each sees only their own average. They decide separately whether to look at a shared summary, and separately again whether to keep a PDF. Answers stay on the device. Any PDF they save remains after the session ends.

[Download the Windows installer or portable app](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/tag/v0.1.0) · [Requirements and checksums](../../README.md#install-it-on-windows)

This folder is the interface. The scoring and session rules live in the Rust crates at the repository root. The same Rust code runs in two shells:

| Shell | How the session runs | Build |
| --- | --- | --- |
| Site | Rust compiled to WebAssembly, inside the page | `npm run build` writes a static site to `dist/` |
| Desktop app | Native Rust behind Tauri commands | `npm run tauri -- build` |

![The private answer screen: the two ribbons and a progress line at the left, three statements with 0 to 10 scales at the right](../../docs/screenshots/private-answers.png)

*The private answer screen, with fictional answers. The [project README](../../README.md#a-session-screen-by-screen) walks through every screen.*

## Run it

You need Node.js 24 and Rust. The Rust toolchain, including the `wasm32-unknown-unknown` target, is pinned in [`rust-toolchain.toml`](../../rust-toolchain.toml) and installs itself on first use.

```sh
cd apps/desktop
npm ci
npm run dev
```

Open `http://localhost:5174`. `npm run dev` first builds the session engine, then starts Vite. To try the flow without entering anything real, type in the fictional answers from [`fixtures`](../../fixtures/README.md).

For the desktop app, the Tauri CLI runs the same front end against native Rust.

```sh
npm run tauri -- dev
npm run tauri -- build
```

The build writes two files under the repository's `target/release` folder.

| File | What it is |
| --- | --- |
| `sdci-desktop.exe` | The portable program, about 7 MB. It needs the WebView2 runtime, which Windows 11 already has. |
| `bundle/nsis/SDCI_0.1.0_x64-setup.exe` | The installer, about 300 MB. It installs for the current user and carries Microsoft's WebView2 runtime, so it works with no internet connection. |

The installer takes a few minutes to pack. Add `--no-bundle` to build only the portable program. The first installer build downloads the packer and the WebView2 runtime into Tauri's cache.

## Checks

Run these from the repository root. The desktop crate embeds `apps/desktop/dist`, so build the front end before the workspace-wide Cargo commands.

```sh
cd apps/desktop
npm ci
npm run build
npm run check
npm run test:ci
cd ../..
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

`python -B fixtures/make_parity_cases.py` regenerates the parity fixture from the [reference scorer](../../04_Analysis/sdci.py). Run it only when the instrument changes.

## Where things live

| Path | Responsibility |
| --- | --- |
| [`crates/sdci-core`](../../crates/sdci-core) | Checked ratings, exact fractions, scoring, display rounding and the narrow report object. No I/O. |
| [`crates/sdci-session`](../../crates/sdci-session) | The one session: phases, revision checks, private votes, the report attempt. Chooses what each phase may show. |
| [`crates/sdci-report`](../../crates/sdci-report) | Lays out one approved report as a tagged PDF, in memory. |
| [`crates/sdci-wasm`](../../crates/sdci-wasm) | The site's binding: a small C ABI over the same session, no bindgen. |
| [`src-tauri`](src-tauri) | Desktop shell: commands, capabilities, the folder picker and exclusive-create writes. |
| [`src/lib/ipc`](src/lib/ipc) | The one typed adapter. Every engine call goes through it. |
| [`src/lib/components`](src/lib/components) | One component per screen state, plus the rating group and dialogs. |
| [`src/lib/scene`](src/lib/scene) | Ribbon geometry, the twelve chapter sets, the WebGL renderer and the still painter. |
| [`fixtures`](../../fixtures/README.md) | Fictional answer files, the answer-file schema and synthetic parity cases. No real responses. |

## How it keeps a turn private

- The interface holds one six-slot draft and nothing else. Rust owns both response sets, the role, permissions, rounding and scoring. A command never names whose answers to read.
- Edits and decisions carry the revision they were issued against. A stale or repeated change is rejected and a late reply is ignored.
- A handoff view is two fields: the phase and a revision. The first person's controls leave the document before it appears.
- The first private decision leads to the same neutral screen either way. The session never records who declined.
- Raw answers are cleared as soon as the agreed summary exists. The summary carries averages, counts and gaps only.
- When the window loses focus, the active view is removed and replaced by a cover.
- The artwork receives a scene name, a chapter number and a motion preference. It cannot see an answer.
- The site fetches its own assets, including the WebAssembly engine. Answers stay out of browser storage, URLs, analytics, logs and network requests. The print path produces a blank page.

These measures cannot check who is holding the device, stop someone watching the screen or remove operating-system traces. The app says so before anyone answers.

## The session, phase by phase

The session engine accepts or rejects every transition. The interface renders whatever view comes back and nothing else.

| Phase | What the screen receives | Where it can go |
| --- | --- | --- |
| Welcome | Nothing about a session | Begin. The privacy panel and the manual forms open without starting |
| Consent, for A then B | The active role | Agree, or decline and end |
| Entry | One topic and its six slots | Any topic of the same person, or their review |
| Review | That person's own coverage and average | Reopen a topic, or finish the turn |
| Handoff | A phase name and a revision | The next person accepts |
| Reveal decision | Whose decision it is | Two approvals open the results. Anything else ends the session |
| Results | The agreed averages, counts and gaps | A report proposal, or finish |
| Report | The proposed content, paper size and folder | Two approvals enable one save. Cancelling returns to the results |
| Ended | Nothing | A fresh, empty session |

End session works from every phase and takes priority over anything in flight.

## Decisions worth knowing

| Area | What was built | Why |
| --- | --- | --- |
| PDF engine | Direct layout with `pdf-writer` and `ttf-parser` | The same renderer runs natively and inside the WebAssembly bundle. `sdci_report::render` is one function and can be replaced. |
| Destination on the site | The browser's folder picker where available, otherwise a download | A page cannot pass a folder path to Rust. The desktop app uses a Rust-owned picker and shows the full path. |
| File names | `Summary.pdf`, then `Summary-02.pdf` and so on | A neutral name with no score, date or identity. A collision is settled before anyone approves. |
| Writes | Create only if nothing is there, then flush and sync | An existing file is never replaced. A failed write removes only its own partial file, or warns that one may remain. |
| Art detail | A standard tier and a finer one with more geometry | A tier that keeps missing its frame budget steps down, ending at still art. |
| Still art | The two ribbons and their floor pools | The twelve topic settings exist in 3D only. |
| Browser binding | A four-function C ABI, no bindgen step | The only build requirement beyond Cargo is the `wasm32-unknown-unknown` target. |

## Tested here, and not yet tested

Recorded on 17 and 18 December 2026 on Windows 11 with Rust 1.98.1, Node.js 24.22 and WebView2 159. All inputs were fictional.

**Automated, all passing.**

| Check | Result |
| --- | --- |
| `cargo test --workspace --locked` | 95 tests in five crates |
| Parity with [`sdci.py`](../../04_Analysis/sdci.py) | 97 synthetic answer sets, 89 fields each, in display and exact modes |
| `npm run test:ci` | 19 tests, driving the real engine through WebAssembly |
| `cargo clippy ... -D warnings`, `cargo fmt --check`, `npm run check` | Clean |
| `npm run build` and `npm run tauri -- build` | Both build, including the installer |

**Run by hand, once each.**

- The site in Chromium: a full two-turn session with the fictional pair, mutual reveal, a report approved by both people and a saved PDF. The numbers matched the [expected result](../../04_Analysis/Example_results.json). The save used an in-memory stand-in for a folder, so the browser's own folder dialog was not exercised.
- The production site build under its content security policy. Every request stayed on the same origin.
- The packaged desktop program, `sdci-desktop.exe`: the same session through the native Tauri commands, up to the shared results and the end screen.
- The desktop program's native dialogs, clicked through on a real disk:
  - **Folder picker.** Cancelling left the proposal unchanged and showed no error. Choosing a folder showed its full path and the file name `Summary.pdf`. Choosing a different folder replaced the first choice. A new attempt started with no folder remembered.
  - **Save PDF.** After both approvals, one file was written. It was byte-identical to the renderer's own sample, its only metadata was the title, and it held no date, path or user name.
  - **Name collision.** A second attempt into the same folder proposed `Summary-02.pdf`. When a file was placed at that name before the save, the app wrote nothing, left that file alone, said so and offered no retry.
  - **Blank forms.** Both forms saved byte-identical to the originals in `02_Forms`, with no session started. Saving again to an existing name, and answering Yes to Windows' own replace prompt, still replaced nothing. Cancelling left nothing behind.
  - **Close.** The end screen's Close button exited the program.
- The privacy cover, End session from the header, the skip confirmation, the manual forms panel, still mode and a 390-pixel-wide layout.
- All twelve chapter scenes and the three sample PDFs were looked at.
- The installer: a silent install into a scratch folder, a short session in the installed copy, and a silent uninstall. The uninstall entry read SDCI 0.1.0 by Aaron Stovall. Afterwards the folder, the entry and the shortcuts were gone. The WebView2 runtime was already present, so the bundled one was not exercised.

**Not yet done.**

- In the desktop program: a network share as the destination, a full disk and a folder without write access. The first is unit-tested. The other two are not exercised at all.
- The installer beyond a silent run: its own screens, a machine without the WebView2 runtime, and a clean or offline Windows profile. Nothing is signed.
- A screen-reader pass, 200% and 400% zoom, forced colors and high contrast.
- Frame-time measurement on integrated graphics, and context loss on real hardware.
- PDF/UA validation, a printed page, and the PDF in viewers other than pdfium and xpdf.
- Component-level interaction tests. The front-end tests cover the engine, the item bank and the geometry, not the Svelte components.

## Distribution

Use the [release checklist](../../docs/RELEASING.md) for future builds.

- The application identifier is `com.aaronstovall.sdci`, set in [`tauri.conf.json`](src-tauri/tauri.conf.json). Windows uses it to recognise the app, so keep it unchanged between versions.
- Neither the installer nor the portable program is signed. Windows shows an unknown-publisher warning until they are.
- The installer redistributes Microsoft's WebView2 runtime. See the [third-party notices](../../THIRD_PARTY_NOTICES.md).
- The app's code is under the [MIT license](../../LICENSE). The question wording it shows is under [CC BY 4.0](../../LICENSE-CC-BY-4.0). The bundled fonts, Lora and DM Sans, are under the SIL Open Font License and their notices are in [`crates/sdci-report/fonts`](../../crates/sdci-report/fonts). The [third-party notices](../../THIRD_PARTY_NOTICES.md) list the rest.
