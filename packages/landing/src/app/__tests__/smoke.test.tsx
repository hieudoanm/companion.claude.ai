import { renderToStaticMarkup } from 'react-dom/server';
import type { ReactElement } from 'react';
import { describe, expect, it, vi } from 'vitest';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

async function renderPage(
  page: (props: never) => unknown,
  props: Record<string, unknown>
): Promise<string> {
  const result = await (page as (p: unknown) => unknown)(props);
  return renderToStaticMarkup(result as ReactElement);
}

describe('docs/[[...slug]] page', () => {
  it('renders without crashing', async () => {
    const mod = await import('../docs/[[...slug]]/page');
    const params =
      typeof mod.generateStaticParams === 'function'
        ? await mod.generateStaticParams()
        : [{}];
    const first = params[0] ?? {};
    const props = {
      params: Promise.resolve(first),
      searchParams: Promise.resolve({}),
    };
    const html = await renderPage(mod.default, props as never);
    expect(html.length).toBeGreaterThan(0);
  });
  it('generates metadata', async () => {
    const mod = await import('../docs/[[...slug]]/page');
    const params = await mod.generateStaticParams();
    const meta = await mod.generateMetadata({
      params: Promise.resolve(params[0] ?? {}),
    });
    expect(meta).toBeTruthy();
  });
});

describe('downloads page', () => {
  it('renders without crashing', async () => {
    const mod = await import('../downloads/page');
    const props = {
      params: Promise.resolve({}),
      searchParams: Promise.resolve({}),
    };
    const html = await renderPage(mod.default, props as never);
    expect(html.length).toBeGreaterThan(0);
  });
});

describe('page.tsx page', () => {
  it('renders without crashing', async () => {
    const mod = await import('../page');
    const props = {
      params: Promise.resolve({}),
      searchParams: Promise.resolve({}),
    };
    const html = await renderPage(mod.default, props as never);
    expect(html.length).toBeGreaterThan(0);
  });
});
