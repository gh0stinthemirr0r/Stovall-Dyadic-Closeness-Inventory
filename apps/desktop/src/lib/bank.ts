// The canonical item bank: question order, wording, notes and conversation
// prompts. Imported from the same file the Rust core checks at build time.

import raw from '$repo/02_Forms/Item_Bank.json';

export interface Topic {
  /** 1 through 12, frozen for SDCI 0.1. */
  id: number;
  name: string;
  items: [string, string, string];
  note: string;
  prompt: string;
}

export const TOPIC_COUNT = 12;

export const TOPICS: readonly Topic[] = (raw as Omit<Topic, 'id'>[]).map((entry, index) => ({
  id: index + 1,
  ...entry,
}));

if (TOPICS.length !== TOPIC_COUNT || TOPICS.some((topic) => topic.items.length !== 3)) {
  throw new Error('The item bank must hold twelve topics of three statements.');
}

export function topic(id: number): Topic {
  const found = TOPICS[id - 1];
  if (!found) throw new RangeError('Topic out of range');
  return found;
}

export function twoDigits(n: number): string {
  return String(n).padStart(2, '0');
}

/** The first question of a prompt, for places that show one line. */
export function firstQuestion(prompt: string): string {
  const end = prompt.indexOf('?');
  return end === -1 ? prompt : prompt.slice(0, end + 1);
}
