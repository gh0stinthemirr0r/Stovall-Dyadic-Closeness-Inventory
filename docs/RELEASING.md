# Release checklist

Use this checklist for each [GitHub release](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases). Commands and filenames use [v0.1.0](https://github.com/gh0stinthemirr0r/Stovall-Dyadic-Closeness-Inventory/releases/tag/v0.1.0) as the example. Substitute the new version and keep published tags intact.

## 1. Confirm release details

- The instrument and the app have separate versions. Instrument 0.1 is dated 17 December 2026. The first app prerelease is 0.1.0.
- Credit Aaron Stovall in the [README](../README.md) and [citation](../CITATION.cff). The software uses [MIT](../LICENSE) and the instrument and documentation use [CC BY 4.0](../LICENSE-CC-BY-4.0).
- Keep the Windows identifier `com.aaronstovall.sdci` stable between versions.
- The two Windows builds for 0.1.0 are unsigned. State the signing status and Windows test coverage in each release.
- Review the [third-party notices](../THIRD_PARTY_NOTICES.md) and [license texts](../THIRD_PARTY_LICENSES.txt) for changes to dependencies, fonts, WebView2 and source download links.

## 2. Check the release candidate

Run every check from a clean state. All inputs are fictional.

```sh
cd 04_Analysis
python -B -m unittest -v
python -B sdci.py Example.csv
python -B Checks/check_parity.py
node Checks/check_flow.cjs
cd ../apps/desktop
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

Then confirm what will be published.

- [ ] Both blank PDFs are in `02_Forms` and open from the README.
- [ ] No filled form, saved report, diary or real answer file is anywhere in the folder. The [ignore rules](../.gitignore) leave out `private/`, `responses/`, the usual answer file names and every PDF except the three named ones. They cannot protect a file saved over a tracked one.
- [ ] Version and date agree across the README, the changelog and the forms.
- [ ] Screenshots in `docs/screenshots` show the fictional pair only. Retake them with the desktop program if the interface changes.

## 3. Build the program files

Use the release candidate's sources and lock files. From the repository root on Windows, run the following.

```sh
cd apps/desktop
npm ci
npm run tauri -- build
```

- [ ] `target/release/bundle/nsis/SDCI_0.1.0_x64-setup.exe` exists, about 300 MB.
- [ ] `target/release/sdci-desktop.exe` exists, about 7 MB.
- [ ] Install from the installer, run a fictional session, then uninstall. Do it on a second machine if you can, ideally one that is offline.
- [ ] Compute both checksums and paste them into the release notes.

```powershell
Get-FileHash -Algorithm SHA256 ../../target/release/bundle/nsis/SDCI_0.1.0_x64-setup.exe, ../../target/release/sdci-desktop.exe
```

## 4. Tag the release

- [ ] Update download links, the [changelog](../CHANGELOG.md), the [citation](../CITATION.cff) and the release notes before tagging.
- [ ] Review the staged files and commit. Keep compiled executables out of Git.
- [ ] Push to `main` and verify the [checks workflow](../.github/workflows/checks.yml) passes for that commit.
- [ ] Create an annotated version tag on the checked commit and push the tag to `origin`.

## 5. Publish the release

- [ ] On GitHub, draft a release from the tag `v0.1.0`. Paste [`docs/release-notes/v0.1.0.md`](release-notes/v0.1.0.md) as the description.
- [ ] Attach the installer and the portable program. The source archive is added by GitHub.
- [ ] Mark it as a pre-release. The instrument is a research prototype and the guided app is a development build.
- [ ] Verify that the uploaded file sizes and SHA-256 digests match the tested files.

## 6. After publishing

- [ ] Verify that private vulnerability reporting is enabled as described in the [security policy](../SECURITY.md).
- [ ] Open the README on GitHub and follow every link. Paths are case-sensitive there.
- [ ] Download the source archive from the release, extract it into an empty folder and repeat the example and the scoring tests.

## What is still open in the guided app

None of this blocks the release, as long as the README and the release notes keep saying so.

- A screen-reader pass, 200% and 400% zoom, forced colors and high contrast.
- Frame times on integrated graphics, and loss of the graphics context on real hardware.
- A printed page, PDF/UA validation and the PDF in more viewers.
- A network share, a full disk and a read-only folder as the report destination.
- The installer on a clean, offline Windows profile and on a machine without the WebView2 runtime. Its own screens have not been clicked through.
- Code signing.
- Interaction tests for the Svelte components.
