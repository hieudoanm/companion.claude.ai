import { describe, expect, it } from 'vitest';

import { ENABLED_KEY } from '@/shared/messages';

describe('message constants', () => {
  it('keeps the storage key stable', () => {
    expect(ENABLED_KEY).toBe('enabled');
  });
});
