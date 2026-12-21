<script lang="ts">
  // Pressupost de l'any: el que es preveu en cada categoria del llibre de caixa, al costat del que ja s'ha ingressat i gastat
  import { api, comError, type LiniaPressupost, type Pressupost } from '../../lib/api';
  import { euros, t } from '../../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../../lib/rutes.svelte';
  import { avisa, pot } from '../../lib/sessio.svelte';

  let p = $state<Pressupost | null>(null);
  let error = $state('');
  // Els imports que s'escriuen, per categoria i tipus («quotes|ingres» → «3000»)
  let valors = $state<Record<string, string>>({});
  let canviat = $state(false);

  const any = $derived(ruta.params.any ? Number(ruta.params.any) : null);
  const edita = $derived(pot('economia.edit'));
  const clau = (l: { categoria: string; tipus: string }) => `${l.categoria}|${l.tipus}`;
  const text = (x: number) => (x ? String(x).replace('.', ',') : '');
  const numero = (s: string | undefined) => {
    let x = (s ?? '').trim().replace(/\s|€/g, '');
    // «1.234,50» i «1.234» (punts de milers) o «12.5» (punt decimal)
    if (x.includes(',')) x = x.replace(/\./g, '').replace(',', '.');
    else if (/^\d{1,3}(\.\d{3})+$/.test(x)) x = x.replace(/\./g, '');
    const n = Number(x);
    return Number.isFinite(n) ? n : NaN;
  };

  function carrega() {
    api.pressupost(any).then((x) => {
      p = x;
      const v: Record<string, string> = {};
      for (const l of [...x.ingressos, ...x.despeses]) v[clau(l)] = text(l.previst);
      valors = v;
      canviat = false;
      error = '';
    }).catch((x) => (error = comError(x).missatge));
  }
  $effect(() => {
    any;
    carrega();
  });

  const previst = (l: LiniaPressupost) => (edita ? numero(valors[clau(l)]) || 0 : l.previst);
  const total = (v: LiniaPressupost[], f: (l: LiniaPressupost) => number) => v.reduce((s, l) => s + f(l), 0);

  async function desa(e: SubmitEvent) {
    e.preventDefault();
    if (!p) return;
    const linies = [...p.ingressos, ...p.despeses].map((l) => ({ categoria: l.categoria, tipus: l.tipus, import: numero(valors[clau(l)]) }));
    if (linies.some((l) => l.import < 0 || Number.isNaN(l.import))) {
      error = t('press.err_import');
      return;
    }
    try {
      await api.desaPressupost(p.any, linies);
      avisa(t('desat'));
      carrega();
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function proposta() {
    if (!p) return;
    try {
      const v = await api.propostaPressupost(p.any);
      if (!v.length) {
        avisa(t('press.sense_proposta'), 'error');
        return;
      }
      const nous = { ...valors };
      for (const l of v) nous[clau(l)] = text(l.import);
      valors = nous;
      canviat = true;
      avisa(t('press.proposta_feta'));
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  // Quant s'ha gastat o ingressat del que es preveia (per a la barra)
  const percent = (real: number, prev: number) => (prev > 0 ? Math.round((real / prev) * 100) : null);
</script>

<div class="cap-pagina">
  <h1>{t('menu.pressupost')}</h1>
  {#if p}
    <div class="accions">
      <a class="boto secundari" href={enllac('caixa', { any: p.any })}>{t('press.veure_caixa')}</a>
    </div>
  {/if}
</div>
<p class="suau intro">{t('press.intro')}</p>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if p}
  <div class="barra-filtres">
    <select aria-label={t('genera.any')} value={String(p.any)} onchange={(e) => vesA('pressupost', { any: e.currentTarget.value })}>
      {#each p.anys as a}<option value={String(a)}>{a}</option>{/each}
    </select>
    {#if edita}
      <button type="button" class="secundari" onclick={proposta}>{t('press.proposta', p.any - 1)}</button>
    {/if}
  </div>

  {const pi = $derived(total(p.ingressos, previst))}
  {const pd = $derived(total(p.despeses, previst))}
  <div class="xifres">
    <div><span>{t('press.ingressos_previstos')}</span><strong>{euros(pi)}</strong><small>{t('press.ja_ingressat', euros(p.real_ingressos))}</small></div>
    <div><span>{t('press.despeses_previstes')}</span><strong>{euros(pd)}</strong><small>{t('press.ja_gastat', euros(p.real_despeses))}</small></div>
    <div><span>{t('press.resultat_previst')}</span><strong class={{ menys: pi - pd < 0 }}>{euros(pi - pd)}</strong><small>{t('press.resultat_real', euros(p.real_ingressos - p.real_despeses))}</small></div>
  </div>

  <form onsubmit={desa} oninput={() => (canviat = true)}>
    {#each [['ingres', p.ingressos], ['despesa', p.despeses]] as [tipus, linies]}
      {const ls = $derived(linies as LiniaPressupost[])}
      <section class="superficie bloc">
        <h2>{tipus === 'ingres' ? t('press.ingressos') : t('press.despeses')}</h2>
        <table class="taula pressupost">
          <thead>
            <tr>
              <th>{t('camp.categoria')}</th>
              <th class="num">{t('press.previst')}</th>
              <th class="num">{tipus === 'ingres' ? t('press.ingressat') : t('press.gastat')}</th>
              <th class="amaga-mobil">{t('press.com_va')}</th>
            </tr>
          </thead>
          <tbody>
            {#each ls as l}
              {const pr = $derived(previst(l))}
              {const pc = $derived(percent(l.real, pr))}
              <tr>
                <td>{l.nom}</td>
                <td class="num">
                  {#if edita}
                    <input class="import" inputmode="decimal" aria-label={`${t('press.previst')}: ${l.nom}`} bind:value={valors[clau(l)]} placeholder="0" />
                  {:else}{euros(l.previst)}{/if}
                </td>
                <td class="num">{l.real ? euros(l.real) : ''}</td>
                <td class="amaga-mobil">
                  {#if pc !== null}
                    <div class="barra" title={`${pc} %`}>
                      <span class={{ passat: tipus === 'despesa' && pc > 100 }} style="width: {Math.min(100, pc)}%"></span>
                    </div>
                    <small class={{ menys: tipus === 'despesa' && pc > 100 }}>{pc} %</small>
                  {:else if l.real}
                    <small class="suau">{t('press.sense_previsio')}</small>
                  {/if}
                </td>
              </tr>
            {/each}
          </tbody>
          <tfoot>
            <tr>
              <th>{t('press.total')}</th>
              <th class="num">{euros(total(ls, previst))}</th>
              <th class="num">{euros(total(ls, (l) => l.real))}</th>
              <td class="amaga-mobil"></td>
            </tr>
          </tfoot>
        </table>
      </section>
    {/each}
    {#if edita}
      <div class="peu-form">
        <button disabled={!canviat}>{t('press.desa', p.any)}</button>
        {#if canviat}<span class="suau">{t('press.sense_desar')}</span>{/if}
      </div>
    {/if}
  </form>
  <p class="suau nota">{t('press.nota')}</p>
{/if}

<style>
  .intro { max-width: 70ch; margin-top: -8px; }
  .xifres { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 12px; margin: 16px 0 18px; }
  .xifres div { display: flex; flex-direction: column; gap: 4px; padding: 14px 16px; background: var(--superficie); border: 1px solid var(--linia); border-radius: var(--radi); }
  .xifres span, .xifres small { color: var(--suau); font-size: .9375rem; }
  .xifres strong { font-size: 1.375rem; font-variant-numeric: tabular-nums; }
  .bloc { margin-bottom: 16px; }
  .bloc h2 { margin-top: 0; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .import { width: 9em; text-align: right; }
  .pressupost td:last-child { min-width: 160px; }
  .barra { display: inline-block; vertical-align: middle; width: 110px; height: 8px; border-radius: 4px; background: var(--linia); overflow: hidden; margin-right: 8px; }
  .barra span { display: block; height: 100%; background: var(--nit-2); border-radius: 4px; }
  .barra span.passat { background: var(--alerta); }
  .menys { color: var(--alerta); }
  tfoot th { border-top: 2px solid var(--linia-forta); }
  .peu-form { display: flex; align-items: center; gap: 12px; position: sticky; bottom: 0; padding: 12px 0; background: var(--paper); }
  .nota { max-width: 70ch; }
  @media (prefers-color-scheme: dark) {
    .barra span { background: var(--llauto); }
  }
</style>
