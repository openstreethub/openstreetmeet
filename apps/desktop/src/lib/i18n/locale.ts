export const LOCALES = ['en', 'fr', 'de', 'it', 'pl'] as const;
export type Locale = (typeof LOCALES)[number];

export const LANGUAGE_NAMES: Record<Locale, string> = {
  en: 'English',
  fr: 'Français',
  de: 'Deutsch',
  it: 'Italiano',
  pl: 'Polski',
};

const STORAGE_KEY = 'locale';

export function isLocale(value: unknown): value is Locale {
  return LOCALES.some((locale) => locale === value);
}

/** Returns the language the user chose, or the first one of the computer that the app has. */
export function preferredLocale(): Locale {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (isLocale(saved)) return saved;
  return navigator.languages.map((tag) => tag.split('-')[0]).find(isLocale) ?? 'en';
}

/** Remembers the language for the next time the app starts. */
export function saveLocale(locale: Locale): void {
  localStorage.setItem(STORAGE_KEY, locale);
}
