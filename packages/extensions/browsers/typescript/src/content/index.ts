import { createLogger } from '@/shared/logger';
import { ENABLED_KEY } from '@/shared/messages';
import type { UsageData } from '@/shared/messages';
import { isClaudeUrl } from '@/features/usage-widget/pages';
import { fetchUsageResult } from '@/features/usage-widget/usage';
import {
  mountUsageWidget,
  REFRESH_EVENT,
} from '@/features/usage-widget/widget';
import type { UsageWidget } from '@/features/usage-widget/widget';

const log = createLogger('Content:');

const GUARD = 'data-claude-companion';
const REFRESH_MS = 5 * 60 * 1000;
const STALE_MS = 60 * 1000;

let widget: UsageWidget | null = null;
let latest: UsageData | null = null;
let hasError = false;
let errorDetail: string | null = null;
let noticeMsg: string | null = null;
let enabled = true;
let lastFetchAt = 0;

const clearUsageState = (): void => {
  latest = null;
  hasError = false;
  errorDetail = null;
  noticeMsg = null;
  lastFetchAt = 0;
};

const refresh = async (force = false): Promise<void> => {
  if (!enabled) {
    widget?.setUsage(null, false, null, null);
    return;
  }
  if (!force && Date.now() - lastFetchAt < STALE_MS) return;

  try {
    const { data, error, notice } = await fetchUsageResult();
    lastFetchAt = Date.now();
    if (data) {
      latest = data;
      hasError = false;
      errorDetail = null;
      noticeMsg = null;
    } else if (notice) {
      latest = null;
      hasError = false;
      errorDetail = null;
      noticeMsg = notice;
    } else {
      hasError = true;
      errorDetail = error?.message ?? null;
      noticeMsg = null;
      log.warn('usage fetch failed', error);
    }
  } catch (err) {
    log.warn('usage fetch failed', err);
    hasError = true;
    errorDetail = String(err);
    noticeMsg = null;
  }
  widget?.setUsage(latest, hasError, errorDetail, noticeMsg);
};

const setEnabled = (next: boolean): void => {
  const wasEnabled = enabled;
  enabled = next;
  widget?.setEnabled(next);
  if (!next) {
    clearUsageState();
    widget?.setUsage(null, false, null, null);
    return;
  }
  if (!wasEnabled) void refresh(true);
};

const onEnabledChange = (next: boolean): void => {
  setEnabled(next);
  void chrome.storage.sync.set({ [ENABLED_KEY]: next });
};

const mount = (): void => {
  if (widget) return;
  widget = mountUsageWidget(document, {
    enabled,
    onEnabledChange,
  });
  widget.setUsage(latest, hasError, errorDetail, noticeMsg);
  if (enabled) void refresh(true);
};

const unmount = (): void => {
  widget?.destroy();
  widget = null;
};

const readEnabled = (): Promise<boolean> =>
  new Promise((resolve) => {
    try {
      chrome.storage.sync.get(ENABLED_KEY, (stored) => {
        if (chrome.runtime.lastError) {
          log.warn('storage read failed', chrome.runtime.lastError);
          resolve(true);
          return;
        }
        resolve(stored[ENABLED_KEY] !== false);
      });
    } catch (err) {
      log.warn('storage read failed', err);
      resolve(true);
    }
  });

const onStorageChanged = (
  changes: Record<string, { newValue?: unknown }>,
  area: string
): void => {
  if (area !== 'sync' || !(ENABLED_KEY in changes)) return;
  setEnabled(changes[ENABLED_KEY]?.newValue !== false);
};

const onVisibilityChange = (): void => {
  if (document.visibilityState === 'visible') void refresh();
};

const onRefreshEvent = (): void => {
  void refresh(true);
};

/**
 * Initializes the content script and returns a teardown function. The widget
 * stays mounted when tracking is disabled so the in-page control that turns it
 * back on remains reachable — there is no toolbar popup anymore.
 */
export const init = (): (() => void) => {
  if (!isClaudeUrl(window.location.href)) return () => undefined;
  if (document.documentElement.hasAttribute(GUARD)) return () => undefined;
  document.documentElement.setAttribute(GUARD, '1');

  let disposed = false;
  void readEnabled().then((storedEnabled) => {
    if (disposed) return;
    enabled = storedEnabled;
    mount();
  });

  const interval = setInterval(() => void refresh(), REFRESH_MS);
  document.addEventListener('visibilitychange', onVisibilityChange);
  document.addEventListener(REFRESH_EVENT, onRefreshEvent);
  chrome.storage.onChanged.addListener(onStorageChanged);

  return () => {
    disposed = true;
    clearInterval(interval);
    document.removeEventListener('visibilitychange', onVisibilityChange);
    document.removeEventListener(REFRESH_EVENT, onRefreshEvent);
    chrome.storage.onChanged.removeListener(onStorageChanged);
    unmount();
  };
};

if (typeof chrome !== 'undefined' && chrome?.storage) {
  init();
}
