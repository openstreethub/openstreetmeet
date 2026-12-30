import { mockIPC } from '@tauri-apps/api/mocks';
import { fireEvent, render, screen } from '@testing-library/svelte';
import { beforeEach, expect, test } from 'vitest';

import App from './App.svelte';
import { i18n } from './lib/i18n/index.svelte';

beforeEach(() => {
  i18n.locale = 'en';
  mockIPC((command) =>
    command === 'preset_names' ? ['FinalRep 2027.1', 'FNSL March 2026'] : null
  );
});

test('lists the presets sent by the app', async () => {
  render(App);

  const presets = await screen.findAllByRole('listitem');
  expect(presets.map((preset) => preset.textContent)).toEqual([
    'FinalRep 2027.1',
    'FNSL March 2026',
  ]);
});

test.each([
  ['en', 'Language', '2 rule presets'],
  ['fr', 'Langue', '2 règlements prédéfinis'],
  ['de', 'Sprache', '2 Regelvorlagen'],
  ['it', 'Lingua', '2 regolamenti predefiniti'],
  ['pl', 'Język', '2 szablony zasad'],
])('switches every text to %s', async (locale, label, presets) => {
  render(App);
  await screen.findByText('2 rule presets');

  await fireEvent.change(screen.getByRole('combobox'), { target: { value: locale } });

  expect(screen.getByLabelText(label)).toHaveProperty('value', locale);
  expect(screen.getByText(presets)).toBeTruthy();
  expect(document.documentElement.lang).toBe(locale);
});

test('says why the presets could not be loaded', async () => {
  mockIPC(() => Promise.reject('no answer'));

  render(App);

  const alert = await screen.findByRole('alert');
  expect(alert.textContent?.trim()).toBe('Could not load the rule presets: no answer');
});
