import { afterEach, beforeEach, expect, test, vi } from 'vitest';

import * as de from './de';
import { messages } from './en';
import * as fr from './fr';
import { i18n } from './index.svelte';
import * as it from './it';
import { preferredLocale } from './locale';
import * as pl from './pl';

beforeEach(() => localStorage.clear());
afterEach(() => vi.restoreAllMocks());

const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();

test.each(Object.entries({ fr, de, it, pl }))(
  'translates every text and keeps its placeholders in %s',
  (_, { translations }) => {
    for (const message of messages) {
      expect(translations[message].trim(), message).not.toBe('');
      expect(placeholders(translations[message]), message).toEqual(placeholders(message));
    }
  }
);

test.each([
  [['fr-CA', 'en'], 'fr'],
  [['es', 'pl-PL', 'en'], 'pl'],
  [['es'], 'en'],
  [[], 'en'],
])('starts with the language of a computer set to %j', (languages, expected) => {
  vi.spyOn(navigator, 'languages', 'get').mockReturnValue(languages);
  expect(preferredLocale()).toBe(expected);
});

test('remembers the chosen language', () => {
  i18n.locale = 'it';
  expect(preferredLocale()).toBe('it');
});

test('ignores a saved language that the app does not have', () => {
  vi.spyOn(navigator, 'languages', 'get').mockReturnValue(['de']);
  localStorage.setItem('locale', 'es');
  expect(preferredLocale()).toBe('de');
});

test('fills placeholders with the text as given', () => {
  i18n.locale = 'fr';
  expect(i18n.t('Could not load the rule presets: {reason}', { reason: '$& {reason}' })).toBe(
    'Impossible de charger les règlements prédéfinis : $& {reason}'
  );
});

test('writes numbers the way the language does', () => {
  i18n.locale = 'fr';
  expect(i18n.number(72.5)).toBe('72,5');
  i18n.locale = 'en';
  expect(i18n.number(72.5)).toBe('72.5');
});

test.each([
  [1, '1 szablon zasad'],
  [2, '2 szablony zasad'],
  [5, '5 szablonów zasad'],
  [22, '22 szablony zasad'],
])('uses the Polish plural form for %i', (count, expected) => {
  i18n.locale = 'pl';
  expect(i18n.count('preset', count)).toBe(expected);
});
