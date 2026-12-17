<script lang="ts">
  // Un camp de formulari: etiqueta, control, ajuda i error, lligats per a lectors de pantalla
  import type { Snippet } from 'svelte';
  let { id, etiqueta, ajuda = '', error = '', obligatori = false, children }: {
    id: string; etiqueta: string; ajuda?: string; error?: string; obligatori?: boolean; children: Snippet;
  } = $props();
</script>

<div class="camp">
  <label for={id}>{etiqueta}{#if obligatori}<span class="obligatori" aria-hidden="true"> *</span>{/if}</label>
  {@render children()}
  {#if error}<span class="error-camp" id="{id}-error" role="alert">{error}</span>{/if}
  {#if ajuda}<span class="ajuda" id="{id}-ajuda">{ajuda}</span>{/if}
</div>

<style>
  .obligatori { color: var(--llauto); }
</style>
