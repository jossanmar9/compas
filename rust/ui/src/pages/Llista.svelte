<script lang="ts">
  // La llista d'una entitat genèrica (alumnes, cursos, grups…): cerca, filtres i pàgines
  import { api, comError, type Esquema, type Fila, type Pagina } from '../lib/api';
  import { deNom, euros, t, valorLlegible } from '../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../lib/rutes.svelte';
  import { pot } from '../lib/sessio.svelte';
  import { descarrega } from '../lib/descarrega';

  let { entitat, filtreInicial = '' }: { entitat: string; filtreInicial?: string } = $props();

  let esquema = $state<Esquema | null>(null);
  let cerca = $state('');
  let filtre = $state('');
  let pagina = $state(1);
  let dades = $state<Pagina<Fila> | null>(null);
  let error = $state('');
  let temps: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    const e = entitat;
    esquema = null;
    dades = null;
    cerca = '';
    filtre = ruta.params.filtre ?? filtreInicial;
    pagina = 1;
    api.esquema(e).then((r) => (esquema = r)).catch((x) => (error = comError(x).missatge));
  });

  $effect(() => {
    cerca; filtre; pagina; esquema;
    if (!esquema) return;
    clearTimeout(temps);
    temps = setTimeout(async () => {
      try {
        dades = await api.llista(entitat, { cerca, filtre: filtre || undefined, pagina });
      } catch (x) {
        error = comError(x).missatge;
      }
    }, 150);
  });

  const columnes = $derived(esquema ? esquema.camps.filter((c) => c.llista && !(esquema!.persona && c.nom === 'persona_id')) : []);
  const darrera = $derived(dades ? Math.max(1, Math.ceil(dades.total / dades.per_pagina)) : 1);
</script>

{#if error}<div class="avis error" role="alert">{error}</div>{/if}
{#if esquema}
  <div class="cap-pagina">
    <h1>{esquema.titol}</h1>
    {#if entitat === 'documents'}
      <div class="accions"><a class="boto secundari" href={enllac('imprimeix', { doc: 'rgpd' })}>{t('rgpd.boto')}</a></div>
    {:else if entitat === 'agrupacions' && pot('dades.exporta')}
      <div class="accions"><button class="secundari" onclick={() => descarrega((d) => api.assistencia(null, d))}>{t('assist.boto_totes')}</button></div>
    {:else if entitat === 'comunicats'}
      <div class="accions"><a class="boto" href={enllac('comunicats')}>{t('inici.accio_comunicat')}</a></div>
    {:else if entitat === 'carrecs'}
      <div class="accions"><a class="boto secundari" href={enllac('junta')}>{t('menu.junta')}</a></div>
    {/if}
    {#if esquema.pot_editar && !esquema.nomes_lectura}
      <div class="accions">
        {#if entitat === 'alumnes'}
          <a class="boto" href={enllac('alta-alumne')}>{t('altaal.titol', deNom(esquema.titol1.toLowerCase()))}</a>
          <a class="boto secundari" href={enllac('fila-form', { e: entitat })}>{t('app.de_persona_existent')}</a>
        {:else if entitat === 'subvencions'}
          <a class="boto" href={enllac('fila-form', { e: entitat })}>{t('afegeix')}: {esquema.titol1.toLowerCase()}</a>
          <a class="boto secundari" href={enllac('llista', { e: 'organismes' })}>{t('ent.organismes')}</a>
          <a class="boto secundari" href={enllac('llista', { e: 'requisits_justificacio' })}>{t('ent.requisits_justificacio')}</a>
        {:else if entitat === 'obres'}
          <a class="boto" href={enllac('fila-form', { e: entitat })}>{t('afegeix')}: {esquema.titol1.toLowerCase()}</a>
          <a class="boto secundari" href={enllac('llista', { e: 'tipus_obres' })}>{t('ent.tipus_obres')}</a>
        {:else if entitat === 'loteries'}
          <a class="boto" href={enllac('fila-form', { e: entitat })}>{t('afegeix')}: {esquema.titol1.toLowerCase()}</a>
          <a class="boto secundari" href={enllac('llista', { e: 'formes_pagament' })}>{t('ent.formes_pagament')}</a>
        {:else if entitat === 'rebuts'}
          <a class="boto" href={enllac('genera-rebuts')}>{t('genera.titol')}</a>
          <a class="boto secundari" href={enllac('fila-form', { e: entitat })}>{t('afegeix')}: {esquema.titol1.toLowerCase()}</a>
        {:else}
          <a class="boto" href={enllac('fila-form', { e: entitat })}>{t('afegeix')}: {esquema.titol1.toLowerCase()}</a>
        {/if}
      </div>
    {/if}
  </div>

  <div class="barra-filtres" role="search">
    <input type="search" bind:value={cerca} oninput={() => (pagina = 1)} placeholder={t('app.cerca')} aria-label={t('app.cerca')} />
    {#if esquema.filtres.length}
      <select bind:value={filtre} onchange={() => (pagina = 1)} aria-label={t('filtrar')}>
        <option value="">{t('app.tots')}</option>
        {#each esquema.filtres as [k, nom]}<option value={k}>{nom}</option>{/each}
      </select>
    {/if}
  </div>

  {#if dades}
    {#if dades.files.length}
      <table class="taula responsiva">
        <thead>
          <tr>
            {#if esquema.persona}<th>{t('camp.nom')}</th>{/if}
            {#each columnes as c, i}<th class:amaga-mobil={i > (esquema.persona ? 0 : 1)} class:num={c.euros}>{c.etiqueta}</th>{/each}
            {#each esquema.extres as [, et]}<th class="amaga-mobil">{et}</th>{/each}
          </tr>
        </thead>
        <tbody>
          {#each dades.files as f}
            <tr onclick={() => vesA('fila', { e: entitat, id: Number(f.id) })}>
              {#if esquema.persona}<td><a href={enllac('fila', { e: entitat, id: Number(f.id) })}>{f._persona}</a></td>{/if}
              {#each columnes as c, i}
                <td class:amaga-mobil={i > (esquema.persona ? 0 : 1)} class:secundaria={i === (esquema.persona ? 0 : 1)} class:num={c.euros}>
                  {#if i === 0 && !esquema.persona}
                    <a href={enllac('fila', { e: entitat, id: Number(f.id) })}>{valorLlegible(f, c) || '—'}</a>
                  {:else}{valorLlegible(f, c)}{/if}
                </td>
              {/each}
              {#each esquema.extres as [n]}<td class="amaga-mobil" class:avis-fila={n === '_avis'}>{f[n] ?? ''}</td>{/each}
            </tr>
          {/each}
        </tbody>
      </table>
      {#if dades.suma !== undefined && dades.suma !== null}
        <p class="suma">{t('rebut.total')}: <strong>{euros(dades.suma)}</strong> <span class="suau">({dades.total})</span></p>
      {/if}
      {#if darrera > 1}
        <nav class="paginacio" aria-label={t('app.n_de_n', dades.pagina, darrera)}>
          <button class="secundari" disabled={pagina <= 1} onclick={() => pagina--}>{t('app.anterior')}</button>
          <span>{dades.total}, {t('app.n_de_n', dades.pagina, darrera)}</span>
          <button class="secundari" disabled={pagina >= darrera} onclick={() => pagina++}>{t('app.seguent')}</button>
        </nav>
      {/if}
    {:else}
      <p class="buit">{cerca || filtre ? t('app.cap_resultat') : t('app.encara_cap', esquema.titol1.toLowerCase())}</p>
    {/if}
  {/if}
{/if}

<style>
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .suma { margin: 12px 0 0; text-align: right; }
  .avis-fila { color: var(--alerta); font-size: .9375rem; }
</style>
