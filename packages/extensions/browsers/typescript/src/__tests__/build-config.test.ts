import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';

const readPackageFile = (path: string): string =>
  readFileSync(resolve(process.cwd(), path), 'utf8');

describe('build packaging configuration', () => {
  it('enables v8 coverage with 80 percent thresholds', () => {
    const packageJson = JSON.parse(readPackageFile('package.json')) as {
      scripts: Record<string, string | undefined>;
      devDependencies: Record<string, string | undefined>;
    };
    const vitestConfig = readPackageFile('vitest.config.mts');

    expect(packageJson.scripts.test).toBe('vitest run --coverage');
    expect(packageJson.scripts['test:coverage']).toBe('vitest run --coverage');
    expect(packageJson.devDependencies['@vitest/coverage-v8']).toBe('5.1.2');
    for (const metric of ['statements', 'branches', 'functions', 'lines']) {
      expect(vitestConfig).toContain(`${metric}: 80`);
    }
  });

  it('delegates the build to the Makefile, which runs webpack', () => {
    const packageJson = JSON.parse(readPackageFile('package.json')) as {
      scripts: Record<string, string | undefined>;
    };
    const makefile = readPackageFile('Makefile');

    expect(packageJson.scripts.build).toBe('make build');
    expect(makefile).toContain('pnpm exec webpack --config webpack.config.ts');
    expect(packageJson.scripts.prebuild).toBeUndefined();
    expect(packageJson.scripts.postbuild).toBeUndefined();
  });

  it('recreates zip artifacts instead of updating stale archives', () => {
    const makefile = readPackageFile('Makefile');

    expect(makefile).toContain(
      'rm -f $(ARTIFACTS_V2)/$(NAME).zip $(ARTIFACTS_V3)/$(NAME).zip'
    );
  });

  it('configures the src import alias consistently across tooling', () => {
    const tsconfig = JSON.parse(readPackageFile('tsconfig.json')) as {
      compilerOptions: { paths?: Record<string, string[]> };
    };
    const webpackConfig = readPackageFile('webpack.config.ts');
    const vitestConfig = readPackageFile('vitest.config.mts');

    expect(tsconfig.compilerOptions.paths?.['@/*']).toEqual(['./src/*']);
    expect(webpackConfig).toContain("'@': path.resolve(process.cwd(), 'src')");
    expect(vitestConfig).toContain("'@': fileURLToPath");
  });

  it('builds only the content entry and no longer ships popup files', () => {
    const webpackConfig = readPackageFile('webpack.config.ts');

    expect(webpackConfig).toContain("content: './src/content/index.ts'");
    expect(webpackConfig).not.toContain('./src/popup/index.ts');
    expect(existsSync(resolve(process.cwd(), 'src/popup/index.ts'))).toBe(
      false
    );
    expect(existsSync(resolve(process.cwd(), 'public/popup.html'))).toBe(false);
    expect(existsSync(resolve(process.cwd(), 'public/popup.css'))).toBe(false);
  });

  it('uses the Claude Companion product and artifact names', () => {
    const makefile = readPackageFile('Makefile');
    expect(makefile).toContain('NAME = claude-companion');

    for (const version of ['v2', 'v3']) {
      const manifest = JSON.parse(
        readPackageFile(`public/manifest/${version}/manifest.json`)
      ) as {
        name?: string;
        action?: unknown;
        browser_action?: unknown;
        browser_specific_settings?: { gecko?: { id?: string } };
      };
      expect(manifest.name).toBe('Claude Companion');
      expect(manifest.action).toBeUndefined();
      expect(manifest.browser_action).toBeUndefined();
      expect(manifest.browser_specific_settings?.gecko?.id).toBe(
        'claude-companion@hieudoanm.github.io'
      );
    }
  });
});
