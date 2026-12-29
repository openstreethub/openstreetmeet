import { mockIPC } from '@tauri-apps/api/mocks';
import { render, screen } from '@testing-library/svelte';
import { expect, test } from 'vitest';

import App from './App.svelte';

test('lists the presets sent by the app', async () => {
  mockIPC((command) =>
    command === 'preset_names' ? ['FinalRep 2027.1', 'FNSL March 2026'] : null
  );

  render(App);

  const presets = await screen.findAllByRole('listitem');
  expect(presets.map((preset) => preset.textContent)).toEqual([
    'FinalRep 2027.1',
    'FNSL March 2026',
  ]);
});
