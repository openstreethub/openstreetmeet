<script lang="ts">
  import { presetNames } from './lib/commands';
  import { i18n } from './lib/i18n/index.svelte';
  import LanguagePicker from './lib/LanguagePicker.svelte';

  $effect(() => {
    document.documentElement.lang = i18n.locale;
  });
</script>

<main class="p-shell text-body">
  <header class="flex items-center justify-between">
    <h1 class="text-title font-semibold">OpenStreetmeet</h1>
    <LanguagePicker />
  </header>
  {#await presetNames() then names}
    <p class="mt-section text-secondary">{i18n.count('preset', names.length)}</p>
    <ul class="mt-2 divide-y divide-stroke border border-stroke bg-surface">
      {#each names as name (name)}
        <li class="p-panel">{name}</li>
      {/each}
    </ul>
  {:catch reason}
    <p role="alert" class="mt-section text-danger">
      {i18n.t('Could not load the rule presets: {reason}', { reason: String(reason) })}
    </p>
  {/await}
</main>
