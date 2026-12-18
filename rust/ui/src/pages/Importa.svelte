<script lang="ts">
  // Importació des d'un full de càlcul: 1) tria el fitxer  2) què és cada columna  3) revisa  4) importa.
  // Fins a l'últim pas no es desa res.
  import { open } from '@tauri-apps/plugin-dialog';
  import { api, comError, type Importacio, type ResultatImportacio, type Revisio, type TipusImportacio } from '../lib/api';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac } from '../lib/rutes.svelte';
  import { confirma } from '../lib/dialeg';
  import { descarrega } from '../lib/descarrega';

  let tipusDisponibles = $state<TipusImportacio[]>([]);
  let tipus = $state('persones');
  let capcalera = $state(true);
  let imp = $state<Importacio | null>(null);
  let camps = $state<[string, string][]>([]);
  let rev = $state<Revisio | null>(null);
  let mateixa = $state<number[]>([]);
  let fet = $state<ResultatImportacio | null>(null);
  let error = $state('');
  let ocupat = $state(false);

  api.tipusImportacio().then((r) => {
    tipusDisponibles = r;
    tipus = r[0]?.clau ?? 'persones';
  });

  function comenca() {
    imp = rev = fet = null;
    mateixa = [];
    error = '';
  }

  async function triaFitxer() {
    error = '';
    const f = await open({ multiple: false, filters: [{ name: t('imp.fitxer'), extensions: ['xlsx', 'ods', 'csv', 'txt'] }] });
    if (!f) return;
    ocupat = true;
    try {
      imp = await api.llegeixImportacio(String(f), tipus, capcalera);
      camps = await api.campsImportacio(tipus);
    } catch (x) {
      error = comError(x).missatge;
    }
    ocupat = false;
  }

  async function revisa(e: SubmitEvent) {
    e.preventDefault();
    if (!imp) return;
    error = '';
    try {
      rev = await api.revisaImportacio($state.snapshot(imp));
      // Les que ja existeixen segur (mateix DNI o nom i data) es marquen com la mateixa persona
      mateixa = imp.tipus === 'obres' ? [] : rev.files.filter((f) => f.estat === 'existeix').map((f) => f.n);
      window.scrollTo(0, 0);
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function importa() {
    if (!imp || !rev) return;
    const n = imp.tipus === 'obres' ? (rev.compte.find((c) => c[0] === 'nova')?.[2] ?? 0) : rev.compte.filter((c) => ['nova', 'existeix', 'possible'].includes(c[0])).reduce((s, c) => s + c[2], 0);
    if (!(await confirma(t(imp.tipus === 'obres' ? 'imp.confirma_obres' : 'imp.confirma', n)))) return;
    ocupat = true;
    try {
      fet = await api.executaImportacio($state.snapshot(imp), mateixa);
      imp = rev = null;
      window.scrollTo(0, 0);
    } catch (x) {
      error = comError(x).missatge;
    }
    ocupat = false;
  }

  const lletra = (c: number) => String.fromCharCode(65 + (c % 26)) + (c >= 26 ? String(Math.floor(c / 26)) : '');
  const mostres = $derived(imp ? imp.files.slice(imp.capcalera ? 1 : 0, (imp.capcalera ? 1 : 0) + 3) : []);
  // Les dates d'Excel (números de sèrie) es mostren com a dates
  function mostra(v: string, camp: string) {
    if (camp.startsWith('data_') && /^\d{4,5}(\.\d+)?$/.test(v)) {
      const d = new Date(Date.UTC(1899, 11, 30) + Math.round(Number(v)) * 86400000);
      return dataLlegible(d.toISOString().slice(0, 10));
    }
    return v.length > 40 ? v.slice(0, 39) + '…' : v;
  }
  const titolEstat = (e: string) => t(imp?.tipus === 'obres' ? 'imp.estat_obra.' + e : 'imp.estat.' + e);
</script>

<div class="cap-pagina">
  <div>
    {#if imp || fet}<p class="tornar"><a href={enllac('importa')} onclick={comenca}>{t('imp.comenca')}</a></p>{/if}
    <h1>{rev ? t('imp.pas3') : imp ? t('imp.pas2') : t('menu.importa')}</h1>
  </div>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if fet}
  <div class="avis ok" role="status">{t('imp.fet')}</div>
  <div class="xifres">
    {#if fet.tipus === 'obres'}
      <div class="superficie"><strong>{fet.noves}</strong><span>{t('imp.res_obres_noves')}</span></div>
      <div class="superficie"><strong>{fet.actualitzades}</strong><span>{t('imp.res_actualitzades')}</span></div>
      {#if fet.tipus_nous}<div class="superficie"><strong>{fet.tipus_nous}</strong><span>{t('imp.res_tipus_nous')}</span></div>{/if}
    {:else}
      <div class="superficie"><strong>{fet.noves}</strong><span>{t('imp.res_noves')}</span></div>
      <div class="superficie"><strong>{fet.actualitzades}</strong><span>{t('imp.res_actualitzades')}</span></div>
      {#if fet.tipus !== 'persones'}<div class="superficie"><strong>{fet.rols}</strong><span>{t('imp.res_rols.' + fet.tipus)}</span></div>{/if}
      {#if fet.tipus === 'alumnes'}<div class="superficie"><strong>{fet.tutors}</strong><span>{t('imp.res_tutors')}</span></div>{/if}
      {#if fet.domiciliacions}<div class="superficie"><strong>{fet.domiciliacions}</strong><span>{t('imp.res_domiciliacions')}</span></div>{/if}
    {/if}
    <div class="superficie"><strong>{fet.saltades}</strong><span>{t('imp.res_saltades')}</span></div>
  </div>
  {#if fet.domiciliacions}<div class="avis info">{t('imp.nota_domiciliacions')}</div>{/if}
  {#if fet.domiciliacions_diferents}<div class="avis pendent">{t('imp.av_iban_diferents', fet.domiciliacions_diferents)}</div>{/if}
  <div class="accions">
    {#if fet.tipus === 'obres'}
      <a class="boto" href={enllac('repertori')}>{t('menu.repertori')}</a>
    {:else}
      <a class="boto" href={fet.tipus === 'socis' ? enllac('socis') : fet.tipus === 'persones' ? enllac('persones') : enllac('llista', { e: fet.tipus })}>{t('ent.' + fet.tipus)}</a>
      <a class="boto secundari" href={enllac('persones', { f: 'incomplets' })}>{t('imp.veure_incompletes')}</a>
    {/if}
    <button class="secundari" onclick={comenca}>{t('imp.altra')}</button>
  </div>
{:else if rev && imp}
  <p>{t(imp.tipus === 'obres' ? 'imp.pas3_obres' : 'imp.pas3_text')}</p>
  <div class="xifres">
    {#each rev.compte as [e, et, n]}<div class="superficie estat-{e}"><strong>{n}</strong><span>{et}</span></div>{/each}
  </div>
  <div class="taula-wrap">
    <table class="taula compacta">
      <thead><tr><th class="num">{t('imp.fila')}</th><th>{t('imp.estat')}</th>{#each rev.capcalera as c}<th>{c}</th>{/each}<th>{t('imp.avisos')}</th></tr></thead>
      <tbody>
        {#each rev.files as f}
          <tr class="imp-{f.estat}">
            <td class="num">{f.n}</td>
            <td class="estat">
              <span class="etiqueta {f.estat}">{titolEstat(f.estat)}</span>
              {#if f.existent}
                <label><input type="checkbox" bind:group={mateixa} value={f.n} /> {t(imp.tipus === 'obres' ? 'imp.actualitza_obra' : 'imp.mateixa')}</label>
                <small><a href={enllac(imp.tipus === 'obres' ? 'fila' : 'persona', imp.tipus === 'obres' ? { e: 'obres', id: f.existent[0] } : { id: f.existent[0] })}>{f.existent[1]}</a></small>
              {/if}
            </td>
            {#each f.columnes as c, i}<td>{c}{#if imp.tipus === 'obres' && i === 2 && f.tipus_nou}{' '}<span class="etiqueta">{t('imp.nou')}</span>{/if}</td>{/each}
            <td class="avisos">{#each f.avisos as a}<span>{a}</span>{/each}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <p class="suau">{t(imp.tipus === 'obres' ? 'imp.pas3_obres_nota' : 'imp.pas3_nota')}</p>
  <div class="accions">
    <button onclick={importa} disabled={ocupat}>{t('imp.importa')}</button>
    <button class="secundari" onclick={() => (rev = null)}>{t('imp.pas2')}</button>
  </div>
{:else if imp}
  <p>{t('imp.pas2_text', imp.nom_fitxer, imp.files.length - (imp.capcalera ? 1 : 0))}</p>
  <form onsubmit={revisa}>
    <label class="check"><input type="checkbox" bind:checked={imp.capcalera} /> {t('imp.capcalera')}</label>
    <div class="taula-wrap">
      <table class="taula compacta">
        <thead><tr><th>{t('imp.columna')}</th><th>{t('imp.exemples')}</th><th>{t('imp.es')}</th></tr></thead>
        <tbody>
          {#each imp.assignacio as _, c}
            <tr>
              <td><strong>{lletra(c)}</strong> {imp.capcalera ? imp.files[0][c] : ''}</td>
              <td class="mostres">{#each mostres as f}<span>{mostra(f[c] ?? '', imp.assignacio[c])}</span>{/each}</td>
              <td>
                <select bind:value={imp.assignacio[c]} aria-label={t('imp.es') + ' ' + lletra(c)}>
                  <option value="">— {t('imp.no_importar')} —</option>
                  {#each camps as [k, v]}<option value={k}>{v}</option>{/each}
                </select>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="suau">{t('imp.pas2_nota')}</p>
    <div class="accions"><button>{t('imp.seguent')}</button></div>
  </form>
{:else}
  <p class="intro">{t('imp.intro')}</p>
  <section class="superficie">
    <fieldset>
      <legend>{t('imp.que')}</legend>
      {#each tipusDisponibles as tp}
        <label class="opcio"><input type="radio" bind:group={tipus} value={tp.clau} /> <span><strong>{tp.titol}</strong> · {tp.text}</span></label>
      {/each}
    </fieldset>
    <label class="check"><input type="checkbox" bind:checked={capcalera} /> {t('imp.capcalera')}</label>
    <p class="suau">{t('imp.fitxer_ajuda')}</p>
    <div class="accions"><button onclick={triaFitxer} disabled={ocupat}>{t('app.tria_fitxer')}</button></div>
  </section>
  <section class="superficie">
    <h2>{t('imp.plantilles')}</h2>
    <p class="suau">{t('imp.plantilles_text')}</p>
    <div class="accions">
      {#each tipusDisponibles as tp}<button class="secundari" onclick={() => descarrega((d) => api.plantillaImportacio(tp.clau, d))}>{tp.titol}</button>{/each}
    </div>
  </section>
  <div class="avis info">{t('imp.consell_copia')}</div>
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .intro { max-width: 70ch; }
  section { margin-bottom: 18px; }
  h2 { margin: 0 0 8px; }
  fieldset { border: 0; padding: 0; margin: 0 0 14px; display: grid; gap: 8px; }
  legend { font-weight: 700; margin-bottom: 8px; }
  .opcio { display: flex; gap: 10px; align-items: flex-start; font-weight: 400; }
  .check { display: flex; gap: 8px; align-items: center; margin: 8px 0 12px; font-weight: 400; }
  .accions { display: flex; flex-wrap: wrap; gap: 10px; margin: 10px 0; }
  .xifres { display: flex; flex-wrap: wrap; gap: 12px; margin: 14px 0 18px; }
  .xifres > div { display: grid; padding: 12px 16px; min-width: 140px; }
  .xifres strong { font-size: 1.5rem; }
  .mostres span, .avisos span { display: block; }
  .mostres { color: var(--suau); }
  .avisos { font-size: .875rem; }
  .estat { min-width: 170px; }
  .estat label { display: flex; gap: 6px; align-items: center; font-weight: 400; margin-top: 6px; }
  .estat small { display: block; }
  .etiqueta { border: 1px solid var(--linia-forta); border-radius: 999px; padding: 0 8px; font-size: .8125rem; white-space: nowrap; }
  .etiqueta.error, .etiqueta.repetida { color: var(--alerta); border-color: var(--alerta); }
  .etiqueta.possible { background: var(--avis-fons); color: var(--avis-tinta); border-color: var(--llauto); }
  .etiqueta.nova { color: var(--ok); border-color: var(--ok); }
  tr.imp-error td, tr.imp-repetida td { color: var(--suau); }
  .num { text-align: right; }
  .taula tbody tr { cursor: default; }
  select { min-width: 220px; }
</style>
