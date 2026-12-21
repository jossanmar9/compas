<script lang="ts">
  // Inici: el que més es fa és buscar (una persona, un rebut, una obra…), i és el primer que hi ha. Després, les accions
  // més habituals, els primers passos si l'entitat és nova i el que està pendent.
  import { api, type IniciDades, type PrimersPassos, type Resum, type ResultatCerca } from '../lib/api';
  import { t, tn } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { app, modul, pot } from '../lib/sessio.svelte';
  import Grafica from '../components/Grafica.svelte';
  import Icona from '../components/Icona.svelte';
  import type { Evolucio } from '../lib/api';

  let cerca = $state('');
  let trobades = $state<ResultatCerca[]>([]);
  let buscat = $state('');
  let passos = $state<PrimersPassos | null>(null);
  api.primersPassos().then((r) => (passos = r)).catch(() => {});
  async function amagaPassos(amaga: boolean) {
    await api.amagaPrimersPassos(amaga);
    passos = await api.primersPassos();
  }
  // Les accions més habituals, segons el que pot fer cadascú i els mòduls que hi ha
  const accions = $derived(
    [
      { href: enllac('persona-form'), icona: 'persones', color: 'blau', clau: 'app.nova_persona', si: pot('persones.edit') },
      { href: enllac('soci-form'), icona: 'socis', color: 'blau', clau: 'app.nou_soci', si: pot('socis.edit') },
      { href: enllac('alta-alumne'), icona: 'alumnes', color: 'verd', clau: 'inici.accio_alumne', si: pot('escola.edit') && modul('escola') },
      { href: enllac('llista', { e: 'rebuts', filtre: 'per_cobrar' }), icona: 'rebuts', color: 'taronja', clau: 'inici.accio_cobra', si: pot('economia.edit') && modul('economia') },
      { href: enllac('genera-rebuts'), icona: 'rebuts', color: 'taronja', clau: 'genera.titol', si: pot('economia.edit') && modul('economia') },
      { href: enllac('llista', { e: 'loteries' }), icona: 'loteries', color: 'taronja', clau: 'inici.accio_loteria', si: pot('economia.edit') && modul('loteria') },
      { href: enllac('comunicats'), icona: 'comunicats', color: 'roig', clau: 'inici.accio_comunicat', si: pot('societat.view') && modul('comunicats') },
      { href: enllac('llistats'), icona: 'llistats', color: 'lila', clau: 'menu.llistats', si: true },
    ].filter((a) => a.si),
  );
  let resum = $state<Resum | null>(null);
  let temps: ReturnType<typeof setTimeout> | undefined;

  let inici = $state<IniciDades | null>(null);
  api.resum().then((r) => (resum = r));
  api.inici().then((r) => (inici = r));
  let ev = $state<Evolucio | null>(null);
  api.evolucio().then((x) => (ev = x)).catch(() => {});
  // Les sèries que tenen alguna cosa: socis, alumnes i músics, segons el que hi ha a l'entitat
  const persones = $derived(
    !ev || ev.anys.length < 2
      ? []
      : [
          { nom: t('graf.socis'), valors: ev.socis, si: pot('socis.view') },
          { nom: t('graf.alumnes'), valors: ev.alumnes, si: modul('escola') },
          { nom: t('graf.musics'), valors: ev.musics, si: modul('agrupacions') },
        ].filter((s) => s.si && s.valors.some((v) => v > 0)),
  );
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
      const q = cerca.trim();
      trobades = q.length >= 2 ? await api.cercaGlobal(q) : [];
      buscat = q;
    }, 180);
  }
  const href = (r: ResultatCerca) => enllac(r.ruta, Object.fromEntries(r.params));
  // Intro obri el primer resultat
  function envia(e: SubmitEvent) {
    e.preventDefault();
    if (trobades.length) location.hash = href(trobades[0]).replace(/^#/, '');
    else vesA('persones', { q: cerca });
  }
  // A l'inici, Ctrl+K (o /) porta a esta cerca
  let campCerca: HTMLInputElement | undefined = $state();
  $effect(() => {
    const drecera = (e: KeyboardEvent) => {
      const dins = e.target instanceof HTMLElement && e.target.closest('input, textarea, select') !== null;
      if ((e.key === 'k' && (e.ctrlKey || e.metaKey)) || (e.key === '/' && !dins)) {
        e.preventDefault();
        campCerca?.focus();
        window.scrollTo(0, 0);
      }
    };
    window.addEventListener('keydown', drecera);
    return () => window.removeEventListener('keydown', drecera);
  });
  const pendents = $derived(passos ? passos.passos.filter((p) => !p.fet).length : 0);
</script>

<section class="cerca" aria-labelledby="titol-cerca">
  <p class="entitat">{app.estat?.entitat}</p>
  <h1 id="titol-cerca">{t('inici.que_busques')}</h1>
  <form onsubmit={envia} role="search" aria-labelledby="titol-cerca">
    <input
      bind:this={campCerca}
      type="search"
      bind:value={cerca}
      oninput={busca}
      aria-labelledby="titol-cerca"
      aria-describedby="ajuda-cerca"
      aria-controls={buscat && cerca.trim() ? 'trobades' : undefined}
      autocomplete="off"
      spellcheck="false"
    />
  </form>
  <p class="suau" id="ajuda-cerca">{t('inici.cerca_ajuda')}</p>
  {#if buscat && cerca.trim()}
    <ul class="trobades" id="trobades" aria-live="polite">
      {#each trobades as r}
        <li>
          <a href={href(r)}>
            <span class="nom"><span class="tipus">{r.tipus}</span>{r.titol}</span>
            {#if r.detall}<span class="detall">{r.detall}</span>{/if}
          </a>
        </li>
      {:else}
        <li class="cap">{t('cerca.res', cerca)}</li>
      {/each}
      {#if trobades.some((r) => r.ruta === 'persona')}
        <li class="mes"><a href={enllac('persones', { q: cerca })}>{t('inici.totes_persones', cerca)}</a></li>
      {/if}
    </ul>
  {/if}
</section>

{#if accions.length}
  <nav class="accions-rapides" aria-label={t('inici.accions')}>
    {#each accions as a}<a class="boto secundari" href={a.href}><Icona nom={a.icona} color={a.color} />{t(a.clau)}</a>{/each}
  </nav>
{/if}

{#if passos && pot('config.manage') && pendents > 0}
  {#if passos.amagats}
    <p class="suau mostra-passos"><button class="enllac" onclick={() => amagaPassos(false)}>{t('passos.mostra', pendents)}</button></p>
  {:else}
    <section class="passos superficie" aria-labelledby="titol-passos">
      <div class="cap-fill">
        <h2 id="titol-passos">{t('passos.titol')} <span class="compte">{passos.passos.length - pendents}/{passos.passos.length}</span></h2>
        <button class="enllac" onclick={() => amagaPassos(true)}>{t('passos.amaga')}</button>
      </div>
      <p class="suau">{t('passos.intro')}</p>
      <ol>
        {#each passos.passos as p}
          <li class={{ fet: p.fet }}>
            <span class="marca" aria-hidden="true">{p.fet ? '✓' : ''}</span>
            <div>
              {#if p.fet}<strong>{p.titol}</strong> <span class="visually-hidden">({t('passos.fet')})</span>{:else}<a href={enllac(p.ruta, Object.fromEntries(p.params))}><strong>{p.titol}</strong></a>{/if}
              <small>{p.text}</small>
            </div>
          </li>
        {/each}
      </ol>
    </section>
  {/if}
{/if}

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
                {#each i.etiquetes as et}{' '}<span class={['etiqueta', { perill: i.perill }]}>{et}</span>{/each}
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

{#if ev && persones.length}
  <section class="superficie evolucio">
    <Grafica titol={t('graf.persones', ev.anys[0], ev.anys[ev.anys.length - 1])} etiquetes={ev.anys.map(String)} series={persones} />
    <p class="suau nota-graf">{t('graf.nota_persones')}</p>
  </section>
{/if}

<style>
  .evolucio { margin-top: 32px; max-width: 980px; }
  .nota-graf { font-size: .875rem; margin: 8px 0 0; }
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
  .trobades .tipus { display: inline-block; min-width: 96px; font-weight: 400; font-size: .8125rem; color: var(--suau); }
  .accions-rapides { display: flex; flex-wrap: wrap; gap: 10px; margin: -16px 0 36px; max-width: 980px; }
  .passos { max-width: 980px; margin-bottom: 32px; }
  .passos h2 { margin: 0; }
  .passos ol { list-style: none; margin: 12px 0 0; padding: 0; display: grid; gap: 12px; }
  .passos li { display: flex; gap: 12px; align-items: flex-start; }
  .passos li div { display: grid; gap: 2px; }
  .passos small { color: var(--suau); }
  .passos .marca {
    flex: 0 0 24px; height: 24px; border-radius: 50%; border: 2px solid var(--linia-forta);
    display: grid; place-items: center; font-weight: 700; font-size: .875rem;
  }
  .passos .fet .marca { background: var(--ok); border-color: var(--ok); color: #fff; }
  .passos .fet strong { color: var(--suau); }
  .mostra-passos { margin: -20px 0 28px; }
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
