// One typed adapter for every engine call. The build decides the transport:
// native Rust through Tauri for the desktop app, the same Rust as WebAssembly
// for the site. The unused transport is not bundled.

import type { Engine } from './types';

export * from './types';

export async function createEngine(): Promise<Engine> {
  if (__SHELL__ === 'tauri') {
    const { createTauriEngine } = await import('./tauri');
    return createTauriEngine();
  }
  const { createWebEngine } = await import('./web');
  return createWebEngine();
}
