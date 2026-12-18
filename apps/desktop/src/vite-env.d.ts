/// <reference types="svelte" />
/// <reference types="vite/client" />

/** Set by the build. `tauri` for the desktop app, `web` for the site. */
declare const __SHELL__: 'tauri' | 'web';

declare module '*.wasm?url' {
  const url: string;
  export default url;
}

declare module '*.pdf?url' {
  const url: string;
  export default url;
}
