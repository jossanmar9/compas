<script lang="ts">
  // Llistats: la llista d'informes i, quan se'n tria un, els seus paràmetres, la taula, la impressió i el CSV. També les etiquetes.
  import { api, comError, type EntradaInforme, type PaginaInforme, type ResumEtiquetes } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../lib/rutes.svelte';
  import { descarrega } from '../lib/descarrega';

  let informes = $state<EntradaInforme[]>([]);
  let pagina = $state<PaginaInforme | null>(null);
  let etiquetes = $state<ResumEtiquetes[] | null>(null);
  let error = $state('');

  const clau = $derived(ruta.params.informe ?? '');
  const params = $derived(Object.fromEntries(Object.entries(ruta.params).filter(([k]) => k.startsWith('p_')).map(([k, v]) => [k.slice(2), v])));

  $effect(() => {
    const c = clau;
    const p = params;
    error = '';
    pagina = null;
    etiquetes = null;
    if (!c) api.informes().then((i) => (informes = i)).catch((x) => (error = comError(x).missatge));
    else if (c === 'etiquetes') api.resumEtiquetes().then((r) => (etiquetes = r)).catch((x) => (error = comError(x).missatge));
    else api.informe(c, p).then((r) => (pagina = r)).catch((x) => (error = comError(x).missatge));
  });

  // Canviar un paràmetre torna a fer l'informe (el valor va a la ruta, i així «Arrere» també funciona)
  function canvia(nom: string, valor: string) {
    const p: Record<string, string> = { informe: clau };
    for (const x of pagina?.params ?? []) p['p_' + x.nom] = x.valor;
    p['p_' + nom] = valor;
    // Si canvia el curs, el grup ja no val
    if (nom === 'curs') delete p.p_grup;
    vesA('llistats', p);
  }
  const ambParams = (extra: Record<string, string> = {}) => {
    const p: Record<string, string> = { ...extra };
    for (const x of pagina?.params ?? []) if (x.valor !== '') p['p_' + x.nom] = x.valor;
    return p;
  };

  // Etiquetes
  let qui = $state('socis');
  let format = $state('3x8');
  let salta = $state(0);
  let adreca = $state(true);
  let vores = $state(false);
</script>

<div class="cap-pagina">
  <div>
    {#if clau}<p class="tornar"><a href={enllac('llistats')}>{t('menu.llistats')}</a></p>{/if}
    <h1>{clau ? (pagina?.titol ?? t('inf.' + clau)) : t('menu.llistats')}</h1>
  </div>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if !clau}
  <p class="intro">{t('llist.intro')}</p>
  <div class="graella">
    {#each informes as i}
      <a class="informe superficie" href={enllac('llistats', { informe: i.clau })}>
        <span class="ic" aria-hidden="true">{i.icona}</span>
        <strong>{i.titol}</strong>
        <small>{i.text}</small>
      </a>
    {/each}
  </div>
  <p class="suau">{t('llist.cert_nota')}</p>
{:else if clau === 'etiquetes'}
  <p class="intro">{t('etiq.intro')}</p>
  <form class="superficie params" onsubmit={(e) => { e.preventDefault(); vesA('imprimeix', { doc: 'etiquetes', qui, format, salta, adreca: adreca ? '1' : '', vores: vores ? '1' : '' }); }}>
    <div class="camp">
      <label for="qui">{t('etiq.qui')}</label>
      <select id="qui" bind:value={qui}>{#each ['socis', 'tutors', 'musics', 'totes'] as k}<option value={k}>{t('etiq.qui_' + k)}</option>{/each}</select>
    </div>
    <div class="camp">
      <label for="format">{t('etiq.format')}</label>
      <select id="format" bind:value={format} aria-describedby="ajuda-format">{#each ['3x8', '3x7', '2x7'] as k}<option value={k}>{t('etiq.format_' + k)}</option>{/each}</select>
      <small id="ajuda-format">{t('etiq.format_ajuda')}</small>
    </div>
    <div class="camp">
      <label for="salta">{t('etiq.salta')}</label>
      <input id="salta" type="number" min="0" max="30" bind:value={salta} aria-describedby="ajuda-salta" />
      <small id="ajuda-salta">{t('etiq.salta_ajuda')}</small>
    </div>
    <div class="checks">
      <label><input type="checkbox" bind:checked={adreca} /> {t('etiq.nomes_adreca')}</label>
      <label><input type="checkbox" bind:checked={vores} /> {t('etiq.vores')}</label>
    </div>
    <div class="accions"><button>{t('etiq.prepara')}</button></div>
  </form>
  {#if etiquetes}
    <section class="superficie">
      <h2>{t('etiq.quantes')}</h2>
      <ul>{#each etiquetes as e}<li>{e.etiqueta}: {t('etiq.resum', e.total, e.sense_adreca)}</li>{/each}</ul>
    </section>
  {/if}
{:else if pagina}
  {#if pagina.params.length}
    <form class="superficie params" onsubmit={(e) => e.preventDefault()}>
      {#each pagina.params as p}
        {#if p.tipus === 'check'}
          <div class="checks"><label><input type="checkbox" checked={p.valor === '1'} onchange={(e) => canvia(p.nom, e.currentTarget.checked ? '1' : '')} /> {p.etiqueta}</label></div>
        {:else}
          <div class="camp">
            <label for="p-{p.nom}">{p.etiqueta}</label>
            {#if p.tipus === 'select'}
              <select id="p-{p.nom}" value={p.valor} onchange={(e) => canvia(p.nom, e.currentTarget.value)}>
                {#if p.buit !== null}<option value="">{p.buit}</option>{/if}
                {#each p.opcions as [k, v]}<option value={k}>{v}</option>{/each}
              </select>
            {:else}
              <input id="p-{p.nom}" type={p.tipus === 'number' ? 'number' : 'text'} value={p.valor} onchange={(e) => canvia(p.nom, e.currentTarget.value)} aria-describedby={p.ajuda ? 'ajuda-' + p.nom : undefined} />
            {/if}
            {#if p.ajuda}<small id="ajuda-{p.nom}">{p.ajuda}</small>{/if}
          </div>
        {/if}
      {/each}
    </form>
  {/if}
  {#if !pagina.informe}
    <p class="buit">{pagina.falta}</p>
  {:else}
    {const inf = $derived(pagina.informe)}
    <div class="accions">
      <a class="boto" href={enllac('imprimeix', ambParams({ doc: 'informe', clau }))}>{t('llist.imprimeix')}</a>
      <button class="secundari" onclick={() => descarrega((d) => api.csvInforme(clau, params, d))}>{t('exporta_csv')}</button>
      {#if clau === 'consentiments'}
        <a class="boto secundari" href={enllac('imprimeix', params.grup ? { doc: 'consentiment', grup: params.grup } : { doc: 'consentiment', pendents: '1' })}>
          {t(params.grup ? 'llist.fulls_grup' : 'llist.fulls_pendents')}
        </a>
      {/if}
    </div>
    <h2>{inf.titol}</h2>
    {#if inf.subtitol}<p class="suau">{inf.subtitol}</p>{/if}
    {#each inf.seccions as s}
      {#if s.titol}<h3>{s.titol}</h3>{/if}
      <div class="taula-wrap">
        <table class="taula compacta">
          <thead><tr>{#each s.cols as c, i}<th class={{ num: s.num.includes(i) }}>{c}</th>{/each}</tr></thead>
          <tbody>
            {#each s.files as f, j}
              <tr class={{ destacat: s.destacats.includes(j) }}>{#each f as v, i}<td class={{ num: s.num.includes(i) }}>{v}</td>{/each}</tr>
            {:else}
              <tr><td colspan={s.cols.length}>{t('cap_element')}</td></tr>
            {/each}
          </tbody>
          {#if s.peu.length}<tfoot><tr>{#each s.peu as v, i}<td class={{ num: s.num.includes(i) }}>{v}</td>{/each}</tr></tfoot>{/if}
        </table>
      </div>
    {/each}
    {#if inf.nota}<p class="suau">{inf.nota}</p>{/if}
  {/if}
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .intro { max-width: 70ch; }
  .graella { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 14px; margin: 18px 0; }
  .informe { display: grid; gap: 4px; text-decoration: none; color: inherit; padding: 16px 18px; }
  .informe:hover { border-color: var(--focus); }
  .informe .ic { font-size: 1.5rem; }
  .informe small { color: var(--suau); }
  .params { display: flex; flex-wrap: wrap; gap: 14px 22px; align-items: flex-end; margin-bottom: 18px; padding: 16px; }
  .params .camp { display: grid; gap: 4px; min-width: 200px; flex: 0 1 300px; }
  .params label { font-weight: 700; }
  .params small { color: var(--suau); max-width: 36ch; }
  .checks { display: flex; flex-direction: column; gap: 6px; }
  .checks label { font-weight: 400; }
  .accions { display: flex; flex-wrap: wrap; gap: 10px; margin: 0 0 16px; }
  .params .accions { margin: 0; flex-basis: 100%; }
  h3 { margin: 22px 0 8px; }
  td { white-space: pre-line; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  tr.destacat td { background: var(--llauto-clar); }
  tfoot td { font-weight: 700; border-top: 2px solid var(--linia-forta); padding: 8px 14px; }
  .taula tbody tr { cursor: default; }
</style>
