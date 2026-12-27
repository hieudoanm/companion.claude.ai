import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { PiStar } from 'react-icons/pi';
import Hero from '../Hero';
import Features from '../Features';
import CTA from '../CTA';

describe('Hero', () => {
  it('renders title, description, stats and link variants', () => {
    render(
      <Hero
        title="Hello"
        description="World"
        primary={{ label: 'Internal', href: '/docs/' }}
        secondary={{ label: 'External', href: 'https://x.com', external: true }}
        stats={[
          { value: '1', label: 'one' },
          { value: '2', label: 'two' },
        ]}
      />
    );
    expect(screen.getByText('Hello')).toBeTruthy();
    expect(screen.getByText('World')).toBeTruthy();
    expect(screen.getByText('one')).toBeTruthy();
    expect(screen.getByText('Internal').closest('a')).toBeTruthy();
    expect(
      screen.getByText('External').closest('a')?.getAttribute('target')
    ).toBe('_blank');
  });

  it('renders hash links and works without secondary or stats children', () => {
    render(
      <Hero
        title="T"
        description="D"
        primary={{ label: 'Anchor', href: '#features' }}
        stats={[]}>
        <div>extra</div>
      </Hero>
    );
    expect(screen.getByText('Anchor').closest('a')?.getAttribute('href')).toBe(
      '#features'
    );
    expect(screen.getByText('extra')).toBeTruthy();
  });
});

describe('Features', () => {
  it('renders all feature cards with staggered reveal', () => {
    render(
      <Features
        title="Feat"
        description="Desc"
        features={[
          { title: 'A', body: 'a-body', icon: PiStar },
          { title: 'B', body: 'b-body', icon: PiStar },
        ]}
      />
    );
    expect(screen.getByText('Feat')).toBeTruthy();
    expect(screen.getByText('a-body')).toBeTruthy();
    expect(screen.getByText('b-body')).toBeTruthy();
  });
});

describe('CTA', () => {
  it('renders external primary and hash secondary', () => {
    render(
      <CTA
        title="Go"
        description="do it"
        primary={{ label: 'Ext', href: 'https://x.com', external: true }}
        secondary={{ label: 'Hash', href: '#top' }}
      />
    );
    expect(screen.getByText('Ext').closest('a')?.getAttribute('target')).toBe(
      '_blank'
    );
    expect(screen.getByText('Hash')).toBeTruthy();
  });

  it('renders internal link and no secondary', () => {
    render(
      <CTA
        title="Go"
        description="d"
        primary={{ label: 'In', href: '/docs/' }}
      />
    );
    expect(screen.getByText('In').closest('a')?.getAttribute('href')).toContain(
      '/docs'
    );
  });
});
