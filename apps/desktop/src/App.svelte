<script lang="ts">
  import { presetNames } from './lib/commands';
</script>

<main>
  <h1>OpenStreetmeet</h1>
  {#await presetNames() then names}
    <ul>
      {#each names as name (name)}
        <li>{name}</li>
      {/each}
    </ul>
  {/await}
</main>
