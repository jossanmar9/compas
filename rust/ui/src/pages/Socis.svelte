<script lang="ts">
  import { api, type Pagina, type SociFitxa, type TipusSoci } from '../lib/api';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { pot } from '../lib/sessio.svelte';
  import NumeroSoci from '../components/NumeroSoci.svelte';

  let cerca = $state('');
  let estat = $state('');
  let tipus = $state('');
  let pagina = $state(1);
  let dades = $state<Pagina<SociFitxa> | null>(null);
  let tipusSocis = $state<TipusSoci[]>([]);
  let temps: ReturnType<typeof setTimeout> | undefined;

  api.tipusSocis().then((r) => (tipusSocis = r));

  $effect(() => {
    cerca; estat; tipus; pagina;
    clearTimeout(temps);
    temps = setTimeout(async () => (dades = await api.socis({ cerca, estat: estat || undefined, tipus: tipus || undefined, pagina })), 150);
  });

  const darrera = $derived(dades ? Math.max(1, Math.ceil(dades.total / dades.per_pagina)) : 1);
</script>

<div class="cap-pagina">
  <h1>{t('ent.socis')}</h1>
  {#if pot('socis.edit')}
    <div class="accions">
      <a class="boto" href={enllac('soci-form')}>{t('app.nou_soci')}</a>
      <a class="boto secundari" href={enllac('imprimeix', { doc: 'full_alta' })}>{t('alta.boto')}</a>
    </div>
  {:else}
    <div class="accions"><a class="boto secundari" href={enllac('imprimeix', { doc: 'full_alta' })}>{t('alta.boto')}</a></div>
  {/if}
</div>

<div class="barra-filtres" role="search" aria-label={t('cerca.filtres')}>
  <input type="search" bind:value={cerca} oninput={() => (pagina = 1)} placeholder={t('cerca.placeholder')} aria-label={t('cerca.placeholder')} />
  <select bind:value={estat} onchange={() => (pagina = 1)} aria-label={t('camp.estat')}>
    <option value="">{t('app.actius')}</option>
    <option value="baixa">{t('app.de_baixa')}</option>
    <option value="tots">{t('app.tots')}</option>
  </select>
  <select bind:value={tipus} onchange={() => (pagina = 1)} aria-label={t('camp.tipus')}>
    <option value="">{t('camp.tipus')}: {t('app.tots').toLowerCase()}</option>
    {#each tipusSocis as tp}<option value={String(tp.id)}>{tp.nom}</option>{/each}
  </select>
</div>

{#if dades}
  {#if dades.files.length}
    <table class="taula responsiva">
      <thead><tr><th>{t('camp.numero')}</th><th>{t('camp.persona_id')}</th><th class="amaga-mobil">{t('camp.tipus')}</th><th class="amaga-mobil">{t('camp.data_alta')}</th><th class="amaga-mobil">{t('camp.telefon')}</th></tr></thead>
      <tbody>
        {#each dades.files as s}
          <tr onclick={() => vesA('persona', { id: s.persona_id! })}>
            <td><NumeroSoci numero={s.numero} baixa={s.estat === 'baixa'} /></td>
            <td><a href={enllac('persona', { id: s.persona_id! })}>{s.persona}</a></td>
            <td class="secundaria">{s.tipus_nom ?? ''}</td>
            <td class="amaga-mobil num">{dataLlegible(s.data_alta)}</td>
            <td class="amaga-mobil num">{s.telefon ?? ''}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if darrera > 1}
    <nav class="paginacio" aria-label={t('app.n_de_n', dades.pagina, darrera)}>
      <button class="secundari" disabled={pagina <= 1} onclick={() => pagina--}>{t('app.anterior')}</button>
      <span>{dades.total}, {t('app.n_de_n', dades.pagina, darrera)}</span>
      <button class="secundari" disabled={pagina >= darrera} onclick={() => pagina++}>{t('app.seguent')}</button>
    </nav>
    {/if}
  {:else}
    <p class="buit">{t('app.cap_soci')}</p>
  {/if}
{/if}
