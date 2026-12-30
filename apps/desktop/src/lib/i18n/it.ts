import type { Counts, Translations } from './en';

export const translations: Translations = {
  'Could not load the rule presets: {reason}':
    'Impossibile caricare i regolamenti predefiniti: {reason}',
  Language: 'Lingua',
};

export const counts: Counts = {
  preset: { one: '{count} regolamento predefinito', other: '{count} regolamenti predefiniti' },
};
