import { describe, expect, it } from 'vitest';
import { DOC_SECTIONS, sectionLabel } from '../sections';

describe('sectionLabel', () => {
  it('returns the label for a known section', () => {
    const first = DOC_SECTIONS[0];
    expect(sectionLabel(first.id)).toBe(first.label);
  });

  it('falls back to the raw id for unknown sections', () => {
    expect(sectionLabel('nope')).toBe('nope');
  });
});
