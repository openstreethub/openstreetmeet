import type { Counts, Translations } from './en';

export const translations: Translations = {
  'Could not load the rule presets: {reason}':
    'Die Regelvorlagen konnten nicht geladen werden: {reason}',
  Language: 'Sprache',
};

export const counts: Counts = {
  preset: { one: '{count} Regelvorlage', other: '{count} Regelvorlagen' },
};
