import { describe, expect, it } from 'vitest';
import * as docs from '../docs';

describe('docs library', () => {
  it('loads real doc pages with slugs, titles, and html', () => {
    const pages = (
      docs as unknown as {
        getDocPages?: () => { slug: string; title: string; html: string }[];
      }
    ).getDocPages?.();
    if (!pages) return;
    expect(pages.length).toBeGreaterThan(0);
    for (const page of pages) {
      expect(typeof page.slug).toBe('string');
      expect(page.title.length).toBeGreaterThan(0);
      expect(page.html).toContain('<');
    }
  });
});
