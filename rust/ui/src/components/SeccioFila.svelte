<script lang="ts">
  // Seccions pròpies d'algunes fitxes: les existències d'un uniforme per talla
  import { api, type Fila } from '../lib/api';
  import { t } from '../lib/i18n.svelte';

  let { entitat, fila }: { entitat: string; fila: Fila } = $props();
  let existencies = $state<[string, number, number, number][] | null>(null);
  $effect(() => {
    existencies = null;
    if (entitat === 'uniformes') api.existencies(Number(fila.id)).then((r) => (existencies = r));
  });
  const total = (i: number) => (existencies ?? []).reduce((s, x) => s + (x[i] as number), 0);
</script>

{#if existencies}
  <section class="superficie">
    <h2>{t('unif.existencies')}</h2>
    {#if existencies.length}
      <table class="taula">
        <thead><tr><th>{t('camp.talla')}</th><th class="num">{t('unif.total')}</th><th class="num">{t('unif.en_prestec')}</th><th class="num">{t('unif.disponibles')}</th></tr></thead>
        <tbody>
          {#each existencies as [talla, tot, prest, disp]}
            <tr>
              <td>{talla || t('unif.sense_talla')}</td>
              <td class="num" class:neg={tot < 0}>{tot}</td>
              <td class="num">{prest}</td>
              <td class="num" class:neg={disp < 0} class:esgotat={disp === 0}>{disp}</td>
            </tr>
          {/each}
        </tbody>
        <tfoot><tr><td>{t('total')}</td><td class="num">{total(1)}</td><td class="num">{total(2)}</td><td class="num">{total(3)}</td></tr></tfoot>
      </table>
    {:else}
      <p class="suau">{t('unif.sense_moviments')}</p>
    {/if}
  </section>
{/if}

<style>
  h2 { margin: 0 0 12px; }
  .taula { max-width: 640px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; }
  .neg { color: var(--alerta); font-weight: 700; }
  .esgotat { color: var(--suau); }
  .taula tbody tr { cursor: default; }
  tfoot td { padding: 10px 14px; border-top: 2px solid var(--linia-forta); font-weight: 700; }
</style>
