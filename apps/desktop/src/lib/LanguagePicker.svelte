<script lang="ts">
  import { i18n } from './i18n/index.svelte';
  import { LANGUAGE_NAMES, LOCALES } from './i18n/locale';
</script>

<label class="flex items-center gap-2 text-meta text-secondary">
  {i18n.t('Language')}
  <select
    bind:value={i18n.locale}
    class="h-control border border-stroke bg-surface px-2 text-ink hover:bg-surface-hover"
  >
    {#each LOCALES as locale (locale)}
      <option value={locale} lang={locale}>{LANGUAGE_NAMES[locale]}</option>
    {/each}
  </select>
</label>
