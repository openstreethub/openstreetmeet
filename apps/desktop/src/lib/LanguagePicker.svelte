<script lang="ts">
  import { i18n } from './i18n/index.svelte';
  import { LANGUAGE_NAMES, LOCALES } from './i18n/locale';
</script>

<label>
  {i18n.t('Language')}
  <select bind:value={i18n.locale}>
    {#each LOCALES as locale (locale)}
      <option value={locale} lang={locale}>{LANGUAGE_NAMES[locale]}</option>
    {/each}
  </select>
</label>
