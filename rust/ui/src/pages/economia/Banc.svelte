<script lang="ts">
  // Fitxers del banc: s'obri l'extracte o l'avís de devolucions que dona la web del banc i Compàs el compara amb el llibre de caixa.
  // No es connecta amb el banc: tot es fa amb el fitxer que la persona ha baixat.
  import { triaFitxer } from '../../lib/fitxers';
  import { api, comError, type FitxerBanc, type LiniaBanc } from '../../lib/api';
  import { confirma } from '../../lib/dialeg';
  import { dataLlegible, euros, t } from '../../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../../lib/rutes.svelte';
  import { avisa, pot } from '../../lib/sessio.svelte';

  let f = $state<FitxerBanc | null>(null);
  let cami = $state('');
  let error = $state('');
  let llegint = $state(false);
  let categories = $state<[string, string][]>([]);
  // Què s'ha triat: rebuts per a marcar com a retornats i línies per a afegir (índex → categoria)
  let retornar = $state<Record<number, boolean>>({});
  let afegir = $state<Record<number, string>>({});
  let filtre = $state<'tot' | 'falta' | 'quadra' | 'devolucio'>('tot');

  const edita = $derived(pot('economia.edit'));
  const nom = $derived(cami.split(/[\\/]/).pop() ?? '');

  $effect(() => {
    api.categoriesCaixa().then((c) => (categories = c)).catch(() => {});
  });
  // Es pot obrir directament un fitxer (#/banc?fitxer=…)
  $effect(() => {
    const p = ruta.params.fitxer;
    if (p && p !== cami) {
      cami = p;
      llig();
    }
  });

  async function obri() {
    let x: string | null;
    try {
      x = await triaFitxer([{ name: t('banc.fitxers'), extensions: ['n43', 'q43', 'aeb', 'csb', 'txt', 'dat', 'xml', 'TXT', 'XML'] }]);
    } catch (e) {
      error = comError(e).missatge;
      return;
    }
    if (!x) return;
    cami = x;
    await llig();
  }

  async function llig() {
    llegint = true;
    error = '';
    try {
      f = await api.lligFitxerBanc(cami);
      retornar = Object.fromEntries(f.devolucions.filter((d) => d.estat !== 'retornat' && d.estat !== 'anullat').map((d) => [d.rebut, true]));
      afegir = {};
      filtre = 'tot';
    } catch (x) {
      f = null;
      error = comError(x).missatge;
    } finally {
      llegint = false;
    }
  }

  const compta = (e: string) => f?.linies.filter((l) => l.estat === e).length ?? 0;
  const visibles = $derived(f ? f.linies.map((l, i) => [l, i] as [LiniaBanc, number]).filter(([l]) => filtre === 'tot' || l.estat === filtre) : []);
  const motiu = (m: string | null) => {
    if (!m) return '';
    const k = 'banc.motiu.' + m;
    const x = t(k);
    return x === k ? m : `${x} (${m})`;
  };
  const perRetornar = $derived(Object.entries(retornar).filter(([, v]) => v).map(([k]) => Number(k)));
  const perAfegir = $derived(Object.entries(afegir).filter(([, c]) => c).map(([k, c]) => [Number(k), c] as [number, string]));
  const diferencia = $derived(f && f.saldo_final !== null && f.saldo_compas !== null ? Math.round((f.saldo_final - f.saldo_compas) * 100) / 100 : null);

  async function marca() {
    if (!f || !perRetornar.length) return;
    if (!(await confirma(t('banc.confirma_retorns', perRetornar.length)))) return;
    try {
      const n = await api.marcaDevolucions(
        perRetornar.map((id) => {
          const d = f!.devolucions.find((x) => x.rebut === id)!;
          return { rebut: id, motiu: d.motiu, data: d.data };
        }),
      );
      avisa(t('banc.retorns_fets', n));
      await llig();
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function afig() {
    if (!f || !perAfegir.length) return;
    try {
      const n = await api.afigMovimentsBanc(
        perAfegir.map(([i, categoria]) => ({ data: f!.linies[i].data, concepte: f!.linies[i].concepte, import: f!.linies[i].import, categoria })),
      );
      avisa(t('banc.afegits', n));
      await llig();
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  function obriMoviment([tipus, id]: [string, number]) {
    if (tipus === 'remesa') vesA('remesa', { id });
    else if (tipus === 'loteria') vesA('loteria', { id });
    else if (tipus !== 'subvencio_cobraments') vesA('fila', { e: tipus, id });
  }
</script>

<div class="cap-pagina">
  <h1>{t('menu.banc')}</h1>
  <div class="accions">
    {#if f}<button class="secundari" onclick={llig} disabled={llegint}>{t('banc.torna_llegir')}</button>{/if}
    <button onclick={obri} disabled={llegint}>{t('banc.obri')}</button>
  </div>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if !f}
  <section class="superficie explica">
    <h2>{t('banc.que_es')}</h2>
    <p>{t('banc.intro')}</p>
    <ul>
      <li>{t('banc.intro_extracte')}</li>
      <li>{t('banc.intro_devolucions')}</li>
    </ul>
    <p class="suau">{t('banc.intro_privacitat')}</p>
    <button onclick={obri} disabled={llegint}>{t('banc.obri')}</button>
  </section>
{:else}
  <p class="suau fitxer">{[t('banc.format.' + f.format), nom, f.compte, f.des && f.fins ? t('banc.periode', dataLlegible(f.des), dataLlegible(f.fins)) : null].filter(Boolean).join(' · ')}</p>

  {#if f.format === 'n43' || f.format === 'camt053'}
    <div class="xifres">
      <div><span>{t('banc.quadren')}</span><strong>{compta('quadra')}</strong></div>
      <div><span>{t('banc.falten')}</span><strong class={{ menys: compta('falta') > 0 }}>{compta('falta')}</strong></div>
      <div><span>{t('banc.devolucions')}</span><strong>{compta('devolucio')}</strong></div>
      {#if f.saldo_final !== null}
        <div>
          <span>{t('banc.saldo_banc', f.fins ? dataLlegible(f.fins) : '')}</span><strong>{euros(f.saldo_final)}</strong>
          {#if diferencia !== null}
            <small class={{ menys: diferencia !== 0, ok: diferencia === 0 }}>
              {diferencia === 0 ? t('banc.saldo_quadra') : t('banc.saldo_diferent', euros(f.saldo_compas), euros(diferencia))}
            </small>
          {:else}
            <small class="suau">{t('banc.sense_saldo_inicial')} <a href={enllac('caixa')}>{t('menu.caixa')}</a></small>
          {/if}
        </div>
      {/if}
    </div>
  {/if}

  {#if f.devolucions.length}
    <section class="superficie bloc">
      <h2>{t('banc.rebuts_retornats')}</h2>
      <p class="suau">{t('banc.rebuts_retornats_ajuda')}</p>
      <table class="taula">
        <thead>
          <tr>{#if edita}<th class="marca"><span class="visually-hidden">{t('banc.tria')}</span></th>{/if}<th>{t('ent1.rebuts')}</th><th>{t('ent1.persones')}</th><th class="num">{t('camp.import')}</th><th>{t('banc.motiu')}</th><th>{t('camp.estat')}</th></tr>
        </thead>
        <tbody>
          {#each f.devolucions as d}
            {const fet = $derived(d.estat === 'retornat' || d.estat === 'anullat')}
            <tr>
              {#if edita}<td class="marca"><input type="checkbox" aria-label={`${d.numero} ${d.persona}`} disabled={fet} bind:checked={retornar[d.rebut]} /></td>{/if}
              <td><a href={enllac('fila', { e: 'rebuts', id: d.rebut })}>{d.numero}</a></td>
              <td>{d.persona}</td>
              <td class="num">{euros(d.import)}</td>
              <td>{motiu(d.motiu)}</td>
              <td>{fet ? t('banc.ja_retornat') : t('opt.' + d.estat)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if edita}
        <button onclick={marca} disabled={!perRetornar.length}>{t('banc.marca_retornats', perRetornar.length)}</button>
      {/if}
    </section>
  {/if}

  {#if f.linies.length}
    <section class="superficie bloc">
      <h2>{t('banc.moviments')}</h2>
      <div class="barra-filtres" role="group" aria-label={t('banc.mostra')}>
        {#each [['tot', t('banc.tots', f.linies.length)], ['falta', t('banc.f_falten', compta('falta'))], ['quadra', t('banc.f_quadren', compta('quadra'))], ['devolucio', t('banc.f_devolucions', compta('devolucio'))]] as [v, txt]}
          <button class={['pastilla', { actiu: filtre === v }]} aria-pressed={filtre === v} onclick={() => (filtre = v as typeof filtre)}>{txt}</button>
        {/each}
      </div>
      <table class="taula moviments">
        <thead>
          <tr><th>{t('camp.data')}</th><th>{t('banc.concepte_banc')}</th><th class="num">{t('camp.import')}</th><th>{t('banc.a_compas')}</th></tr>
        </thead>
        <tbody>
          {#each visibles as [l, i]}
            <tr class={l.estat}>
              <td class="data">{dataLlegible(l.data)}</td>
              <td>{l.concepte}</td>
              <td class={['num', { mes: l.import > 0, menys: l.import < 0 }]}>{euros(l.import)}</td>
              <td>
                {#if l.estat === 'quadra' && l.compas}
                  <span class="estat ok">✓</span>
                  <button class="enllac" onclick={() => obriMoviment(l.compas!)}>{l.compas_concepte}</button>
                {:else if l.estat === 'devolucio'}
                  <span class="estat">↩</span> {t('banc.es_devolucio')}
                {:else if edita}
                  <label class="visually-hidden" for={`cat-${i}`}>{t('banc.afig_amb_categoria')}</label>
                  <select id={`cat-${i}`} bind:value={afegir[i]}>
                    <option value="">{t('banc.no_afegir')}</option>
                    {#each categories as [c, n]}<option value={c}>{t('banc.afig_a', n)}</option>{/each}
                  </select>
                {:else}
                  <span class="menys">{t('banc.no_es')}</span>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if edita && compta('falta')}
        <div class="peu">
          <button onclick={afig} disabled={!perAfegir.length}>{t('banc.afig', perAfegir.length)}</button>
          <span class="suau">{t('banc.afig_ajuda')}</span>
        </div>
      {/if}
    </section>
  {/if}

  {#if f.nomes_compas.length}
    <section class="superficie bloc">
      <h2>{t('banc.nomes_compas')}</h2>
      <p class="suau">{t('banc.nomes_compas_ajuda')}</p>
      <table class="taula">
        <thead><tr><th>{t('camp.data')}</th><th>{t('camp.concepte')}</th><th class="num">{t('camp.import')}</th></tr></thead>
        <tbody>
          {#each f.nomes_compas as m}
            <tr class="clicable" onclick={() => obriMoviment(m.enllac)}>
              <td class="data">{dataLlegible(m.data)}</td><td>{m.concepte}</td><td class="num">{euros(m.import)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/if}
{/if}

<style>
  .explica { max-width: 760px; }
  .explica h2 { margin-top: 0; }
  .explica li { margin-bottom: 6px; }
  .fitxer { margin-top: -6px; }
  .xifres { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 12px; margin: 12px 0 18px; align-items: start; }
  .xifres div { display: flex; flex-direction: column; gap: 4px; padding: 14px 16px; background: var(--superficie); border: 1px solid var(--linia); border-radius: var(--radi); }
  .xifres span, .xifres small { color: var(--suau); font-size: .9375rem; }
  .xifres strong { font-size: 1.375rem; font-variant-numeric: tabular-nums; }
  .xifres small.ok { color: var(--ok); }
  .xifres small.menys, .menys { color: var(--alerta); }
  .mes { color: var(--ok); }
  .bloc { margin-bottom: 16px; }
  .bloc h2 { margin-top: 0; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .data { white-space: nowrap; font-variant-numeric: tabular-nums; }
  .marca { width: 2.5em; }
  .moviments td:last-child { min-width: 220px; }
  .estat { display: inline-block; width: 1.4em; text-align: center; font-weight: 700; }
  .estat.ok { color: var(--ok); }
  tr.falta td:first-child { box-shadow: inset 3px 0 0 var(--alerta); }
  .enllac { background: none; border: 0; padding: 0; color: inherit; text-decoration: underline; cursor: pointer; font: inherit; text-align: left; min-height: 0; }
  .pastilla { min-height: 34px; padding: 4px 12px; border-radius: 999px; background: var(--superficie); color: var(--tinta); border: 1px solid var(--linia-forta); }
  .pastilla.actiu { background: var(--nit); color: #fff; border-color: var(--nit); }
  .peu { display: flex; align-items: center; gap: 12px; margin-top: 12px; flex-wrap: wrap; }
  .clicable { cursor: pointer; }
</style>
