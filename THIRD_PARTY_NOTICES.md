# Third-party notices

The project's own work is under MIT and CC BY 4.0, as the [README](README.md#license) sets out. The components below keep their own licenses. See the [collected license texts](THIRD_PARTY_LICENSES.txt) and the versions pinned in [Cargo.lock](Cargo.lock) and [package-lock.json](apps/desktop/package-lock.json).

The instrument, the forms, the research documents and the Python reference scorer use no third-party components. Everything here concerns the guided app.

## Typefaces

Both typefaces are embedded in the site, in the desktop program and in every PDF the app writes.

| Typeface | Copyright | License | Where |
| --- | --- | --- | --- |
| Lora | The Lora Project Authors, with Reserved Font Name "Lora" | SIL Open Font License 1.1 | [`crates/sdci-report/fonts/LICENSE-Lora.txt`](crates/sdci-report/fonts/LICENSE-Lora.txt) |
| DM Sans | The DM Sans Project Authors | SIL Open Font License 1.1 | [`crates/sdci-report/fonts/LICENSE-DMSans.txt`](crates/sdci-report/fonts/LICENSE-DMSans.txt) |

The interface loads them from the `@fontsource/lora` and `@fontsource/dm-sans` packages. The PDF renderer uses TrueType files unwrapped from those packages by [`convert_woff.py`](crates/sdci-report/fonts/convert_woff.py), and embeds only the glyphs a document uses. Lora declares a Reserved Font Name. Embedding a font in a document is the ordinary case under the Open Font License, but the subsetting has not had a legal review.

## Libraries shipped in the built app

| Component | Version | License | Shipped in |
| --- | --- | --- | --- |
| Svelte | 5.61.1 | MIT | Site and desktop |
| three.js | 0.187.0 | MIT | Site and desktop |
| @tauri-apps/api | 2.13.0 | Apache-2.0 OR MIT | Desktop |
| Tauri | 2.13.1 | Apache-2.0 OR MIT | Desktop |
| tauri-plugin-dialog | 2.9.0 | Apache-2.0 OR MIT | Desktop |
| serde | 1.0.230 | MIT OR Apache-2.0 | Site and desktop |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | Site and desktop |
| pdf-writer | 0.16.0 | MIT OR Apache-2.0 | Site and desktop |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | Site and desktop |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Site and desktop |

The desktop program uses Microsoft Edge WebView2. The Windows setup file includes the unmodified x64 Evergreen Standalone Installer fetched by the Tauri bundler. Microsoft supplies the [WebView2 runtime and its license terms](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). The portable program requires an existing runtime.

## Everything else in the lock files

`Cargo.lock` names 387 third-party crates. Most reach the desktop program through Tauri.

| License expression | Crates |
| --- | ---: |
| MIT OR Apache-2.0, in its various spellings | 220 |
| MIT | 95 |
| Unicode-3.0 | 18 |
| Zlib OR Apache-2.0 OR MIT | 16 |
| MPL-2.0 | 5 |
| Other expressions that include a permissive option | 33 |

The build uses five unmodified crates under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/). Download their corresponding source archives from crates.io using the links below.

- [cssparser 0.38.0](https://crates.io/api/v1/crates/cssparser/0.38.0/download)
- [cssparser-macros 0.7.1](https://crates.io/api/v1/crates/cssparser-macros/0.7.1/download)
- [dtoa-short 0.3.5](https://crates.io/api/v1/crates/dtoa-short/0.3.5/download)
- [option-ext 0.2.0](https://crates.io/api/v1/crates/option-ext/0.2.0/download)
- [selectors 0.41.0](https://crates.io/api/v1/crates/selectors/0.41.0/download)

`package-lock.json` names 138 npm packages. Apart from the runtime packages in the table above, they are build and test tools and are not shipped: 82 MIT, 27 Apache-2.0, 13 Apache-2.0 OR MIT, 12 MPL-2.0, 2 OFL-1.1, 1 ISC and 1 BSD-3-Clause.

## Regenerating the lists

```sh
cargo tree --workspace --edges normal,build --prefix none --format "{p} | {l}" | sort -u
cd apps/desktop
npm ls --all --long
```

The counts above came from `cargo metadata` and the npm lock file. They change whenever a lock file changes, so regenerate them for each release.
