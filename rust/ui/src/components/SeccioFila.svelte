<script lang="ts">
  // Seccions pròpies d'algunes fitxes: les existències d'un uniforme per talla, el resum d'una subvenció (amb com es
  // justifica), el d'una activitat i les obres d'una agrupació
  import { api, comError, type Fila, type ResumActivitat, type ResumSubvencio } from '../lib/api';
  import { dataLlegible, euros, t } from '../lib/i18n.svelte';
  import { enllac } from '../lib/rutes.svelte';
  import { avisa } from '../lib/sessio.svelte';

  let { entitat, fila }: { entitat: string; fila: Fila } = $props();
  let existencies = $state<[string, number, number, number][] | null>(null);
  let subv = $state<ResumSubvencio | null>(null);
  let act = $state<ResumActivitat | null>(null);
  let obres = $state<number | null>(null);
  let fets = $state<number[]>([]);
  const id = $derived(Number(fila.id));
  function carrega() {
    existencies = subv = act = null;
    obres = null;
    if (entitat === 'uniformes') api.existencies(id).then((r) => (existencies = r));
    if (entitat === 'subvencions') api.resumSubvencio(id).then((r) => { subv = r; fets = r.requisits.filter((x) => x.fet).map((x) => x.id); });
    if (entitat === 'activitats') api.resumActivitat(id).then((r) => (act = r));
    if (entitat === 'agrupacions') api.obresAgrupacio(id).then((r) => (obres = r)).catch(() => {});
  }
  $effect(() => {
    entitat; fila;
    carrega();
  });
  async function desaRequisits(e: SubmitEvent) {
    e.preventDefault();
    try {
      await api.marcaRequisits(id, fets);
      avisa(t('desat'));
      carrega();
    } catch (x) {
      avisa(comError(x).missatge, 'error');
    }
  }
  const pct = (a: number, b: number) => (b > 0 ? Math.min(100, Math.round((a / b) * 100)) : a > 0 ? 100 : 0);
  const total = (i: number) => (existencies ?? []).reduce((s, x) => s + (x[i] as number), 0);
</script>

{#snippet progres(fet: number, total: number, text: string)}
  <div class={['progres', { complet: pct(fet, total) >= 100 }]}>
    <div class="barra" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={pct(fet, total)} aria-label={text}><span style="width: {pct(fet, total)}%"></span></div>
    <span>{text}</span>
  </div>
{/snippet}

{#if subv}
  <section class="superficie">
    <h2>{t('subv.resum')}</h2>
    <div class="xifres">
      <div><strong>{euros(subv.concedit)}</strong><span>{t('camp.import_concedit')}</span></div>
      <div><strong>{euros(subv.cobrat)}</strong><span>{subv.falta_cobrar > 0 ? t('subv.cobrat_falta', euros(subv.falta_cobrar)) : t('subv.cobrat')}</span></div>
      <div><strong>{euros(subv.justificat)}</strong><span>{subv.falta_justificar > 0 ? t('subv.justificat_falta', euros(subv.falta_justificar)) : t('subv.justificat')}</span></div>
    </div>
    {#if subv.justificar > 0}{@render progres(subv.justificat, subv.justificar, t('subv.progres_justificat', euros(subv.justificat), euros(subv.justificar)))}{/if}
    {#if subv.termini}<p class="avis info">{subv.termini}</p>{/if}
  </section>
  <section class="superficie">
    <div class="cap-fill">
      <h2>{t('camp.com_es_justifica')} <span class="compte">{subv.requisits.filter((r) => r.fet).length}/{subv.requisits.length}</span></h2>
      {#if subv.pot_editar}<a class="boto secundari" href={enllac('fila-form', { e: 'subvencions', id })}>{t('subv.canvia_requisits')}</a>{/if}
    </div>
    {#if !subv.requisits.length}
      <p class="suau">{t('subv.sense_requisits')}</p>
    {:else}
      {@render progres(subv.requisits.filter((r) => r.fet).length, subv.requisits.length, t('subv.progres_requisits', subv.requisits.filter((r) => r.fet).length, subv.requisits.length))}
      <form onsubmit={desaRequisits}>
        <ul class="requisits">
          {#each subv.requisits as r}
            <li class={{ fet: r.fet }}>
              <label>
                <input type="checkbox" bind:group={fets} value={r.id} disabled={!subv.pot_editar} />
                <span>{r.nom}{#if r.descripcio}<small>{r.descripcio}</small>{/if}</span>
              </label>
              {#if r.fet && r.data_fet}<span class="etiqueta">{t('subv.fet_el', dataLlegible(r.data_fet))}</span>{/if}
            </li>
          {/each}
        </ul>
        {#if subv.pot_editar}<button>{t('subv.desa_requisits')}</button>{/if}
      </form>
    {/if}
  </section>
{/if}

{#if act}
  <section class="superficie">
    <div class="xifres">
      <div><strong>{act.inscripcions}</strong><span>{t('act.inscripcions')}</span></div>
      <div><strong>{act.places}</strong><span>{t('act.places_ocupades')}</span></div>
      {#if act.lliures !== null}<div><strong>{act.lliures}</strong><span>{t('act.places_lliures')}</span></div>{/if}
      {#if act.import > 0}
        <div><strong>{euros(act.import)}</strong><span>{t('act.import_total')}</span></div>
        {#if act.economia}<div><strong>{act.amb_rebut} / {act.inscripcions}</strong><span>{t('act.amb_rebut')}</span></div>{/if}
      {/if}
    </div>
  </section>
{/if}

{#if obres !== null}
  <section class="superficie cap-fill">
    <h2>{t('menu.repertori')} <span class="compte">{obres}</span></h2>
    <a class="boto secundari" href={enllac('repertori', { agrupacio: String(id) })}>{t('rep.veure_agrupacio')}</a>
  </section>
{/if}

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
              <td class={['num', { neg: tot < 0 }]}>{tot}</td>
              <td class="num">{prest}</td>
              <td class={['num', { neg: disp < 0, esgotat: disp === 0 }]}>{disp}</td>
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
  .cap-fill { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-bottom: 10px; }
  section.cap-fill h2, .cap-fill h2 { margin: 0; }
  .compte { font-size: .875rem; color: var(--suau); font-weight: 400; margin-left: 6px; }
  .xifres { display: flex; flex-wrap: wrap; gap: 12px; }
  .xifres > * { display: grid; padding: 10px 14px; border: 1px solid var(--linia); border-radius: var(--radi-petit); min-width: 150px; color: inherit; text-decoration: none; }
  .xifres strong { font-size: 1.375rem; }
  .xifres span { color: var(--suau); font-size: .9375rem; }
  .progres { display: flex; align-items: center; gap: 12px; margin: 14px 0 6px; }
  .progres .barra { flex: 1; max-width: 420px; height: 10px; border-radius: 999px; background: var(--linia); overflow: hidden; }
  .progres .barra span { display: block; height: 100%; background: var(--llauto); }
  .progres.complet .barra span { background: var(--ok); }
  .requisits { list-style: none; padding: 0; margin: 10px 0 14px; display: grid; gap: 8px; }
  .requisits li { display: flex; justify-content: space-between; gap: 10px; align-items: center; }
  .requisits label { display: flex; gap: 10px; align-items: flex-start; font-weight: 400; }
  .requisits small { display: block; }
  .requisits .fet span { text-decoration: none; }
  .etiqueta { border: 1px solid var(--linia-forta); border-radius: 999px; padding: 0 8px; font-size: .8125rem; white-space: nowrap; }
  .avis.info { margin: 12px 0 0; }
  .taula { max-width: 640px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; }
  .neg { color: var(--alerta); font-weight: 700; }
  .esgotat { color: var(--suau); }
  .taula tbody tr { cursor: default; }
  tfoot td { padding: 10px 14px; border-top: 2px solid var(--linia-forta); font-weight: 700; }
</style>
