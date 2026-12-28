export const ENABLED_KEY = 'enabled';

export interface UsageWindow {
  id: string;
  label: string;
  short: string;
  percent: number;
  resetsAt: string | null;
}

export interface UsageData {
  windows: UsageWindow[];
  fetchedAt: number;
}
