<script lang="ts">
  import { api, type Pagina, type PersonaFitxa } from '../lib/api';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../lib/rutes.svelte';
  import { pot } from '../lib/sessio.svelte';

  let cerca = $state(ruta.params.q ?? '');
  let filtre = $state(ruta.params.f ?? '');
  let pagina = $state(1);
  let dades = $state<Pagina<PersonaFitxa> | null>(null);
  let temps: ReturnType<typeof setTimeout> | undefined;

  async function carrega() {
    dades = await api.persones({ cerca, filtre: filtre || undefined, pagina });
  }

  $effect(() => {
    // Quan canvia la cerca, el filtre o la pàgina
    cerca; filtre; pagina;
    clearTimeout(temps);
    temps = setTimeout(carrega, 150);
  });

  const filtres = [
    ['', 'app.actives'], ['inactius', 'app.inactives'], ['tots', 'app.totes'],
    ['incomplets', 'filtre.incomplets'], ['imatge_pendent', 'filtre.imatge_pendent'], ['imatge_no', 'filtre.imatge_no'],
  ];
  const darrera = $derived(dades ? Math.max(1, Math.ceil(dades.total / dades.per_pagina)) : 1);
</script>

<div class="cap-pagina">
  <h1>{t('ent.persones')}</h1>
  {#if pot('persones.edit')}
    <div class="accions"><a class="boto" href={enllac('persona-form')}>{t('app.nova_persona')}</a></div>
  {/if}
</div>

<div class="barra-filtres" role="search" aria-label={t('cerca.filtres')}>
  <input type="search" bind:value={cerca} oninput={() => (pagina = 1)} placeholder={t('app.cerca_persona')} aria-label={t('app.cerca_persona')} />
  <select bind:value={filtre} onchange={() => (pagina = 1)} aria-label={t('camp.estat')}>
    {#each filtres as [v, clau]}<option value={v}>{t(clau)}</option>{/each}
  </select>
</div>

{#if dades}
  {#if dades.files.length}
    <table class="taula responsiva">
      <thead>
        <tr><th>{t('camp.nom')}</th><th>{t('camp.telefon')}</th><th class="amaga-mobil">{t('camp.email')}</th><th class="amaga-mobil">{t('camp.poblacio')}</th><th class="amaga-mobil">{t('camp.data_naixement')}</th></tr>
      </thead>
      <tbody>
        {#each dades.files as p}
          <tr onclick={() => vesA('persona', { id: p.id! })}>
            <td>
              <a href={enllac('persona', { id: p.id! })}>{p.nom_complet}</a>
              {#if p.falten.length}<span class="marca-falten" title={t('persona.falten', p.falten.join(', '))}>{t('app.falten')}</span>{/if}
              {#if !p.actiu}<small class="inactiva">{t('app.inactives').toLowerCase()}</small>{/if}
            </td>
            <td class="num">{p.telefon ?? ''}</td>
            <td class="amaga-mobil">{p.email ?? ''}</td>
            <td class="secundaria curt">{p.poblacio ?? ''}</td>
            <td class="amaga-mobil num">{dataLlegible(p.data_naixement)}</td>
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
    <p class="buit">{t('app.cap_resultat')}</p>
  {/if}
{/if}

<style>
  .inactiva { margin-left: 6px; color: var(--alerta); }
</style>
