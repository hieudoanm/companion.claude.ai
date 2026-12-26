import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import DocsSearch from '../DocsSearch';

vi.mock('next/navigation', () => ({
  useRouter: () => ({ push: vi.fn(), replace: vi.fn(), prefetch: vi.fn() }),
  usePathname: () => '/docs',
  useSearchParams: () => new URLSearchParams(),
  useParams: () => ({}),
}));

const INDEX = [
  {
    slug: 'intro',
    title: 'Introduction',
    section: 'getting-started',
    headings: ['Welcome aboard'],
    text: 'Welcome to the docs introduction body text',
  },
  {
    slug: '',
    title: 'Docs home',
    section: '',
    headings: [],
    text: 'index page body',
  },
];

const mockFetch = (ok = true) => {
  vi.stubGlobal(
    'fetch',
    vi.fn(() =>
      Promise.resolve({
        ok,
        json: () => Promise.resolve(INDEX),
      })
    )
  );
};

describe('DocsSearch', () => {
  beforeEach(() => mockFetch());
  afterEach(() => vi.unstubAllGlobals());

  it('loads the index and shows ranked results', async () => {
    render(<DocsSearch />);
    const input = screen.getByRole('searchbox', { name: /search docs/i });
    fireEvent.change(input, { target: { value: 'introduction' } });
    await waitFor(() => screen.getByText('Introduction'));
    expect(screen.getByText('Introduction')).toBeTruthy();
  });

  it('shows the empty state for unmatched queries', async () => {
    render(<DocsSearch />);
    const input = screen.getByRole('searchbox', { name: /search docs/i });
    fireEvent.change(input, { target: { value: 'zzzznotfound' } });
    await waitFor(() => expect(screen.getByText(/no results/i)).toBeTruthy());
  });

  it('navigates with keyboard arrows and Enter', async () => {
    render(<DocsSearch />);
    const input = screen.getByRole('searchbox', { name: /search docs/i });
    fireEvent.change(input, { target: { value: 'introduction' } });
    await waitFor(() => screen.getByText('Introduction'));
    fireEvent.keyDown(input, { key: 'ArrowDown' });
    fireEvent.keyDown(input, { key: 'ArrowUp' });
    fireEvent.keyDown(input, { key: 'ArrowDown' });
    fireEvent.keyDown(input, { key: 'Enter' });
    // panel closed after navigation
    await waitFor(() => expect(screen.queryByText('Introduction')).toBeNull());
  });

  it('closes on Escape and on outside click', async () => {
    render(<DocsSearch />);
    const input = screen.getByRole('searchbox', { name: /search docs/i });
    fireEvent.change(input, { target: { value: 'introduction' } });
    await waitFor(() => screen.getByText('Introduction'));
    fireEvent.keyDown(input, { key: 'Escape' });
    await waitFor(() => expect(screen.queryByText('Introduction')).toBeNull());
    fireEvent.change(input, { target: { value: 'welcome' } });
    await waitFor(() => screen.getByText('Introduction'));
    fireEvent.mouseDown(document.body);
    await waitFor(() => expect(screen.queryByText('Introduction')).toBeNull());
  });

  it('handles fetch failure gracefully', async () => {
    vi.unstubAllGlobals();
    mockFetch(false);
    render(<DocsSearch />);
    const input = screen.getByRole('searchbox', { name: /search docs/i });
    fireEvent.change(input, { target: { value: 'introduction' } });
    await waitFor(() => expect(screen.getByText(/no results/i)).toBeTruthy());
  });

  it('closes the panel when a result link is clicked', async () => {
    render(<DocsSearch />);
    const input = screen.getByRole('searchbox', { name: /search docs/i });
    fireEvent.change(input, { target: { value: 'introduction' } });
    const link = await screen.findByText('Introduction');
    fireEvent.click(link);
    expect(screen.queryByText('Introduction')).toBeNull();
  });
});
