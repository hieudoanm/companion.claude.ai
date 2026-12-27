import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import type { UsageData } from '@/shared/messages';
import { ENABLED_KEY } from '@/shared/messages';

const mocks = vi.hoisted(() => ({
  fetchUsageResult: vi.fn(),
  isClaudeUrl: vi.fn(),
  mountUsageWidget: vi.fn(),
  warn: vi.fn(),
}));

vi.mock('@/features/usage-widget/usage', () => ({
  fetchUsageResult: mocks.fetchUsageResult,
}));

vi.mock('@/features/usage-widget/pages', () => ({
  isClaudeUrl: mocks.isClaudeUrl,
}));

vi.mock('@/features/usage-widget/widget', () => ({
  mountUsageWidget: mocks.mountUsageWidget,
  REFRESH_EVENT: 'claude-companion:refresh',
}));

vi.mock('@/shared/logger', () => ({
  createLogger: () => ({
    debug: vi.fn(),
    log: vi.fn(),
    info: vi.fn(),
    warn: mocks.warn,
    error: vi.fn(),
  }),
}));

const usage: UsageData = {
  windows: [
    {
      id: 'five_hour',
      label: '5-hour session',
      short: '5h',
      percent: 25,
      resetsAt: null,
    },
  ],
  fetchedAt: Date.now(),
};

type StorageListener = (
  changes: Record<string, { newValue?: unknown }>,
  area: string
) => void;

interface Harness {
  cleanup: () => void;
  emitStorage: (value: unknown, area?: string) => void;
  mountOptions: () => {
    enabled: boolean;
    onEnabledChange: (enabled: boolean) => void;
  };
  setMock: ReturnType<typeof vi.fn>;
  storageListeners: StorageListener[];
  widget: {
    setUsage: ReturnType<typeof vi.fn>;
    setEnabled: ReturnType<typeof vi.fn>;
    setExpanded: ReturnType<typeof vi.fn>;
    destroy: ReturnType<typeof vi.fn>;
  };
}

const flush = async (): Promise<void> => {
  await Promise.resolve();
  await Promise.resolve();
  await Promise.resolve();
};

interface SetupOptions {
  claudeUrl?: boolean;
  fetchResult?: unknown;
  fetchRejects?: boolean;
  guard?: boolean;
}

const setup = async (
  storedEnabled = true,
  options: SetupOptions = {}
): Promise<Harness> => {
  vi.resetModules();
  delete (globalThis as { chrome?: unknown }).chrome;
  if (options.guard) {
    document.documentElement.setAttribute('data-claude-companion', '1');
  } else {
    document.documentElement.removeAttribute('data-claude-companion');
  }
  document.body.replaceChildren();
  vi.clearAllMocks();
  mocks.isClaudeUrl.mockReturnValue(options.claudeUrl ?? true);
  if (options.fetchRejects) {
    mocks.fetchUsageResult.mockRejectedValue(options.fetchResult);
  } else {
    mocks.fetchUsageResult.mockResolvedValue(
      options.fetchResult ?? { data: usage, error: null }
    );
  }

  const content = await import('../index');

  const storageListeners: StorageListener[] = [];
  const widget = {
    setUsage: vi.fn(),
    setEnabled: vi.fn(),
    setExpanded: vi.fn(),
    destroy: vi.fn(),
  };
  mocks.mountUsageWidget.mockReturnValue(widget);
  const state: Record<string, unknown> = { [ENABLED_KEY]: storedEnabled };
  const setMock = vi.fn((values: Record<string, unknown>) => {
    Object.assign(state, values);
  });
  const removeListener = vi.fn((listener: StorageListener) => {
    const index = storageListeners.indexOf(listener);
    if (index >= 0) storageListeners.splice(index, 1);
  });
  const chromeMock = {
    runtime: { lastError: undefined },
    storage: {
      sync: {
        get: vi.fn(
          (_key: string, callback: (stored: Record<string, unknown>) => void) =>
            callback(state)
        ),
        set: setMock,
      },
      onChanged: {
        addListener: vi.fn((listener: StorageListener) => {
          storageListeners.push(listener);
        }),
        removeListener,
      },
    },
  };
  (globalThis as { chrome?: unknown }).chrome = chromeMock;

  const cleanup = content.init();
  return {
    cleanup,
    emitStorage: (value, area = 'sync') => {
      for (const listener of [...storageListeners]) {
        listener({ [ENABLED_KEY]: { newValue: value } }, area);
      }
    },
    mountOptions: () =>
      mocks.mountUsageWidget.mock.calls[
        mocks.mountUsageWidget.mock.calls.length - 1
      ]?.[1] as {
        enabled: boolean;
        onEnabledChange: (enabled: boolean) => void;
      },
    setMock,
    storageListeners,
    widget,
  };
};

beforeEach(() => {
  vi.useRealTimers();
});

afterEach(() => {
  delete (globalThis as { chrome?: unknown }).chrome;
  document.documentElement.removeAttribute('data-claude-companion');
  document.body.replaceChildren();
});

describe('content script', () => {
  it('mounts the widget and refreshes usage after reading enabled storage', async () => {
    const harness = await setup(true);

    await vi.waitFor(() =>
      expect(mocks.mountUsageWidget).toHaveBeenCalledTimes(1)
    );
    await vi.waitFor(() =>
      expect(harness.widget.setUsage).toHaveBeenLastCalledWith(
        usage,
        false,
        null,
        null
      )
    );

    expect(mocks.mountUsageWidget.mock.calls[0][0]).toBe(document);
    expect(harness.mountOptions().enabled).toBe(true);
    expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(1);
    harness.cleanup();
    expect(harness.widget.destroy).toHaveBeenCalledTimes(1);
  });

  it('starts disabled without fetching, then re-enables from the widget toggle', async () => {
    const harness = await setup(false);

    await vi.waitFor(() =>
      expect(mocks.mountUsageWidget).toHaveBeenCalledTimes(1)
    );
    expect(harness.mountOptions().enabled).toBe(false);
    expect(mocks.fetchUsageResult).not.toHaveBeenCalled();

    harness.mountOptions().onEnabledChange(true);
    await flush();

    expect(harness.setMock).toHaveBeenCalledWith({ [ENABLED_KEY]: true });
    expect(harness.widget.setEnabled).toHaveBeenCalledWith(true);
    expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(1);
    harness.cleanup();
  });

  it('disabling from the widget persists the setting and clears usage state', async () => {
    const harness = await setup(true);
    await vi.waitFor(() =>
      expect(harness.widget.setUsage).toHaveBeenLastCalledWith(
        usage,
        false,
        null,
        null
      )
    );

    harness.mountOptions().onEnabledChange(false);
    await flush();

    expect(harness.setMock).toHaveBeenCalledWith({ [ENABLED_KEY]: false });
    expect(harness.widget.setEnabled).toHaveBeenCalledWith(false);
    expect(harness.widget.setUsage).toHaveBeenLastCalledWith(
      null,
      false,
      null,
      null
    );

    const calls = mocks.fetchUsageResult.mock.calls.length;
    document.dispatchEvent(new CustomEvent('claude-companion:refresh'));
    await flush();
    expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(calls);
    harness.cleanup();
  });

  it('reacts to sync storage changes and ignores other storage areas', async () => {
    const harness = await setup(true);
    await vi.waitFor(() =>
      expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(1)
    );

    harness.emitStorage(false, 'local');
    expect(harness.widget.setEnabled).not.toHaveBeenCalledWith(false);

    harness.emitStorage(false);
    expect(harness.widget.setEnabled).toHaveBeenCalledWith(false);
    expect(harness.widget.setUsage).toHaveBeenLastCalledWith(
      null,
      false,
      null,
      null
    );

    harness.emitStorage(true);
    await flush();
    expect(harness.widget.setEnabled).toHaveBeenLastCalledWith(true);
    expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(2);
    harness.cleanup();
  });

  it('force-refreshes on the widget event but rates-limits visibility refreshes', async () => {
    const harness = await setup(true);
    await vi.waitFor(() =>
      expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(1)
    );

    document.dispatchEvent(new CustomEvent('claude-companion:refresh'));
    await flush();
    expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(2);

    document.dispatchEvent(new Event('visibilitychange'));
    await flush();
    expect(mocks.fetchUsageResult).toHaveBeenCalledTimes(2);
    harness.cleanup();
  });

  it('passes informational notices through to the widget', async () => {
    const harness = await setup(true, {
      fetchResult: { data: null, error: null, notice: 'No tracked usage' },
    });

    await vi.waitFor(() =>
      expect(harness.widget.setUsage).toHaveBeenLastCalledWith(
        null,
        false,
        null,
        'No tracked usage'
      )
    );
    harness.cleanup();
  });

  it('passes structured fetch errors and details to the widget', async () => {
    const harness = await setup(true, {
      fetchResult: {
        data: null,
        error: { stage: 'usage', message: 'HTTP 500' },
      },
    });

    await vi.waitFor(() =>
      expect(harness.widget.setUsage).toHaveBeenLastCalledWith(
        null,
        true,
        'HTTP 500',
        null
      )
    );
    expect(mocks.warn).toHaveBeenCalledWith(
      'usage fetch failed',
      expect.objectContaining({ message: 'HTTP 500' })
    );
    harness.cleanup();
  });

  it('handles unexpected fetch exceptions', async () => {
    const harness = await setup(true, {
      fetchResult: new Error('boom'),
      fetchRejects: true,
    });

    await vi.waitFor(() =>
      expect(harness.widget.setUsage).toHaveBeenLastCalledWith(
        null,
        true,
        'Error: boom',
        null
      )
    );
    harness.cleanup();
  });

  it('does nothing outside claude.ai', async () => {
    const harness = await setup(true, { claudeUrl: false });
    await flush();

    expect(mocks.mountUsageWidget).not.toHaveBeenCalled();
    expect(harness.storageListeners).toHaveLength(0);
    harness.cleanup();
  });

  it('does not initialize twice when the guard is present', async () => {
    const harness = await setup(true, { guard: true });
    await flush();

    expect(mocks.mountUsageWidget).not.toHaveBeenCalled();
    harness.cleanup();
  });

  it('cleanup removes listeners, destroys the widget, and ignores late storage resolution', async () => {
    vi.resetModules();
    delete (globalThis as { chrome?: unknown }).chrome;
    vi.clearAllMocks();
    mocks.isClaudeUrl.mockReturnValue(true);
    const content = await import('../index');

    let resolveGet: ((stored: Record<string, unknown>) => void) | undefined;
    const removeListener = vi.fn();
    const widget = {
      setUsage: vi.fn(),
      setEnabled: vi.fn(),
      setExpanded: vi.fn(),
      destroy: vi.fn(),
    };
    mocks.mountUsageWidget.mockReturnValue(widget);
    (globalThis as { chrome?: unknown }).chrome = {
      runtime: { lastError: undefined },
      storage: {
        sync: {
          get: vi.fn(
            (
              _key: string,
              callback: (stored: Record<string, unknown>) => void
            ) => {
              resolveGet = callback;
            }
          ),
          set: vi.fn(),
        },
        onChanged: { addListener: vi.fn(), removeListener },
      },
    };

    const cleanup = content.init();
    cleanup();
    resolveGet?.({ [ENABLED_KEY]: true });
    await flush();

    expect(removeListener).toHaveBeenCalledTimes(1);
    expect(widget.destroy).not.toHaveBeenCalled();
    expect(mocks.mountUsageWidget).not.toHaveBeenCalled();
  });
});
