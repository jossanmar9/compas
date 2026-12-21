<script lang="ts">
  let { numero, baixa = false }: { numero: string | null | undefined; baixa?: boolean } = $props();
</script>

{#if numero}<span class={['num-soci', { baixa }]}>{numero}</span>{/if}
