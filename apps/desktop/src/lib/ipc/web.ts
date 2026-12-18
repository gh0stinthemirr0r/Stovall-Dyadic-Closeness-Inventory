// The site's shell. The session engine is the same Rust code as the desktop
// app, running as WebAssembly in this page. Nothing is sent anywhere.
//
// A browser cannot hand a folder path to Rust, so this module plays the part
// the Tauri shell plays natively: it asks for a folder, keeps the handle here,
// and writes the approved bytes exactly once.

import engineUrl from './sdci_engine.wasm?url';
import {
  type Command,
  type Engine,
  EngineError,
  IPC_CONTRACT_VERSION,
  type ViewDto,
} from './types';
import { instantiate, type WasmEngine } from './wasm';

const FILE_NAMES = ['Summary.pdf', ...Array.from({ length: 98 }, (_, i) => `Summary-${String(i + 2).padStart(2, '0')}.pdf`)];
const DOWNLOADS_LABEL = 'Your browser’s downloads folder';

interface Destination {
  attempt: number;
  directory: FileSystemDirectoryHandle | null;
  fileName: string;
}

type DirectoryPicker = (options?: { mode?: 'read' | 'readwrite'; id?: string }) => Promise<FileSystemDirectoryHandle>;

async function exists(directory: FileSystemDirectoryHandle, name: string): Promise<boolean> {
  try {
    await directory.getFileHandle(name);
    return true;
  } catch (error) {
    if (error instanceof DOMException && error.name === 'NotFoundError') return false;
    throw error;
  }
}

function download(bytes: Uint8Array, fileName: string): void {
  const url = URL.createObjectURL(new Blob([bytes.slice()], { type: 'application/pdf' }));
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = fileName;
  anchor.rel = 'noopener';
  document.body.append(anchor);
  anchor.click();
  anchor.remove();
  // Give the browser a moment to start the download before releasing the bytes.
  setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

export async function createWebEngine(): Promise<Engine> {
  let wasm: WasmEngine;
  let destination: Destination | null = null;
  let attempts = 0;

  const load = async () => {
    const response = await fetch(engineUrl);
    if (!response.ok) throw new EngineError('Unavailable');
    const engine = await instantiate(await response.arrayBuffer());
    if (engine.shell<number>({ cmd: 'contract_version' }) !== IPC_CONTRACT_VERSION) {
      throw new EngineError('Unavailable');
    }
    return engine;
  };
  wasm = await load();

  /**
   * A trap inside the module leaves it in an unknown state. Replace it with a
   * fresh instance, which starts from an empty session, and report failure.
   */
  const guarded = async <T>(action: () => T): Promise<T> => {
    try {
      return action();
    } catch (error) {
      if (error instanceof EngineError) throw error;
      destination = null;
      wasm = await load();
      throw new EngineError('Unavailable');
    }
  };

  return {
    shell: 'web',

    boot: () => {
      destination = null;
      return guarded(() => wasm.dispatch<ViewDto>({ cmd: 'boot' }));
    },

    send: async (command: Command) => {
      const view = await guarded(() => wasm.dispatch<ViewDto>(command));
      if (view.phase !== 'ExportConsent') destination = null;
      if (command.cmd === 'propose_export') {
        attempts += 1;
        destination = null;
      }
      return view;
    },

    chooseDestination: async (expectedRevision: number) => {
      const attempt = attempts;
      const picker = (window as unknown as { showDirectoryPicker?: DirectoryPicker }).showDirectoryPicker;
      let directory: FileSystemDirectoryHandle | null = null;
      let fileName = FILE_NAMES[0]!;
      if (picker) {
        try {
          directory = await picker.call(window, { mode: 'readwrite', id: 'sdci-summary' });
        } catch (error) {
          if (error instanceof DOMException && error.name === 'AbortError') throw new EngineError('Cancelled');
          throw new EngineError('WriteFailed');
        }
        // Offer the next free name before anyone approves. Never overwrite.
        let free: string | undefined;
        for (const candidate of FILE_NAMES) {
          if (!(await exists(directory, candidate))) {
            free = candidate;
            break;
          }
        }
        if (!free) throw new EngineError('WriteFailed');
        fileName = free;
      }
      // A late answer from the picker must still belong to the open attempt.
      if (attempt !== attempts) throw new EngineError('StaleRevision');
      const displayPath = directory ? directory.name : DOWNLOADS_LABEL;
      const view = await guarded(() =>
        wasm.shell<ViewDto>({ cmd: 'set_destination', expectedRevision, displayPath, fileName }),
      );
      destination = { attempt, directory, fileName };
      return view;
    },

    saveReport: async (expectedRevision: number) => {
      const target = destination;
      await guarded(() => wasm.shell<ViewDto>({ cmd: 'begin_save', expectedRevision }));
      if (!target || target.attempt !== attempts) {
        return guarded(() => wasm.shell<ViewDto>({ cmd: 'finish_save', outcome: 'failed' }));
      }
      // The last check before bytes leave the engine. Fails if anyone cancelled.
      await guarded(() => wasm.shell<ViewDto>({ cmd: 'commit_save' }));
      const bytes = await guarded(() => wasm.takeReport());
      let outcome: 'saved' | 'failed' | 'failedMaybePartial' = 'failed';
      if (bytes) {
        if (target.directory) {
          let created = false;
          try {
            // A later collision needs a fresh attempt. Never replace a file.
            if (!(await exists(target.directory, target.fileName))) {
              const file = await target.directory.getFileHandle(target.fileName, { create: true });
              created = true;
              const writable = await file.createWritable();
              await writable.write(bytes.slice());
              await writable.close();
              outcome = 'saved';
            }
          } catch {
            outcome = created ? 'failedMaybePartial' : 'failed';
          }
        } else {
          download(bytes, target.fileName);
          outcome = 'saved';
        }
        bytes.fill(0);
      }
      destination = null;
      return guarded(() => wasm.shell<ViewDto>({ cmd: 'finish_save', outcome }));
    },
  };
}
