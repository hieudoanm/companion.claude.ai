import { afterEach, describe, expect, it, vi } from 'vitest';

const originalNodeEnv = process.env.NODE_ENV;

afterEach(() => {
  process.env.NODE_ENV = originalNodeEnv;
  vi.restoreAllMocks();
});

describe('createLogger', () => {
  it('writes prefixed and unprefixed messages outside production', async () => {
    process.env.NODE_ENV = 'test';
    vi.resetModules();
    const { createLogger } = await import('../logger');
    const info = vi.spyOn(console, 'info').mockImplementation(() => undefined);
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => undefined);

    createLogger('Content:').info('hello', 1);
    createLogger('').warn('plain');

    expect(info).toHaveBeenCalledWith(
      '[CLAUDE]',
      expect.stringMatching(/^\d{2}:\d{2}:\d{2}$/),
      'Content:',
      'hello',
      1
    );
    expect(warn).toHaveBeenCalledWith(
      '[CLAUDE]',
      expect.stringMatching(/^\d{2}:\d{2}:\d{2}$/),
      'plain'
    );
  });

  it('suppresses debug logging but keeps warnings in production', async () => {
    process.env.NODE_ENV = 'production';
    vi.resetModules();
    const { createLogger } = await import('../logger');
    const debug = vi
      .spyOn(console, 'debug')
      .mockImplementation(() => undefined);
    const error = vi
      .spyOn(console, 'error')
      .mockImplementation(() => undefined);

    const logger = createLogger('Content:');
    logger.debug('hidden');
    logger.log('hidden');
    logger.info('hidden');
    logger.error('visible');

    expect(debug).not.toHaveBeenCalled();
    expect(error).toHaveBeenCalledWith(
      '[CLAUDE]',
      expect.stringMatching(/^\d{2}:\d{2}:\d{2}$/),
      'Content:',
      'visible'
    );
  });
});
