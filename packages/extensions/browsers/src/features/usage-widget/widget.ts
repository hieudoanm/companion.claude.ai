import type { UsageData } from '@/shared/messages';

export const WIDGET_HOST_ID = 'claude-companion-widget';
export const REFRESH_EVENT = 'claude-companion:refresh';

export interface UsageWidget {
  setUsage(
    data: UsageData | null,
    error?: boolean,
    detail?: string | null,
    notice?: string | null
  ): void;
  setEnabled(enabled: boolean): void;
  setExpanded(expanded: boolean): void;
  destroy(): void;
}

export interface UsageWidgetOptions {
  enabled?: boolean;
  onEnabledChange?: (enabled: boolean) => void;
}

const STYLES = `
:host {
  --bg: #f5f4ed;
  --surface: #faf9f5;
  --border: #e8e6dc;
  --accent: #d97757;
  --accent-dark: #b85c3e;
  --text: #141413;
  --muted: #73726c;
  --faint: #8b8a80;
  --danger: #b3402f;
  --radius: 10px;
  --font: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  all: initial;
}
*, *::before, *::after { box-sizing: border-box; }
.widget {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  color: var(--text);
  font-family: var(--font);
  font-size: 12px;
}
.pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface);
  color: var(--text);
  box-shadow: 0 2px 10px rgba(20, 20, 19, 0.12);
  cursor: pointer;
  font-family: var(--font);
  font-size: 12px;
  font-weight: 600;
  line-height: 1;
  transition: box-shadow .15s ease, border-color .15s ease;
}
.pill:hover {
  border-color: var(--accent);
  box-shadow: 0 4px 14px rgba(217, 119, 87, 0.25);
}
.pill:focus-visible,
.btn:focus-visible,
.toggle-row input:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}
.pill .dot {
  width: 7px;
  height: 7px;
  flex: none;
  border-radius: 50%;
  background: var(--accent);
}
.pill.error .dot { background: var(--danger); }
.pill.loading .dot {
  background: #b9b8ae;
  animation: pulse 1.2s ease-in-out infinite;
}
.pill.disabled .dot { background: var(--faint); }
@keyframes pulse { 50% { opacity: .35; } }
.popup-panel {
  width: 320px;
  margin-top: 8px;
  overflow: hidden;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: var(--bg);
  box-shadow: 0 8px 28px rgba(20, 20, 19, 0.16);
  color: var(--text);
  font-family: var(--font);
  font-size: 12px;
}
.popup-panel[hidden] { display: none; }
.header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
}
.brand {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.brand-name {
  color: var(--accent);
  font-size: 15px;
  font-weight: 800;
  letter-spacing: 0.02em;
}
.brand-tag {
  color: var(--muted);
  font-size: 9px;
  letter-spacing: 0.05em;
}
.pane {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 12px;
}
.card {
  padding: 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--surface);
}
.card-title {
  margin: 0 0 8px;
  color: var(--muted);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}
.hint {
  margin: 0;
  color: var(--muted);
  font-size: 11px;
  line-height: 1.5;
}
.usage-row { margin-bottom: 10px; }
.usage-row:last-of-type { margin-bottom: 0; }
.usage-head {
  display: flex;
  justify-content: space-between;
  margin-bottom: 4px;
  font-size: 11px;
}
.usage-label {
  color: var(--muted);
  font-weight: 600;
}
.usage-pct {
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}
.bar {
  height: 6px;
  overflow: hidden;
  border-radius: 999px;
  background: #eceae0;
}
.bar > span {
  display: block;
  height: 100%;
  border-radius: 999px;
  background: var(--accent);
}
.usage-reset, .usage-updated {
  margin-top: 3px;
  color: var(--faint);
  font-size: 10px;
}
.usage-updated { margin-bottom: 8px; }
.toggle-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 10px 0 4px;
  font-weight: 600;
  cursor: pointer;
  user-select: none;
}
.toggle-row input {
  width: 14px;
  height: 14px;
  margin: 0;
  accent-color: var(--accent);
  cursor: pointer;
}
.btn {
  width: 100%;
  padding: 8px 12px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface);
  color: var(--text);
  cursor: pointer;
  font-family: var(--font);
  font-size: 12px;
  font-weight: 700;
}
.btn.primary {
  border-color: var(--accent);
  background: var(--accent);
  color: #fff;
}
.btn.primary:hover:not(:disabled) { background: var(--accent-dark); }
.btn:disabled {
  cursor: default;
  opacity: 0.55;
}
.status {
  min-height: 14px;
  margin: 4px 0 0;
  color: var(--muted);
  font-size: 10px;
}
.status.error { color: var(--danger); }
.steps {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}
.steps li {
  position: relative;
  padding-left: 14px;
  color: var(--muted);
  font-size: 11px;
  line-height: 1.5;
}
.steps li::before {
  position: absolute;
  top: 6px;
  left: 0;
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--accent);
  content: '';
}
`;

const barColor = (percent: number): string =>
  percent >= 90 ? '#b3402f' : percent >= 70 ? '#c97b2d' : '#d97757';

const formatDistance = (iso: string, now: number): string | null => {
  const then = Date.parse(iso);
  if (Number.isNaN(then)) return null;
  const diff = then - now;
  if (diff <= 0) return 'resetting soon';
  const minutes = Math.round(diff / 60000);
  if (minutes < 60) return `resets in ${minutes}m`;
  const hours = Math.floor(minutes / 60);
  if (hours < 48) return `resets in ${hours}h ${minutes % 60}m`;
  return `resets in ${Math.floor(hours / 24)}d`;
};

const el = <K extends keyof HTMLElementTagNameMap>(
  doc: Document,
  tag: K,
  className?: string,
  text?: string
): HTMLElementTagNameMap[K] => {
  const node = doc.createElement(tag);
  if (className) node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
};

const pillSummary = (data: UsageData | null): string => {
  if (!data) return '';
  return data.windows
    .slice(0, 2)
    .map((w) => `${w.short} ${Math.round(w.percent)}%`)
    .join(' · ');
};

/**
 * Floating usage widget mounted in a shadow root so page styles cannot leak
 * in. The collapsed pill summarizes the first two windows; expanding it shows
 * the same controls the browser-action popup used to own: detailed usage,
 * enablement, manual refresh, status, and usage notes.
 */
export const mountUsageWidget = (
  doc: Document = document,
  options: UsageWidgetOptions = {}
): UsageWidget => {
  doc.getElementById(WIDGET_HOST_ID)?.remove();

  const host = doc.createElement('div');
  host.id = WIDGET_HOST_ID;
  host.style.cssText = [
    'all: initial',
    'display: block',
    'position: fixed',
    'top: 12px',
    'right: 12px',
    'z-index: 2147483647',
  ].join(';');
  const shadow = host.attachShadow({ mode: 'open' });

  const style = doc.createElement('style');
  style.textContent = STYLES;

  const widget = el(doc, 'div', 'widget');

  const pill = el(doc, 'button', 'pill loading');
  pill.type = 'button';
  pill.setAttribute('aria-label', 'Claude Companion — click for details');
  pill.setAttribute('aria-expanded', 'false');
  const dot = el(doc, 'span', 'dot');
  const pillText = el(doc, 'span', 'pill-text', 'Claude …');
  pill.append(dot, pillText);

  const panel = el(doc, 'section', 'popup-panel');
  panel.hidden = true;
  panel.setAttribute('aria-label', 'Claude Companion controls');

  const header = el(doc, 'div', 'header');
  const brand = el(doc, 'div', 'brand');
  brand.append(
    el(doc, 'span', 'brand-name', 'claude'),
    el(doc, 'span', 'brand-tag', 'companion')
  );
  header.appendChild(brand);

  const pane = el(doc, 'main', 'pane');
  const usageCard = el(doc, 'section', 'card');
  usageCard.appendChild(el(doc, 'h2', 'card-title', 'Usage'));
  const usageSummary = el(doc, 'div', 'usage-summary');
  usageCard.appendChild(usageSummary);

  const toggleRow = el(doc, 'label', 'toggle-row');
  const enabledToggle = doc.createElement('input');
  enabledToggle.type = 'checkbox';
  enabledToggle.checked = options.enabled !== false;
  toggleRow.append(
    enabledToggle,
    el(doc, 'span', undefined, 'Enable usage tracking')
  );
  usageCard.appendChild(toggleRow);

  const refreshButton = el(doc, 'button', 'btn primary', 'Refresh usage');
  refreshButton.type = 'button';
  usageCard.appendChild(refreshButton);

  const status = el(doc, 'p', 'status');
  status.setAttribute('role', 'status');
  usageCard.appendChild(status);

  const helpCard = el(doc, 'section', 'card');
  helpCard.appendChild(el(doc, 'h2', 'card-title', 'How it works'));
  const steps = el(doc, 'ul', 'steps');
  for (const text of [
    'The widget pins to the top-right of claude.ai.',
    "It reads your plan usage from Claude's own API — same data the site shows.",
    'Click the pill to expand per-window details and reset times.',
    'Auto-refreshes every 5 minutes while the tab is open.',
  ]) {
    steps.appendChild(el(doc, 'li', undefined, text));
  }
  helpCard.appendChild(steps);

  pane.append(usageCard, helpCard);
  panel.append(header, pane);
  widget.append(pill, panel);
  shadow.append(style, widget);
  (doc.body ?? doc.documentElement).appendChild(host);

  let data: UsageData | null = null;
  let error = false;
  let detail: string | null = null;
  let notice: string | null = null;
  let enabled = options.enabled !== false;
  let expanded = false;

  const renderPill = (): void => {
    pill.classList.toggle('loading', enabled && !data && !error && !notice);
    pill.classList.toggle('error', enabled && error);
    pill.classList.toggle('disabled', !enabled);
    pillText.textContent = !enabled
      ? 'Claude · off'
      : error
        ? 'Claude usage ?'
        : data
          ? `Claude · ${pillSummary(data)}`
          : notice
            ? 'Claude · n/a'
            : 'Claude …';
  };

  const renderUsage = (): void => {
    usageSummary.replaceChildren();
    if (!enabled) {
      usageSummary.appendChild(
        el(doc, 'p', 'hint', 'Usage tracking is disabled — toggle it on below.')
      );
    } else if (!data) {
      const message = error
        ? detail
          ? `Usage unavailable — ${detail}`
          : 'Usage unavailable — make sure you are signed in to claude.ai.'
        : (notice ?? 'Loading usage…');
      usageSummary.appendChild(el(doc, 'p', 'hint', message));
    } else {
      for (const w of data.windows) {
        const row = el(doc, 'div', 'usage-row');
        const head = el(doc, 'div', 'usage-head');
        head.append(
          el(doc, 'span', 'usage-label', w.label),
          el(doc, 'span', 'usage-pct', `${Math.round(w.percent)}%`)
        );
        const bar = el(doc, 'div', 'bar');
        const fill = el(doc, 'span');
        fill.style.width = `${Math.min(100, Math.max(0, w.percent))}%`;
        fill.style.background = barColor(w.percent);
        bar.appendChild(fill);
        row.append(head, bar);
        if (w.resetsAt) {
          const reset = formatDistance(w.resetsAt, data.fetchedAt);
          if (reset) row.appendChild(el(doc, 'div', 'usage-reset', reset));
        }
        usageSummary.appendChild(row);
      }
      usageSummary.appendChild(
        el(
          doc,
          'div',
          'usage-updated',
          `updated ${new Date(data.fetchedAt).toLocaleTimeString([], {
            hour: '2-digit',
            minute: '2-digit',
          })}`
        )
      );
    }
    refreshButton.disabled = !enabled;
  };

  const render = (): void => {
    renderPill();
    renderUsage();
  };

  const setExpanded = (next: boolean): void => {
    expanded = next;
    panel.hidden = !expanded;
    pill.setAttribute('aria-expanded', String(expanded));
  };

  pill.addEventListener('click', () => {
    setExpanded(!expanded);
  });

  enabledToggle.addEventListener('change', () => {
    enabled = enabledToggle.checked;
    render();
    options.onEnabledChange?.(enabled);
  });

  refreshButton.addEventListener('click', () => {
    if (!enabled) return;
    status.textContent = 'Refreshing…';
    status.classList.remove('error');
    host.dispatchEvent(
      new CustomEvent(REFRESH_EVENT, { bubbles: true, composed: true })
    );
  });

  render();

  return {
    setUsage(
      next,
      hasError = false,
      nextDetail: string | null = null,
      nextNotice: string | null = null
    ) {
      data = next;
      error = hasError;
      detail = nextDetail;
      notice = nextNotice;
      status.textContent = '';
      status.classList.remove('error');
      render();
    },
    setEnabled(next) {
      enabled = next;
      enabledToggle.checked = next;
      render();
    },
    setExpanded,
    destroy() {
      host.remove();
    },
  };
};
