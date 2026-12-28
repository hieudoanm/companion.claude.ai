import { afterEach, describe, expect, it, vi } from 'vitest';

import type { UsageData } from '@/shared/messages';
import {
  mountUsageWidget,
  REFRESH_EVENT,
  WIDGET_HOST_ID,
} from '@/features/usage-widget/widget';

const usage: UsageData = {
  windows: [
    {
      id: 'five_hour',
      label: '5-hour session',
      short: '5h',
      percent: 32,
      resetsAt: null,
    },
    {
      id: 'seven_day',
      label: 'Weekly',
      short: '7d',
      percent: 61,
      resetsAt: '2999-01-01T00:00:00Z',
    },
  ],
  fetchedAt: Date.now(),
};

const hostOf = (): HTMLElement => document.getElementById(WIDGET_HOST_ID)!;

const pillOf = (host: HTMLElement): HTMLButtonElement =>
  host.shadowRoot!.querySelector('button.pill') as HTMLButtonElement;

const panelOf = (host: HTMLElement): HTMLElement =>
  host.shadowRoot!.querySelector('.popup-panel') as HTMLElement;

const expand = (host: HTMLElement): HTMLElement => {
  pillOf(host).click();
  return panelOf(host);
};

afterEach(() => {
  document.getElementById(WIDGET_HOST_ID)?.remove();
  document.body.replaceChildren();
  document.documentElement.replaceChildren(document.createElement('body'));
});

describe('mountUsageWidget', () => {
  it('renders a loading pill before data arrives', () => {
    mountUsageWidget(document);
    const host = hostOf();
    expect(pillOf(host).textContent).toContain('Claude');
    expect(panelOf(host).hidden).toBe(true);
  });

  it('replaces an existing widget host instead of duplicating it', () => {
    mountUsageWidget(document);
    mountUsageWidget(document);
    expect(document.querySelectorAll(`#${WIDGET_HOST_ID}`)).toHaveLength(1);
  });

  it('summarises the first two windows in the pill', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage(usage);
    const host = hostOf();
    expect(pillOf(host).textContent).toContain('5h 32%');
    expect(pillOf(host).textContent).toContain('7d 61%');
  });

  it('expands a popup-styled panel with usage rows and help content', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage(usage);
    const panel = expand(hostOf());

    expect(panel.hidden).toBe(false);
    expect(panel.textContent).toContain('claude');
    expect(panel.textContent).toContain('companion');
    expect(panel.textContent).toContain('Usage');
    expect(panel.textContent).toContain('5-hour session');
    expect(panel.textContent).toContain('Weekly');
    expect(panel.textContent).toContain('32%');
    expect(panel.textContent).toContain('61%');
    expect(panel.textContent).toContain('resets in');
    expect(panel.textContent).toContain('Enable usage tracking');
    expect(panel.textContent).toContain('Refresh usage');
    expect(panel.textContent).toContain('How it works');
    expect(panel.textContent).toContain('same data the site shows');
  });

  it('collapses the panel on a second pill click and through setExpanded', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage(usage);
    const host = hostOf();
    pillOf(host).click();
    pillOf(host).click();
    expect(panelOf(host).hidden).toBe(true);

    widget.setExpanded(true);
    expect(panelOf(host).hidden).toBe(false);
    expect(pillOf(host).getAttribute('aria-expanded')).toBe('true');
    widget.setExpanded(false);
    expect(panelOf(host).hidden).toBe(true);
  });

  it('shows an error state with detail in the panel', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage(null, true, 'HTTP 401');
    const host = hostOf();
    expect(pillOf(host).textContent).toContain('usage ?');
    expect(pillOf(host).classList.contains('error')).toBe(true);
    expect(expand(host).textContent).toContain('Usage unavailable — HTTP 401');
  });

  it('shows the generic sign-in error when no detail is available', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage(null, true);
    expect(expand(hostOf()).textContent).toContain(
      'make sure you are signed in to claude.ai'
    );
  });

  it('shows notices in the pill and panel', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage(null, false, null, 'Usage is not available');
    const host = hostOf();
    expect(pillOf(host).textContent).toContain('n/a');
    expect(expand(host).textContent).toContain('Usage is not available');
  });

  it('dispatches a refresh event and shows refreshing status', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage(usage);
    const host = hostOf();
    expand(host);

    const listener = vi.fn();
    document.addEventListener(REFRESH_EVENT, listener);
    const refreshButton = panelOf(host).querySelector(
      '.btn.primary'
    ) as HTMLButtonElement;
    refreshButton.dispatchEvent(new MouseEvent('click', { bubbles: true }));

    expect(listener).toHaveBeenCalledTimes(1);
    expect(panelOf(host).textContent).toContain('Refreshing…');
    document.removeEventListener(REFRESH_EVENT, listener);
  });

  it('clears refreshing status when the next usage state arrives', () => {
    const widget = mountUsageWidget(document);
    const host = hostOf();
    expand(host);
    (panelOf(host).querySelector('.btn.primary') as HTMLButtonElement).click();
    widget.setUsage(usage);

    expect(panelOf(host).textContent).not.toContain('Refreshing…');
  });

  it('reports enablement changes through the callback', () => {
    const onEnabledChange = vi.fn();
    mountUsageWidget(document, { onEnabledChange });
    const host = hostOf();
    expand(host);
    const toggle = panelOf(host).querySelector(
      '.toggle-row input'
    ) as HTMLInputElement;

    toggle.click();

    expect(onEnabledChange).toHaveBeenCalledWith(false);
    expect(pillOf(host).textContent).toContain('off');
    expect(panelOf(host).textContent).toContain('Usage tracking is disabled');
    expect(
      (panelOf(host).querySelector('.btn.primary') as HTMLButtonElement)
        .disabled
    ).toBe(true);
  });

  it('does not refresh while disabled', () => {
    mountUsageWidget(document, { enabled: false });
    const host = hostOf();
    expand(host);
    const listener = vi.fn();
    document.addEventListener(REFRESH_EVENT, listener);
    (panelOf(host).querySelector('.btn.primary') as HTMLButtonElement).click();

    expect(listener).not.toHaveBeenCalled();
    expect(pillOf(host).textContent).toContain('off');
    document.removeEventListener(REFRESH_EVENT, listener);
  });

  it('syncs external enabled changes', () => {
    const widget = mountUsageWidget(document, { enabled: false });
    const host = hostOf();
    expect(pillOf(host).textContent).toContain('off');

    widget.setEnabled(true);

    const toggle = panelOf(host).querySelector(
      '.toggle-row input'
    ) as HTMLInputElement;
    expect(toggle.checked).toBe(true);
    expect(pillOf(host).textContent).toContain('Claude …');
  });

  it('handles invalid and elapsed reset dates', () => {
    const widget = mountUsageWidget(document);
    widget.setUsage({
      windows: [
        {
          id: 'invalid',
          label: 'Invalid',
          short: 'i',
          percent: 105,
          resetsAt: 'not-a-date',
        },
        {
          id: 'elapsed',
          label: 'Elapsed',
          short: 'e',
          percent: -10,
          resetsAt: '2000-01-01T00:00:00Z',
        },
      ],
      fetchedAt: Date.now(),
    });
    const panel = expand(hostOf());

    expect(panel.textContent).toContain('Invalid');
    expect(panel.textContent).toContain('resetting soon');
    expect(panel.textContent).not.toContain('not-a-date');
  });

  it('removes the host element on destroy', () => {
    const widget = mountUsageWidget(document);
    widget.destroy();
    expect(document.getElementById(WIDGET_HOST_ID)).toBeNull();
  });
});
