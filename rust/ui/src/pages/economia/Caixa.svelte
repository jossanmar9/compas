<script lang="ts">
  // Llibre de caixa: tots els ingressos i despeses de l'any, amb el saldo de cada moviment
  import { save } from '@tauri-apps/plugin-dialog';
  import { api, comError, type LlibreCaixa } from '../../lib/api';
  import { dataLlegible, euros, t } from '../../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../../lib/rutes.svelte';
  import { avisa, pot } from '../../lib/sessio.svelte';

  let l = $state<LlibreCaixa | null>(null);
  let error = $state('');
  let saldos = $state(false);
  let banc = $state('');
  let caixa = $state('');

  const any = $derived(ruta.params.any ? Number(ruta.params.any) : null);
  const compte = $derived(ruta.params.compte ?? '');
  const carrega = () =>
    api.llibreCaixa(any, compte || null).then((x) => {
      l = x;
      banc = x.saldo_banc === null ? '' : String(x.saldo_banc).replace('.', ',');
      caixa = x.saldo_caixa === null ? '' : String(x.saldo_caixa).replace('.', ',');
    }).catch((x) => (error = comError(x).missatge));
  $effect(() => {
    any; compte;
    carrega();
  });

  async function desaSaldos(e: SubmitEvent) {
    e.preventDefault();
    try {
      await api.desaSaldosCaixa(l!.any, banc || null, caixa || null);
      avisa(t('desat'));
      saldos = false;
      carrega();
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function exporta() {
    try {
      const nom = await api.csvCaixa(l!.any, compte || null, null);
      const desti = await save({ defaultPath: nom, filters: [{ name: 'CSV', extensions: ['csv'] }] });
      if (!desti) return;
      await api.csvCaixa(l!.any, compte || null, desti);
      avisa(t('desat'));
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  // On es mira cada moviment
  function obri([tipus, id]: [string, number]) {
    if (tipus === 'remesa') vesA('remesa', { id });
    else if (tipus === 'loteria') vesA('loteria', { id });
    else if (tipus !== 'subvencio_cobraments') vesA('fila', { e: tipus, id });
  }
</script>

<div class="cap-pagina">
  <h1>{t('menu.caixa')}</h1>
  <div class="accions">
    {#if pot('economia.edit')}<a class="boto" href={enllac('fila-form', { e: 'moviments' })}>{t('caixa.nou')}</a>{/if}
    <a class="boto secundari" href={enllac('banc')}>{t('banc.quadra_boto')}</a>
    <button class="secundari" onclick={exporta} disabled={!l}>CSV</button>
    <a class="boto secundari" href={enllac('llista', { e: 'categories_caixa' })}>{t('ent.categories_caixa')}</a>
  </div>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if l}
  <div class="barra-filtres">
    <select aria-label={t('genera.any')} value={String(l.any)} onchange={(e) => vesA('caixa', { any: e.currentTarget.value, compte: compte || undefined })}>
      {#each l.anys as a}<option value={String(a)}>{a}</option>{/each}
    </select>
    <select aria-label={t('camp.compte')} value={compte} onchange={(e) => vesA('caixa', { any: l!.any, compte: e.currentTarget.value || undefined })}>
      <option value="">{t('caixa.tots_comptes')}</option>
      <option value="banc">{t('opt.banc')}</option>
      <option value="caixa">{t('opt.caixa')}</option>
    </select>
    {#if pot('economia.edit')}<button class="secundari" onclick={() => (saldos = !saldos)} aria-expanded={saldos}>{t('caixa.saldos', l.any)}</button>{/if}
  </div>

  {#if saldos}
    <form class="superficie saldos" onsubmit={desaSaldos}>
      <p class="suau">{t('caixa.saldos_ajuda')}</p>
      <div class="fila-camps">
        <div class="camp"><label for="sb">{t('opt.banc')}</label><input id="sb" inputmode="decimal" bind:value={banc} /></div>
        <div class="camp"><label for="sc">{t('opt.caixa')}</label><input id="sc" inputmode="decimal" bind:value={caixa} /></div>
      </div>
      <button>{t('desa')}</button>
    </form>
  {/if}

  <div class="xifres">
    <div><span>{t('caixa.saldo_inicial')}</span><strong>{euros(l.saldo_inicial)}</strong></div>
    <div><span>{t('caixa.ingressos', l.any)}</span><strong class="mes">{euros(l.ingressos)}</strong></div>
    <div><span>{t('caixa.despeses', l.any)}</span><strong class="menys">{euros(l.despeses)}</strong></div>
    <div><span>{t('caixa.saldo_final')}</span><strong>{euros(l.saldo_final)}</strong></div>
  </div>

  {#if l.moviments.length}
    <table class="taula llibre">
      <thead>
        <tr><th>{t('camp.data')}</th><th>{t('camp.concepte')}</th><th class="amaga-mobil">{t('camp.categoria')}</th><th class="amaga-mobil">{t('camp.compte')}</th><th class="num">{t('caixa.ingressos_col')}</th><th class="num">{t('caixa.despeses_col')}</th><th class="num amaga-mobil">{t('caixa.saldo')}</th></tr>
      </thead>
      <tbody>
        {#each l.moviments as m}
          <tr onclick={() => obri(m.enllac)} class:auto={m.enllac[0] !== 'moviments'}>
            <td class="data">{dataLlegible(m.data)}</td>
            <td>{m.concepte}{#if m.justificant && m.enllac[0] === 'moviments'}<small class="suau just">{m.justificant}</small>{/if}</td>
            <td class="amaga-mobil">{m.categoria}</td>
            <td class="amaga-mobil">{t('opt.' + m.compte)}</td>
            <td class="num mes">{m.import > 0 ? euros(m.import) : ''}</td>
            <td class="num menys">{m.import < 0 ? euros(-m.import) : ''}</td>
            <td class="num amaga-mobil">{euros(m.saldo)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p class="buit">{t('app.encara_cap', t('ent1.moviments').toLowerCase())}</p>
  {/if}

  {#if l.per_categoria.length}
    <section class="superficie cat">
      <h2>{t('caixa.per_categoria')}</h2>
      <table class="taula">
        <thead><tr><th>{t('camp.categoria')}</th><th class="num">{t('caixa.ingressos_col')}</th><th class="num">{t('caixa.despeses_col')}</th><th class="num">{t('caixa.resultat')}</th></tr></thead>
        <tbody>
          {#each l.per_categoria as [c, i, d]}
            <tr><td>{c}</td><td class="num">{i ? euros(i) : ''}</td><td class="num">{d ? euros(d) : ''}</td><td class="num">{euros(i - d)}</td></tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/if}
  <p class="suau nota">{t('caixa.nota')}</p>
{/if}

<style>
  .saldos { max-width: 620px; margin-bottom: 18px; }
  .xifres { display: grid; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); gap: 12px; margin-bottom: 18px; }
  .xifres div { display: flex; flex-direction: column; gap: 4px; padding: 14px 16px; background: var(--superficie); border: 1px solid var(--linia); border-radius: var(--radi); }
  .xifres span { color: var(--suau); font-size: .9375rem; }
  .xifres strong { font-size: 1.375rem; font-variant-numeric: tabular-nums; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .just { display: block; }
  .data { white-space: nowrap; font-variant-numeric: tabular-nums; }
  .mes { color: var(--ok, #1d6b3a); }
  .menys { color: var(--alerta); }
  .llibre tr.auto td:first-child { box-shadow: inset 3px 0 0 var(--llauto); }
  .cat { margin-top: 22px; max-width: 760px; }
  .cat h2 { margin: 0 0 12px; }
  .cat .taula tbody tr { cursor: default; }
  .nota { font-size: .9375rem; margin-top: 18px; max-width: 80ch; }
</style>
