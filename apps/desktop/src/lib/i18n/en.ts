/** Every text of the UI, in English. The English text is also the key of its translations. */
export const messages = ['Could not load the rule presets: {reason}', 'Language'] as const;

export type Message = (typeof messages)[number];

/** The translation of every text in one language. */
export type Translations = Record<Message, string>;

/** The plural forms of a counted text. `Intl.PluralRules` tells which one a number takes. */
type PluralForms = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };

/** The texts that change with a number. */
export type Counts = Record<'preset', PluralForms>;

export const counts: Counts = {
  preset: { one: '{count} rule preset', other: '{count} rule presets' },
};
