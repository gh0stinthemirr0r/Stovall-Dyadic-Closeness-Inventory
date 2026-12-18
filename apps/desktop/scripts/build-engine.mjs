// Builds the Rust session engine for the browser and copies it next to its
// loader. Cargo decides what is out of date, so this is quick when nothing
// changed. Under the Tauri CLI the engine is native and this step is skipped.

import { spawnSync } from 'node:child_process';
import { copyFileSync, mkdirSync, statSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(here, '../../..');
const built = resolve(repoRoot, 'target/wasm32-unknown-unknown/release/sdci_wasm.wasm');
const target = resolve(here, '../src/lib/ipc/sdci_engine.wasm');

if (process.env.TAURI_ENV_PLATFORM) {
  console.log('[engine] Tauri build: the session runs in native Rust. Skipping WebAssembly.');
  process.exit(0);
}

const cargo = spawnSync(
  'cargo',
  ['build', '--package', 'sdci-wasm', '--target', 'wasm32-unknown-unknown', '--release', '--locked'],
  { cwd: repoRoot, stdio: 'inherit' },
);
if (cargo.status !== 0) {
  console.error('[engine] cargo build failed. Is the wasm32-unknown-unknown target installed?');
  process.exit(cargo.status ?? 1);
}

mkdirSync(dirname(target), { recursive: true });
copyFileSync(built, target);
console.log(`[engine] ${Math.round(statSync(target).size / 1024)} kB → src/lib/ipc/sdci_engine.wasm`);
