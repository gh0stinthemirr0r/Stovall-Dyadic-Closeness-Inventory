// The desktop transport. Every call is one Tauri command. Rust owns the
// session, the destination handle and the write. This side sends typed
// choices and a revision, and renders whatever view comes back.

import { invoke } from '@tauri-apps/api/core';

import {
  type Command,
  type Engine,
  EngineError,
  type ErrorCode,
  IPC_CONTRACT_VERSION,
  type ViewDto,
} from './types';

const CODES: readonly ErrorCode[] = ['StaleRevision', 'InvalidInput', 'WrongPhase', 'Cancelled', 'WriteFailed'];

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    // Rust rejects with `{ code }`. Anything else is treated as unavailable
    // and its text is dropped, never shown or logged.
    const code = (error as { code?: unknown } | null)?.code;
    throw new EngineError(CODES.includes(code as ErrorCode) ? (code as ErrorCode) : 'Unavailable');
  }
}

export async function createTauriEngine(): Promise<Engine> {
  if ((await call<number>('contract_version')) !== IPC_CONTRACT_VERSION) {
    throw new EngineError('Unavailable');
  }
  return {
    shell: 'tauri',
    boot: () => call<ViewDto>('boot'),
    send: (command: Command) => {
      const { cmd, ...args } = command;
      return call<ViewDto>(cmd, args);
    },
    chooseDestination: (expectedRevision: number) => call<ViewDto>('choose_destination', { expectedRevision }),
    saveReport: (expectedRevision: number) => call<ViewDto>('save_report', { expectedRevision }),
    close: () => call<void>('quit'),
  };
}
