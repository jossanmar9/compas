<script lang="ts">
  // Inici: el que més es fa és buscar una persona, i és el primer que hi ha. Després, el que està pendent.
  import { api, type IniciDades, type PersonaFitxa, type Resum } from '../lib/api';
  import { t, tn } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { app, pot } from '../lib/sessio.svelte';

  let cerca = $state('');
  let trobades = $state<PersonaFitxa[]>([]);
  let total = $state(0);
  let resum = $state<Resum | null>(null);
  let temps: ReturnType<typeof setTimeout> | undefined;

  let inici = $state<IniciDades | null>(null);
  api.resum().then((r) => (resum = r));
  api.inici().then((r) => (inici = r));
  // Els avisos es poden plegar (es recorda en este equip)
  let avisosOberts = $state((() => {
    try {
      return localStorage.getItem('avisos-inici') !== 'plegat';
    } catch {
      return true;
    }
  })());
  function plegaAvisos(e: Event) {
    avisosOberts = (e.currentTarget as HTMLDetailsElement).open;
    try {
      localStorage.setItem('avisos-inici', avisosOberts ? 'obert' : 'plegat');
    } catch {
      /* sense memòria */
    }
  }
  const ruta = (r: [string, [string, string][]]) => enllac(r[0], Object.fromEntries(r[1]));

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

{#if inici?.avisos.length}
  <details class="avisos" open={avisosOberts} ontoggle={plegaAvisos}>
    <summary><h2>{t('inici.avisos')} <span class="compte">{inici.avisos.length}</span></h2></summary>
    {#each inici.avisos as a}
      <div class="avis {a.tipus === 'atencio' ? 'pendent' : a.tipus}">
        {#if a.titol}<strong>{a.titol}</strong>{/if}
        {#if a.text}{a.text}{/if}
        {#if a.ruta && a.enllac}{' '}<a href={ruta(a.ruta)}>{a.enllac}</a>{/if}
        {#if a.items.length}
          <ul>
            {#each a.items as i}
              <li>
                {#if i.e && i.id}<a href={enllac('fila', { e: i.e, id: i.id })}>{i.text}</a>{:else}{i.text}{/if}
                {#each i.etiquetes as et}{' '}<span class="etiqueta" class:perill={i.perill}>{et}</span>{/each}
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {/each}
  </details>
{/if}

{#if inici?.activitats.length}
  <section class="properes" aria-labelledby="titol-activitats">
    <div class="cap-fill">
      <h2 id="titol-activitats">{t('act.inici_titol')}</h2>
      <a href={enllac('llista', { e: 'activitats', filtre: 'properes' })}>{t('avis_llista.veure')}</a>
    </div>
    <ul>
      {#each inici.activitats as a}
        <li><a href={enllac('fila', { e: 'activitats', id: a.id ?? 0 })}>{a.text}</a>{#each a.etiquetes as et}{' '}<span class="etiqueta">{et}</span>{/each}</li>
      {/each}
    </ul>
  </section>
{/if}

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
        {#each inici?.targetes ?? [] as [x, text, r, p]}
          <div><dt><a href={enllac(r, Object.fromEntries(p))}>{text}</a></dt><dd>{x}</dd></div>
        {/each}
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
  .avisos { max-width: 980px; margin-bottom: 32px; }
  .avisos summary { cursor: pointer; list-style: none; display: flex; align-items: center; gap: 8px; margin-bottom: 12px; }
  .avisos summary::-webkit-details-marker { display: none; }
  .avisos summary::before { content: '▸'; color: var(--suau); }
  .avisos[open] summary::before { content: '▾'; }
  .avisos summary h2 { margin: 0; }
  .avisos .avis { margin-bottom: 10px; }
  .avisos .avis strong { display: block; margin-bottom: 4px; }
  .avisos ul { margin: 6px 0 0; padding-left: 1.2em; }
  .avisos li { margin: 4px 0; }
  .compte { font-size: .875rem; color: var(--suau); font-weight: 400; }
  .etiqueta { border: 1px solid currentColor; border-radius: 999px; padding: 0 8px; font-size: .8125rem; white-space: nowrap; }
  .etiqueta.perill { color: var(--alerta); font-weight: 700; }
  .properes { max-width: 980px; margin-bottom: 32px; }
  .properes ul { padding-left: 1.2em; }
  .properes li { margin: 6px 0; }
  .cap-fill { display: flex; justify-content: space-between; align-items: baseline; gap: 12px; }
</style>
