import { describe, expect, it } from 'vitest';

import { firstQuestion, topic, TOPIC_COUNT, TOPICS, twoDigits } from '../src/lib/bank';

describe('item bank', () => {
  it('holds twelve ordered topics of three statements', () => {
    expect(TOPICS).toHaveLength(TOPIC_COUNT);
    TOPICS.forEach((entry, index) => {
      expect(entry.id).toBe(index + 1);
      expect(entry.items).toHaveLength(3);
      expect(entry.note.length).toBeGreaterThan(0);
      expect(entry.prompt.length).toBeGreaterThan(0);
    });
    expect(topic(1).name).toBe('Felt emotional closeness');
    expect(topic(12).name).toBe('Sharing my inner life');
  });

  it('keeps the guidance for topics that may not have occurred', () => {
    expect(topic(7).note).toContain('skip this whole section');
    expect(topic(11).note).toContain('skip this whole section');
  });

  it('formats labels', () => {
    expect(twoDigits(1)).toBe('01');
    expect(twoDigits(12)).toBe('12');
    expect(firstQuestion('First? Second?')).toBe('First?');
    expect(() => topic(13)).toThrow(RangeError);
  });
});
