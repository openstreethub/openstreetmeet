<script lang="ts">
  import { presetNames } from './lib/commands';
  import { i18n } from './lib/i18n/index.svelte';
  import LanguagePicker from './lib/LanguagePicker.svelte';

  $effect(() => {
    document.documentElement.lang = i18n.locale;
  });
</script>

<main>
  <h1>OpenStreetmeet</h1>
  <LanguagePicker />
  {#await presetNames() then names}
    <p>{i18n.count('preset', names.length)}</p>
    <ul>
      {#each names as name (name)}
        <li>{name}</li>
      {/each}
    </ul>
  {:catch reason}
    <p role="alert">
      {i18n.t('Could not load the rule presets: {reason}', { reason: String(reason) })}
    </p>
  {/await}
</main>
