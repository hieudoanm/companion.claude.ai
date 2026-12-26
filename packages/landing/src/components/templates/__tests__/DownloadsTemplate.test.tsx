import { render, screen } from '@testing-library/react';
import type { FC, ReactNode } from 'react';
import { describe, expect, it } from 'vitest';
import DownloadsTemplate from '../DownloadsTemplate';

const Icon: FC = () => null;

describe('DownloadsTemplate', () => {
  it('renders dropdown-merged platform variants', () => {
    render(
      <DownloadsTemplate
        title="Downloads"
        releaseUrl="https://x.test/releases"
        sections={[
          {
            icon: Icon as never,
            title: 'Desktop',
            dropdown: true,
            cells: [
              {
                name: 'macOS (Silicon)',
                icon: Icon as never,
                desc: 'Apple silicon',
                assets: [{ label: 'dmg', href: '/a' }],
              },
              {
                name: 'macOS (Intel)',
                icon: Icon as never,
                desc: 'Intel macs',
                assets: [{ label: 'dmg', href: '/b' }],
              },
              {
                name: 'Windows',
                icon: Icon as never,
                desc: '',
                plain: true,
                guide: '/guide',
                command: 'curl x',
                assets: [
                  { label: 'exe', href: '/c' },
                  { label: 'exe', href: '/d' },
                ],
              },
            ],
            note: <span>note-here</span>,
          },
          {
            cells: [
              {
                name: 'Bare',
                icon: Icon as never,
                desc: 'no section title',
                assets: [{ label: 'bin', href: '/bin' }],
              },
            ],
          },
        ]}
        panels={[
          { icon: Icon as never, title: 'CLI', command: 'brew install x' },
          { title: 'Raw', content: <div>raw-content</div> },
          { title: 'Bodied', body: 'body-text' as ReactNode },
        ]}
      />
    );
    expect(screen.getByText('Downloads')).toBeTruthy();
    // merged macOS group
    expect(screen.getAllByText(/macOS/).length).toBeGreaterThan(0);
    expect(screen.getByText('note-here')).toBeTruthy();
    expect(screen.getByText('brew install x')).toBeTruthy();
    expect(screen.getByText('raw-content')).toBeTruthy();
    expect(screen.getByText('body-text')).toBeTruthy();
    expect(screen.getByText('Bare')).toBeTruthy();
  });

  it('renders non-dropdown sections with plain asset buttons', () => {
    render(
      <DownloadsTemplate
        title="D2"
        sections={[
          {
            title: 'Ext',
            cells: [
              {
                name: 'Firefox',
                icon: Icon as never,
                desc: 'browser',
                assets: [{ label: 'xpi', href: '/x' }],
              },
            ],
          },
        ]}
      />
    );
    expect(screen.getByText('Firefox')).toBeTruthy();
    expect(screen.getByText('xpi')).toBeTruthy();
  });
});
