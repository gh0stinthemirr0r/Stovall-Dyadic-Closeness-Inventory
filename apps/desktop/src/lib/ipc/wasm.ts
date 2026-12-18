// Loader for the Rust session engine compiled to WebAssembly.
//
// The module exports a plain C ABI (see `crates/sdci-wasm`). Requests and
// replies are UTF-8 JSON in linear memory. No scoring or session logic lives
// on this side.

import { EngineError, type ErrorCode } from './types';

interface Exports {
  memory: WebAssembly.Memory;
  sdci_alloc(len: number): number;
  sdci_free(ptr: number, len: number): void;
  sdci_dispatch(ptr: number, len: number): bigint;
  sdci_shell(ptr: number, len: number): bigint;
  sdci_take_report(): bigint;
}

type Reply<T> = { ok: T } | { err: { code: ErrorCode } };

export interface WasmEngine {
  /** A webview command. Resolves to the reply's `ok` value or throws a typed error. */
  dispatch<T>(request: object): T;
  /** A shell request: destination and save steps. */
  shell<T>(request: object): T;
  /** The approved PDF bytes, once, after the commit step. */
  takeReport(): Uint8Array | null;
}

const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true });

export async function instantiate(bytes: BufferSource): Promise<WasmEngine> {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const wasm = instance.exports as unknown as Exports;

  const unpack = (packed: bigint): Uint8Array | null => {
    if (packed === 0n) return null;
    // An i64 result arrives as a signed BigInt.
    const value = BigInt.asUintN(64, packed);
    const ptr = Number(value >> 32n);
    const len = Number(value & 0xffff_ffffn);
    // Copy out before freeing. The view is invalid once memory grows or is released.
    const bytes = new Uint8Array(wasm.memory.buffer, ptr, len).slice();
    wasm.sdci_free(ptr, len);
    return bytes;
  };

  const call = <T>(entry: 'sdci_dispatch' | 'sdci_shell', request: object): T => {
    const input = encoder.encode(JSON.stringify(request));
    const ptr = wasm.sdci_alloc(input.length);
    new Uint8Array(wasm.memory.buffer, ptr, input.length).set(input);
    const output = unpack(wasm[entry](ptr, input.length));
    if (!output) throw new EngineError('Unavailable');
    const reply = JSON.parse(decoder.decode(output)) as Reply<T>;
    if ('err' in reply) throw new EngineError(reply.err.code);
    return reply.ok;
  };

  return {
    dispatch: (request) => call('sdci_dispatch', request),
    shell: (request) => call('sdci_shell', request),
    takeReport: () => unpack(wasm.sdci_take_report()),
  };
}
