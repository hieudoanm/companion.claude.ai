const CLAUDE_HOST = /(^|\.)claude\.ai$/;

export const isClaudeUrl = (url: string): boolean => {
  try {
    return CLAUDE_HOST.test(new URL(url).hostname);
  } catch {
    return false;
  }
};
