import type { UsageData, UsageWindow } from '@/shared/messages';

export type FetchLike = (
  input: string,
  init?: { credentials?: RequestCredentials }
) => Promise<{ ok: boolean; status?: number; json(): Promise<unknown> }>;

export interface UsageError {
  stage: 'organizations' | 'organization-id' | 'usage' | 'parse';
  status?: number;
  message: string;
}

export interface UsageResult {
  data: UsageData | null;
  error: UsageError | null;
  /** Informational message when the API answered but has no usage data. */
  notice?: string | null;
}

interface WindowDef {
  key: string;
  label: string;
  short: string;
}

const WINDOW_DEFS: WindowDef[] = [
  { key: 'five_hour', label: '5-hour session', short: '5h' },
  { key: 'seven_day', label: 'Weekly', short: '7d' },
  { key: 'seven_day_opus', label: 'Weekly · Opus', short: 'Opus' },
  { key: 'seven_day_sonnet', label: 'Weekly · Sonnet', short: 'Sonnet' },
];

const ORGANIZATIONS_ENDPOINT = '/api/organizations';

const usageEndpoint = (orgId: string): string =>
  `/api/organizations/${encodeURIComponent(orgId)}/usage`;

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null;

interface OrgCandidate {
  id: string;
  capabilities: string[];
}

const orgEntriesFrom = (payload: unknown): OrgCandidate[] => {
  const list = Array.isArray(payload)
    ? payload
    : isRecord(payload) && Array.isArray(payload.data)
      ? payload.data
      : isRecord(payload) && Array.isArray(payload.organizations)
        ? payload.organizations
        : [];
  const entries: OrgCandidate[] = [];
  for (const item of list) {
    if (!isRecord(item)) continue;
    const id = item.uuid ?? item.organization_uuid ?? item.id;
    const idStr =
      typeof id === 'number' && Number.isFinite(id)
        ? String(id)
        : typeof id === 'string' && id.length > 0
          ? id
          : null;
    if (!idStr) continue;
    const capabilities = Array.isArray(item.capabilities)
      ? item.capabilities.filter((c): c is string => typeof c === 'string')
      : [];
    entries.push({ id: idStr, capabilities });
  }
  return entries;
};

const ACTIVE_ORG_COOKIE = 'lastActiveOrg';

const cookieValue = (name: string): string | null => {
  if (typeof document === 'undefined') return null;
  const match = document.cookie.match(new RegExp(`(?:^|;\\s*)${name}=([^;]+)`));
  return match ? decodeURIComponent(match[1]) : null;
};

/**
 * Order org candidates so the claude.ai "chat" org is queried first —
 * API-console orgs return an all-null usage template instead of real data.
 * Falls back to the `lastActiveOrg` cookie, then declaration order.
 */
const orgCandidatesFrom = (payload: unknown): OrgCandidate[] => {
  const entries = orgEntriesFrom(payload);
  const activeOrg = cookieValue(ACTIVE_ORG_COOKIE);
  const rank = (entry: OrgCandidate): number => {
    if (entry.capabilities.includes('chat')) return 0;
    if (activeOrg && entry.id === activeOrg) return 1;
    return 2;
  };
  return [...entries].sort((a, b) => rank(a) - rank(b));
};

/**
 * The API reports utilization either as a 0-100 percentage or a 0-1 fraction
 * depending on the endpoint version — normalise both to 0-100.
 */
export const parseUtilization = (value: unknown): number | null => {
  const num = typeof value === 'string' ? Number(value) : value;
  if (typeof num !== 'number' || !Number.isFinite(num) || num < 0) {
    return null;
  }
  const percent = num <= 1 ? num * 100 : num;
  return Math.min(100, Math.round(percent * 10) / 10);
};

const ENVELOPE_KEYS = ['data', 'usage', 'result', 'limits'] as const;

/**
 * Locate the record that actually holds the window entries — the API may wrap
 * them in an envelope (`{data: {...}}`, `{usage: {...}}`) depending on version.
 */
const windowsRecord = (payload: unknown): Record<string, unknown> | null => {
  if (!isRecord(payload)) return null;
  if (WINDOW_DEFS.some((def) => isRecord(payload[def.key]))) return payload;
  for (const key of ENVELOPE_KEYS) {
    const inner = payload[key];
    if (
      isRecord(inner) &&
      WINDOW_DEFS.some((def) => isRecord(inner[def.key]))
    ) {
      return inner;
    }
  }
  return null;
};

const utilizationOf = (node: Record<string, unknown>): number | null => {
  for (const key of ['utilization', 'percent', 'percentage'] as const) {
    const percent = parseUtilization(node[key]);
    if (percent !== null) return percent;
  }
  return null;
};

const resetsAtOf = (node: Record<string, unknown>): string | null => {
  for (const key of ['resets_at', 'resetsAt', 'reset_at'] as const) {
    const value = node[key];
    if (typeof value === 'string') return value;
  }
  return null;
};

export const parseUsage = (payload: unknown): UsageWindow[] => {
  const record = windowsRecord(payload);
  if (!record) return [];
  const windows: UsageWindow[] = [];
  for (const def of WINDOW_DEFS) {
    const node = record[def.key];
    if (!isRecord(node)) continue;
    const percent = utilizationOf(node);
    if (percent === null) continue;
    windows.push({
      id: def.key,
      label: def.label,
      short: def.short,
      percent,
      resetsAt: resetsAtOf(node),
    });
  }
  return windows;
};

/** True when the payload carries the known window keys (values may be null). */
const hasWindowSchema = (payload: unknown): boolean => {
  if (!isRecord(payload)) return false;
  if (WINDOW_DEFS.some((def) => def.key in payload)) return true;
  return ENVELOPE_KEYS.some((key) => {
    const inner = payload[key];
    return isRecord(inner) && WINDOW_DEFS.some((def) => def.key in inner);
  });
};

/** Compact description of an unrecognised payload for diagnostics. */
const shapeSummary = (payload: unknown): string => {
  if (Array.isArray(payload)) return `array[${payload.length}]`;
  if (!isRecord(payload)) return typeof payload;
  const parts: string[] = [];
  for (const key of Object.keys(payload).slice(0, 15)) {
    const value = payload[key];
    if (isRecord(value)) {
      const sub = Object.keys(value).slice(0, 8).join(',');
      parts.push(`${key}{${sub}}`);
    } else {
      parts.push(`${key}:${value === null ? 'null' : typeof value}`);
    }
  }
  return parts.length > 0 ? parts.join(' ') : 'empty object';
};

const defaultFetch: FetchLike = (input, init) =>
  fetch(input, { credentials: 'include', ...init });

const fail = (
  stage: UsageError['stage'],
  message: string,
  status?: number
): UsageResult => ({
  data: null,
  error: { stage, status, message },
});

/**
 * Same-origin fetch chain: resolve the organization id, then its usage
 * windows. Returns a structured error describing which stage failed so the
 * UI can show something more useful than a generic "unavailable".
 */
export const fetchUsageResult = async (
  fetchImpl: FetchLike = defaultFetch
): Promise<UsageResult> => {
  let orgsResponse: Awaited<ReturnType<FetchLike>>;
  try {
    orgsResponse = await fetchImpl(ORGANIZATIONS_ENDPOINT);
  } catch (err) {
    return fail('organizations', `request failed: ${String(err)}`);
  }
  if (!orgsResponse.ok) {
    return fail(
      'organizations',
      `GET ${ORGANIZATIONS_ENDPOINT} → HTTP ${orgsResponse.status ?? 'error'}`,
      orgsResponse.status
    );
  }

  let orgPayload: unknown;
  try {
    orgPayload = await orgsResponse.json();
  } catch {
    return fail('organizations', 'organizations response was not JSON');
  }
  const orgCandidates = orgCandidatesFrom(orgPayload);
  if (orgCandidates.length === 0) {
    return fail(
      'organization-id',
      `no organization found in response (${shapeSummary(orgPayload)})`
    );
  }

  // Try each organization — accounts with multiple orgs may have usage
  // enabled on a different org than the first one listed.
  let lastFetchError: UsageResult | null = null;
  let lastPayload: unknown = null;
  for (const { id: orgId } of orgCandidates) {
    const endpoint = usageEndpoint(orgId);
    let usageResponse: Awaited<ReturnType<FetchLike>>;
    try {
      usageResponse = await fetchImpl(endpoint);
    } catch (err) {
      lastFetchError = fail('usage', `request failed: ${String(err)}`);
      continue;
    }
    if (!usageResponse.ok) {
      lastFetchError = fail(
        'usage',
        `GET ${endpoint} → HTTP ${usageResponse.status ?? 'error'}`,
        usageResponse.status
      );
      continue;
    }

    let usagePayload: unknown;
    try {
      usagePayload = await usageResponse.json();
    } catch {
      lastFetchError = fail('usage', 'usage response was not JSON');
      continue;
    }
    const windows = parseUsage(usagePayload);
    if (windows.length > 0) {
      return { data: { windows, fetchedAt: Date.now() }, error: null };
    }
    lastPayload = usagePayload;
  }

  if (lastFetchError) return lastFetchError;
  // The API answered with the standard window schema but every window is
  // null — the account has no tracked usage (e.g. free plan). Surface that
  // as an informational notice rather than a parse error.
  if (hasWindowSchema(lastPayload)) {
    return {
      data: null,
      error: null,
      notice:
        'Usage stats are not available for this account — they may only be reported on paid plans.',
    };
  }
  const orgSummary = orgCandidates
    .map((c) => `${c.capabilities.join('+') || 'no-caps'}`)
    .join(', ');
  return fail(
    'parse',
    `usage response had no recognised windows (${shapeSummary(lastPayload)}; orgs tried: ${orgCandidates.length} [${orgSummary}])`
  );
};

/**
 * Convenience wrapper returning only the data (null on any failure).
 */
export const fetchUsage = async (
  fetchImpl: FetchLike = defaultFetch
): Promise<UsageData | null> => (await fetchUsageResult(fetchImpl)).data;
