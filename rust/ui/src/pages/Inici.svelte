<script lang="ts">
  // Inici: el que més es fa és buscar una persona, i és el primer que hi ha. Després, el que està pendent.
  import { api, type PersonaFitxa, type Resum } from '../lib/api';
  import { t, tn } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { app, pot } from '../lib/sessio.svelte';

  let cerca = $state('');
  let trobades = $state<PersonaFitxa[]>([]);
  let total = $state(0);
  let resum = $state<Resum | null>(null);
  let temps: ReturnType<typeof setTimeout> | undefined;

  api.resum().then((r) => (resum = r));

  function busca() {
    clearTimeout(temps);
    temps = setTimeout(async () => {
      if (!cerca.trim()) {
        trobades = [];
        total = 0;
        return;
      }
      const p = await api.persones({ cerca, filtre: 'tots' });
      trobades = p.files.slice(0, 8);
      total = p.total;
    }, 180);
  }

  function envia(e: SubmitEvent) {
    e.preventDefault();
    if (trobades.length === 1) vesA('persona', { id: trobades[0].id! });
    else vesA('persones', { q: cerca });
  }
</script>

<section class="cerca" aria-labelledby="titol-cerca">
  <p class="entitat">{app.estat?.entitat}</p>
  <h1 id="titol-cerca">{t('app.cerca_persona')}</h1>
  <form onsubmit={envia} role="search">
    <input
      type="search"
      bind:value={cerca}
      oninput={busca}
      aria-describedby="ajuda-cerca"
      aria-controls="trobades"
      autocomplete="off"
      spellcheck="false"
    />
  </form>
  <p class="suau" id="ajuda-cerca">{t('app.cerca_ajuda')}</p>
  {#if cerca.trim()}
    <ul class="trobades" id="trobades" aria-live="polite">
      {#each trobades as p}
        <li>
          <a href={enllac('persona', { id: p.id! })}>
            <span class="nom">{p.nom_complet}</span>
            <span class="detall">{[p.poblacio, p.telefon, p.edat !== null ? t('app.edat', p.edat) : ''].filter(Boolean).join(', ')}</span>
          </a>
        </li>
      {:else}
        <li class="cap">{t('cerca.res', cerca)}</li>
      {/each}
      {#if total > trobades.length}
        <li class="mes"><a href={enllac('persones', { q: cerca })}>{t('cerca.trobats', total, cerca)}</a></li>
      {/if}
    </ul>
  {/if}
</section>

{#if resum}
  <div class="columnes">
    <section aria-labelledby="titol-pendent">
      <h2 id="titol-pendent">{t('app.per_fer')}</h2>
      {#if resum.incompletes || resum.imatge_pendent}
        <ul class="pendent">
          {#if resum.incompletes}<li><a href={enllac('persones', { f: 'incomplets' })}>{tn('app.n_incompletes', resum.incompletes)}</a></li>{/if}
          {#if resum.imatge_pendent}<li><a href={enllac('persones', { f: 'imatge_pendent' })}>{tn('app.n_imatge', resum.imatge_pendent)}</a></li>{/if}
        </ul>
      {:else}
        <p class="suau">{t('app.res_pendent')}</p>
      {/if}
      {#if pot('persones.edit')}
        <p class="accions"><a class="boto" href={enllac('persona-form')}>{t('app.nova_persona')}</a></p>
      {/if}
    </section>
    <section aria-labelledby="titol-xifres">
      <h2 id="titol-xifres">{t('app.xifres')}</h2>
      <dl class="xifres">
        <div><dt>{t('app.persones_actives')}</dt><dd>{resum.persones}</dd></div>
        {#if pot('socis.view')}
          <div><dt>{t('app.socis_actius')}</dt><dd>{resum.socis}</dd></div>
          <div><dt>{t('app.altes_any')}</dt><dd>{resum.altes_any}</dd></div>
          <div><dt>{t('app.baixes_any')}</dt><dd>{resum.baixes_any}</dd></div>
        {/if}
      </dl>
    </section>
  </div>
{/if}

<p class="nota suau">{t('app.versio_prova')}</p>

<style>
  .cerca { max-width: 720px; margin-bottom: 40px; }
  .entitat { color: var(--suau); font-weight: 700; margin-bottom: 2px; }
  .cerca h1 { font-size: 2rem; }
  .cerca input { font-size: 1.25rem; min-height: 56px; padding: 10px 16px; border-width: 2px; border-color: var(--nit); }
  .cerca .suau { margin-top: 8px; font-size: .9375rem; }
  .trobades { list-style: none; margin: 4px 0 0; padding: 0; background: var(--superficie); border: 1px solid var(--linia); border-radius: var(--radi); }
  .trobades li + li { border-top: 1px solid var(--linia); }
  .trobades a { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 4px 16px; padding: 12px 16px; text-decoration: none; }
  .trobades a:hover { background: color-mix(in srgb, var(--llauto-clar) 45%, transparent); }
  .trobades .nom { font-weight: 700; }
  .trobades .detall { color: var(--suau); }
  .trobades .cap, .trobades .mes a { padding: 12px 16px; color: var(--suau); }
  .columnes { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 32px 48px; max-width: 980px; }
  .pendent { margin: 0 0 18px; padding-left: 1.2em; }
  .pendent li { margin-bottom: 8px; }
  .xifres { margin: 0; display: grid; gap: 0; }
  .xifres div { display: flex; align-items: baseline; gap: 14px; padding: 10px 0; border-bottom: 1px solid var(--linia); }
  .xifres dd { margin: 0; order: -1; min-width: 3.5ch; text-align: right; font-size: 1.5rem; font-weight: 700; font-variant-numeric: tabular-nums; }
  .xifres dt { color: var(--suau); }
  .nota { margin-top: 48px; font-size: .875rem; }
</style>
