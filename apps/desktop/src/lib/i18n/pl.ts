import type { Counts, Translations } from './en';

export const translations: Translations = {
  'Could not load the rule presets: {reason}': 'Nie udało się wczytać szablonów zasad: {reason}',
  Language: 'Język',
};

export const counts: Counts = {
  preset: {
    one: '{count} szablon zasad',
    few: '{count} szablony zasad',
    many: '{count} szablonów zasad',
    other: '{count} szablonu zasad',
  },
};
