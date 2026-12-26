import { render } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import Terminal from '../Terminal';

describe('Terminal', () => {
  it('renders prompt lines with command tokenization', () => {
    const { container } = render(
      <Terminal
        lines={[
          '$ curl -fsSL https://x.test/install.sh | bash',
          '# comment',
          'plain output line',
          '$ ./bin/run --flag KEY=value "quoted string" \'single\'',
          'error: something FAILED fatally',
          'GET localhost:8080/api 200',
          '{"key": "value", "n": 1}',
          '$ env MY_TOKEN=abc make build',
        ]}
      />
    );
    expect(container.querySelectorAll('pre').length).toBe(8);
    expect(container.innerHTML).toContain('curl');
    expect(container.innerHTML).toContain('https://x.test/install.sh');
    expect(container.innerHTML).toContain('mockup-code');
  });

  it('handles empty input and bare prompts', () => {
    const { container } = render(<Terminal lines={[]} />);
    expect(container.querySelector('.mockup-code')).toBeTruthy();
    const { container: c2 } = render(<Terminal lines={['$', '>']} />);
    expect(c2.querySelectorAll('pre').length).toBe(2);
  });

  it('applies custom className', () => {
    const { container } = render(<Terminal lines={['x']} className="extra" />);
    expect(container.querySelector('.mockup-code')?.className).toContain(
      'extra'
    );
  });
});
