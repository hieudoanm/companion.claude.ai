import { describe, expect, it } from 'vitest';

import { isClaudeUrl } from '@/features/usage-widget/pages';

describe('isClaudeUrl', () => {
  it('matches claude.ai and subdomains', () => {
    expect(isClaudeUrl('https://claude.ai/chat/abc')).toBe(true);
    expect(isClaudeUrl('https://claude.ai/')).toBe(true);
    expect(isClaudeUrl('https://www.claude.ai/new')).toBe(true);
  });

  it('rejects other hosts and invalid URLs', () => {
    expect(isClaudeUrl('https://example.com/')).toBe(false);
    expect(isClaudeUrl('https://notclaude.ai/')).toBe(false);
    expect(isClaudeUrl('https://claude.ai.evil.com/')).toBe(false);
    expect(isClaudeUrl('not a url')).toBe(false);
  });
});
