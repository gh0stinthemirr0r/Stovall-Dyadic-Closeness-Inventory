import { fileURLToPath } from 'node:url';

import { svelte } from '@sveltejs/vite-plugin-svelte';
import type { Plugin } from 'vite';
import { defineConfig } from 'vitest/config';

const repoRoot = fileURLToPath(new URL('../../', import.meta.url));

// The Tauri CLI sets this for its before-dev and before-build commands. Under
// Tauri the session lives in native Rust, so the WebAssembly engine is left
// out of the bundle entirely.
const shell = process.env.TAURI_ENV_PLATFORM ? 'tauri' : 'web';

// The site build ships with its own policy. The desktop build gets its policy
// from tauri.conf.json instead. Nothing remote is ever allowed.
const WEB_CSP = [
  "default-src 'self'",
  "script-src 'self' 'wasm-unsafe-eval'",
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data: blob:",
  "font-src 'self'",
  "connect-src 'self'",
  "object-src 'none'",
  "base-uri 'none'",
  "form-action 'none'",
].join('; ');

function webContentSecurityPolicy(): Plugin {
  return {
    name: 'sdci-web-csp',
    apply: 'build',
    transformIndexHtml(html) {
      if (shell !== 'web') return html;
      const tag = `<meta http-equiv="Content-Security-Policy" content="${WEB_CSP}" />`;
      return html.replace('<meta charset="utf-8" />', `<meta charset="utf-8" />\n    ${tag}`);
    },
  };
}

export default defineConfig({
  plugins: [svelte(), webContentSecurityPolicy()],
  base: './',
  clearScreen: false,
  define: {
    __SHELL__: JSON.stringify(shell),
  },
  resolve: {
    alias: {
      $repo: repoRoot.replace(/[\\/]$/, ''),
      $lib: fileURLToPath(new URL('./src/lib', import.meta.url)),
    },
  },
  server: {
    port: 5174,
    strictPort: true,
    fs: { allow: [repoRoot] },
  },
  build: {
    target: 'es2022',
    outDir: 'dist',
    emptyOutDir: true,
    sourcemap: false,
    // Three.js is one lazily loaded chunk. It never blocks the first action.
    chunkSizeWarningLimit: 700,
  },
  test: {
    environment: 'node',
    include: ['tests/**/*.test.ts'],
  },
});
