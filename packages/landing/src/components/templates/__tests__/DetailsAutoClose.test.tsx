import { fireEvent, render } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import DetailsAutoClose from '../DetailsAutoClose';

describe('DetailsAutoClose', () => {
  it('closes an open details when clicking outside it', () => {
    const { container } = render(
      <DetailsAutoClose>
        <details open>
          <summary>s</summary>
          <p>body</p>
        </details>
      </DetailsAutoClose>
    );
    const details = container.querySelector('details')!;
    expect(details.hasAttribute('open')).toBe(true);
    fireEvent.click(document.body);
    expect(details.hasAttribute('open')).toBe(false);
  });

  it('keeps the details open when clicking inside it', () => {
    const { container } = render(
      <DetailsAutoClose>
        <details open>
          <summary>s</summary>
          <p>body</p>
        </details>
      </DetailsAutoClose>
    );
    const details = container.querySelector('details')!;
    fireEvent.click(container.querySelector('p')!);
    expect(details.hasAttribute('open')).toBe(true);
  });
});
