<script lang="ts">
  // Genera rebuts: quotes de soci d'un període o l'escola d'un mes, amb previsualització abans de fer-los
  import { api, comError, type DemandaRebuts, type OpcionsGeneracio, type Previsualitzacio } from '../../lib/api';
  import { euros, t } from '../../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../../lib/rutes.svelte';
  import { confirma } from '../../lib/dialeg';
  import { avisa } from '../../lib/sessio.svelte';

  let op = $state<OpcionsGeneracio | null>(null);
  let d = $state<DemandaRebuts>({ tipus: ruta.params.tipus ?? 'socis', any: null, curs: null, periode: '', activitat: ruta.params.activitat ? Number(ruta.params.activitat) : null });
  let data = $state(new Date().toISOString().slice(0, 10));
  let prev = $state<Previsualitzacio | null>(null);
  let obert = $state<string | null>(null);
  let error = $state('');

  async function carrega() {
    try {
      op = await api.opcionsGeneracio(d.any, d.curs);
      d.any = op.any;
      d.curs = op.curs;
      const llista = d.tipus === 'socis' ? op.periodes_quotes : op.periodes_escola;
      if (!llista.some(([k]) => k === d.periode)) d.periode = llista[0]?.[0] ?? '';
      if (d.tipus === 'activitat' && !op.activitats?.some((a) => a.id === d.activitat)) d.activitat = op.activitats?.[0]?.id ?? null;
      prev = null;
    } catch (x) {
      error = comError(x).missatge;
    }
  }
  carrega();

  async function previsualitza(e?: SubmitEvent) {
    e?.preventDefault();
    error = '';
    try {
      prev = await api.previsualitzaRebuts($state.snapshot(d));
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function genera() {
    if (!prev || !(await confirma(t('genera.confirma', prev.nous)))) return;
    try {
      const [n, total] = await api.generaRebuts($state.snapshot(d), data);
      avisa(t('genera.fet', n, euros(total)));
      if (d.tipus === 'activitat' && d.activitat) vesA('fila', { e: 'activitats', id: d.activitat });
      else vesA('llista', { e: 'rebuts', filtre: 'per_cobrar' });
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  const periodes = $derived(op ? (d.tipus === 'socis' ? op.periodes_quotes : op.periodes_escola) : []);
</script>

<div class="cap-pagina">
  <div>
    <p class="tornar"><a href={enllac('economia')}>{t('menu.economia')}</a></p>
    <h1>{t('genera.titol')}</h1>
  </div>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if op}
  <form class="superficie" onsubmit={previsualitza}>
    <fieldset class="camp">
      <legend>{t('genera.titol')}</legend>
      <div class="tipus">
        <label class={['opcio', { triada: d.tipus === 'socis' }]}>
          <input type="radio" bind:group={d.tipus} value="socis" onchange={carrega} />
          <span><strong>{t('genera.quotes')}</strong><small>{t('genera.quotes_ajuda')}</small></span>
        </label>
        {#if op.escola}
          <label class={['opcio', { triada: d.tipus === 'escola' }]}>
            <input type="radio" bind:group={d.tipus} value="escola" onchange={carrega} />
            <span><strong>{t('genera.escola')}</strong><small>{t('genera.escola_ajuda')}</small></span>
          </label>
        {/if}
        {#if op.activitats}
          <label class={['opcio', { triada: d.tipus === 'activitat' }]}>
            <input type="radio" bind:group={d.tipus} value="activitat" onchange={carrega} />
            <span><strong>{t('genera.activitat')}</strong><small>{t('genera.activitat_ajuda')}</small></span>
          </label>
        {/if}
        {#if op.federades}
          <label class={['opcio', { triada: d.tipus === 'federades' }]}>
            <input type="radio" bind:group={d.tipus} value="federades" onchange={carrega} />
            <span><strong>{t('genera.federades')}</strong><small>{t('genera.federades_ajuda')}</small></span>
          </label>
        {/if}
      </div>
    </fieldset>
    <div class="fila-camps">
      {#if d.tipus === 'activitat'}
        <div class="camp">
          <label for="activitat">{t('ent1.activitats')}</label>
          {#if op.activitats?.length}
            <select id="activitat" bind:value={d.activitat} onchange={() => (prev = null)}>{#each op.activitats as a}<option value={a.id}>{a.nom}</option>{/each}</select>
          {:else}
            <p class="suau">{t('genera.sense_activitats')}</p>
          {/if}
        </div>
      {:else if d.tipus === 'socis' || d.tipus === 'federades'}
        <div class="camp">
          <label for="any">{t('genera.any')}</label>
          <select id="any" bind:value={d.any} onchange={carrega}>{#each op.anys as [a, n]}<option value={a}>{n}</option>{/each}</select>
        </div>
      {:else}
        <div class="camp">
          <label for="curs">{t('camp.curs_id')}</label>
          <select id="curs" bind:value={d.curs} onchange={carrega}>{#each op.cursos as c}<option value={c.id}>{c.nom}</option>{/each}</select>
        </div>
      {/if}
      {#if d.tipus === 'socis' || d.tipus === 'escola'}
        <div class="camp">
          <label for="periode">{t('genera.periode')}</label>
          <select id="periode" bind:value={d.periode} onchange={() => (prev = null)} disabled={!periodes.length}>
            {#each periodes as [k, n]}<option value={k}>{n}</option>{/each}
          </select>
        </div>
      {/if}
    </div>
    {#if d.tipus === 'socis' && !periodes.length}
      <p class="avis pendent">{t('genera.sense_tarifes_quota')} <a href={enllac('fila-form', { e: 'tarifes' })}>{t('economia.crea_tarifa')}</a></p>
    {/if}
    <button disabled={d.tipus === 'activitat' ? !d.activitat : d.tipus !== 'federades' && !d.periode}>{t('genera.previsualitza')}</button>
  </form>

  {#if prev}
    <section class="resultat" aria-live="polite">
      <h2>{prev.titol}</h2>
      {#if prev.nous}
        <p>{t('genera.resum', prev.nous, euros(prev.total_nous), prev.rebuts.length - prev.nous)}</p>
      {:else}
        <p class="buit">{t('genera.cap')}</p>
      {/if}
      {#if prev.sense_mandat}<p class="avis pendent">{t('genera.sense_mandat', prev.sense_mandat)}</p>{/if}
      {#if prev.sense_tarifa.length}<p class="avis pendent">{t('genera.sense_tarifa', prev.sense_tarifa.length)} {prev.sense_tarifa.join(', ')}</p>{/if}
      {#if prev.sense_pagador.length}<p class="avis pendent">{t('genera.sense_pagador', prev.sense_pagador.length)} {prev.sense_pagador.join(', ')}</p>{/if}

      {#if prev.rebuts.length}
        <table class="taula">
          <thead><tr><th>{t('genera.pagador')}</th><th>{t('camp.forma_pagament')}</th><th class="num">{t('camp.import')}</th><th></th></tr></thead>
          <tbody>
            {#each prev.rebuts as r}
              <tr class={{ ja: r.existeix || r.total <= 0 }}>
                <td>
                  <button type="button" class="enllac" aria-expanded={obert === r.clau} onclick={() => (obert = obert === r.clau ? null : r.clau)}>{r.nom}</button>
                  {#if obert === r.clau}
                    <ul class="linies">{#each r.linies as l}<li><span>{l.concepte}</span><span class="num">{euros(l.import)}</span></li>{/each}</ul>
                  {/if}
                </td>
                <td>{t('opt.' + r.forma)}</td>
                <td class="num"><strong>{euros(r.total)}</strong></td>
                <td>{r.existeix ? t('genera.ja_existeix', r.existeix) : r.total <= 0 ? t('genera.zero') : t('genera.nou')}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
      {#if prev.nous}
        <div class="genera">
          <div class="camp">
            <label for="data">{t('camp.data_emissio')}</label>
            <input id="data" type="date" bind:value={data} />
          </div>
          <button onclick={genera}>{t('genera.crea', prev.nous)}</button>
        </div>
      {/if}
      <p class="suau nota">{t('genera.nota')}</p>
    </section>
  {/if}
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  form { max-width: 820px; }
  .tipus { display: grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap: 10px; }
  .opcio { display: flex; gap: 12px; align-items: flex-start; padding: 12px 14px; border: 1.5px solid var(--linia-forta); border-radius: var(--radi-petit); cursor: pointer; }
  .opcio.triada { border-color: var(--llauto); background: var(--llauto-clar); }
  .opcio input { margin-top: 4px; }
  .opcio span { display: grid; gap: 2px; }
  .opcio small { color: var(--suau); }
  .resultat { margin-top: 26px; max-width: 980px; }
  .resultat h2 { margin: 0 0 8px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .taula tbody tr { cursor: default; }
  tr.ja td { color: var(--suau); }
  .linies { list-style: none; padding: 6px 0 0; margin: 0; font-size: .9375rem; display: grid; gap: 2px; }
  .linies li { display: flex; justify-content: space-between; gap: 16px; color: var(--suau); }
  .genera { display: flex; gap: 14px; align-items: end; flex-wrap: wrap; margin-top: 18px; }
  .genera .camp { margin: 0; }
  .nota { font-size: .9375rem; margin-top: 16px; }
</style>
