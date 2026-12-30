/**
 * Texts of the UI in the user's language.
 *
 * Components call `i18n.t` with the English text and update when the language
 * changes. To add a text, list it in `en.ts` and translate it in the other
 * files. To add a language, add it to `locale.ts` and give it a file like
 * `fr.ts`.
 */

import * as de from './de';
import { counts, type Counts, type Message, type Translations } from './en';
import * as fr from './fr';
import * as it from './it';
import { preferredLocale, saveLocale, type Locale } from './locale';
import * as pl from './pl';

type Values = Record<string, string | number>;

type Placeholders<T extends string> = T extends `${string}{${infer Name}}${infer Rest}`
  ? Name | Placeholders<Rest>
  : never;

type Arguments<T extends Message> = [Placeholders<T>] extends [never]
  ? []
  : [values: Record<Placeholders<T>, string | number>];

const languages: Record<Locale, { translations?: Translations; counts: Counts }> = {
  en: { counts },
  fr,
  de,
  it,
  pl,
};

function fill(text: string, values: Values = {}): string {
  return text.replace(/\{(\w+)\}/g, (placeholder, name: string) =>
    String(values[name] ?? placeholder)
  );
}

class I18n {
  #locale = $state<Locale>(preferredLocale());

  get locale(): Locale {
    return this.#locale;
  }

  /** Switches the UI to another language and remembers it. */
  set locale(locale: Locale) {
    this.#locale = locale;
    saveLocale(locale);
  }

  /** Translates a text and fills its `{placeholders}`. */
  t<T extends Message>(message: T, ...[values]: Arguments<T>): string {
    return fill(languages[this.locale].translations?.[message] ?? message, values);
  }

  /** Returns a counted text, such as "2 rule presets". */
  count(kind: keyof Counts, count: number): string {
    const forms = languages[this.locale].counts[kind];
    const form = forms[new Intl.PluralRules(this.locale).select(count)] ?? forms.other;
    return fill(form, { count: this.number(count) });
  }

  /** Writes a number the way the language does, such as "72,5" in French. */
  number(value: number): string {
    return new Intl.NumberFormat(this.locale).format(value);
  }
}

export const i18n = new I18n();
