// Drives the real session engine (the Rust crates compiled to WebAssembly)
// through the same loader the site uses. Fictional inputs only.

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { beforeEach, describe, expect, it } from 'vitest';

import { type Command, EngineError, IPC_CONTRACT_VERSION, type Row, type ViewDto } from '../src/lib/ipc/types';
import { instantiate, type WasmEngine } from '../src/lib/ipc/wasm';

const wasmPath = fileURLToPath(new URL('../src/lib/ipc/sdci_engine.wasm', import.meta.url));
const fixture = (name: string): Row[] =>
  JSON.parse(readFileSync(fileURLToPath(new URL(`../../../fixtures/${name}`, import.meta.url)), 'utf8')).ratings;

const A = fixture('Fictional_A_v0.1.json');
const B = fixture('Fictional_B_v0.1.json');

let engine: WasmEngine;
let view: ViewDto;

type Unrevised<T> = T extends { expectedRevision: number } ? Omit<T, 'expectedRevision'> : T;

function send(command: Unrevised<Exclude<Command, { cmd: 'move_entry' }>>): ViewDto {
  const full = command.cmd === 'end' ? command : { ...command, expectedRevision: view.revision };
  view = engine.dispatch<ViewDto>(full);
  return view;
}

function turn(rows: Row[]): ViewDto {
  send({ cmd: 'participate', adult: true, voluntary: true });
  rows.forEach((ratings, index) => {
    view = engine.dispatch<ViewDto>({
      cmd: 'move_entry',
      request: {
        expectedRevision: view.revision,
        fromDomain: index + 1,
        ratings,
        destination: index < 11 ? { kind: 'domain', id: index + 2 } : { kind: 'review' },
      },
    });
  });
  return view;
}

function toResults(): ViewDto {
  send({ cmd: 'begin' });
  turn(A);
  send({ cmd: 'finalize' });
  send({ cmd: 'accept_handoff' });
  turn(B);
  send({ cmd: 'finalize' });
  send({ cmd: 'submit_reveal', approve: true });
  send({ cmd: 'accept_handoff' });
  return send({ cmd: 'submit_reveal', approve: true });
}

beforeEach(async () => {
  engine = await instantiate(readFileSync(wasmPath));
  view = engine.dispatch<ViewDto>({ cmd: 'boot' });
});

describe('session engine in WebAssembly', () => {
  it('speaks the contract version the interface expects', () => {
    expect(engine.shell<number>({ cmd: 'contract_version' })).toBe(IPC_CONTRACT_VERSION);
  });

  it('starts empty at the welcome screen', () => {
    expect(view.phase).toBe('Welcome');
    expect(Object.keys(view).sort()).toEqual(['phase', 'revision']);
  });

  it('reproduces the published fictional result', () => {
    const results = toResults();
    if (results.phase !== 'Results') throw new Error(`unexpected phase ${results.phase}`);
    expect(results.results.individual.a.mean).toBe('8.17');
    expect(results.results.individual.b.mean).toBe('8.06');
    expect(results.results.profile.pair).toBe('8.11');
    expect(results.results.feltCloseness.pair).toBe('8.33');
    expect(results.results.profile.meanDomainGap).toBe('0.83');
    expect(results.canExport).toBe(true);
  });

  it('shows the second person nothing from the first', () => {
    send({ cmd: 'begin' });
    turn(A);
    const handoff = send({ cmd: 'finalize' });
    expect(Object.keys(handoff).sort()).toEqual(['phase', 'revision']);
    send({ cmd: 'accept_handoff' });
    const entry = send({ cmd: 'participate', adult: true, voluntary: true });
    if (entry.phase !== 'EntryB') throw new Error(`unexpected phase ${entry.phase}`);
    expect(entry.ratings).toEqual([null, null, null, null, null, null]);
    expect(JSON.stringify(entry)).not.toMatch(/[1-9]\d*,\d/);
  });

  it('rejects a stale revision with a typed error and changes nothing', () => {
    const before = view.revision;
    send({ cmd: 'begin' });
    expect(() => engine.dispatch({ cmd: 'begin', expectedRevision: before })).toThrowError(EngineError);
    try {
      engine.dispatch({ cmd: 'participate', expectedRevision: before, adult: true, voluntary: true });
    } catch (error) {
      expect((error as EngineError).code).toBe('StaleRevision');
    }
    expect(view.phase).toBe('ConsentA');
  });

  it('refuses ratings outside 0 to 10 before they reach the session', () => {
    send({ cmd: 'begin' });
    send({ cmd: 'participate', adult: true, voluntary: true });
    const bad = {
      cmd: 'move_entry',
      request: {
        expectedRevision: view.revision,
        fromDomain: 1,
        ratings: [11, 0, 0, null, null, null],
        destination: { kind: 'review' },
      },
    };
    expect(() => engine.dispatch(bad)).toThrowError(/InvalidInput/);
  });

  it('ends without a reason when either person declines the reveal', () => {
    send({ cmd: 'begin' });
    turn(A);
    send({ cmd: 'finalize' });
    send({ cmd: 'accept_handoff' });
    turn(B);
    send({ cmd: 'finalize' });
    const first = send({ cmd: 'submit_reveal', approve: false });
    expect(first).toMatchObject({ phase: 'RevealConsent', step: 'pass', partner: 'A' });
    send({ cmd: 'accept_handoff' });
    const ended = send({ cmd: 'submit_reveal', approve: true });
    expect(Object.keys(ended).sort()).toEqual(['phase', 'revision']);
    expect(ended.phase).toBe('Ended');
  });

  it('releases the approved PDF once, with no date metadata', () => {
    toResults();
    send({ cmd: 'propose_export' });
    send({ cmd: 'set_export_scope', partnerAverages: true, domains: [2, 12], paper: 'A4' });
    view = engine.shell<ViewDto>({
      cmd: 'set_destination',
      expectedRevision: view.revision,
      displayPath: 'Private',
      fileName: 'Summary.pdf',
    });
    send({ cmd: 'freeze_proposal' });
    const vote = { agree: true, ackPartnerAverages: true, ackDomains: [2, 12] };
    for (let person = 0; person < 2; person += 1) {
      send({ cmd: 'accept_handoff' });
      send({ cmd: 'submit_export_vote', vote });
    }
    expect(view).toMatchObject({ phase: 'ExportConsent', export: { step: 'ready' } });

    expect(engine.takeReport()).toBeNull();
    engine.shell({ cmd: 'begin_save', expectedRevision: view.revision });
    expect(engine.takeReport()).toBeNull();
    engine.shell({ cmd: 'commit_save' });
    const bytes = engine.takeReport();
    expect(bytes).not.toBeNull();
    const text = new TextDecoder('latin1').decode(bytes!);
    expect(text.startsWith('%PDF-')).toBe(true);
    expect(text).not.toMatch(/CreationDate|ModDate/);
    expect(engine.takeReport()).toBeNull();

    const done = engine.shell<ViewDto>({ cmd: 'finish_save', outcome: 'saved' });
    expect(done).toMatchObject({ phase: 'Results', notice: 'pdfSaved' });
  });

  it('discards everything on end and on a fresh boot', () => {
    toResults();
    expect(send({ cmd: 'end' }).phase).toBe('Ended');
    const fresh = engine.dispatch<ViewDto>({ cmd: 'boot' });
    expect(fresh.phase).toBe('Welcome');
    expect(fresh.revision).toBeGreaterThan(view.revision);
  });
});
