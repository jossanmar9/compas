<script lang="ts">
  // Resum econòmic: què hi ha per cobrar, què s'ha cobrat, qui deu i per on començar
  import { api, comError, type ResumEconomia } from '../../lib/api';
  import { euros, t } from '../../lib/i18n.svelte';
  import { enllac } from '../../lib/rutes.svelte';
  import { basic, modul, pot } from '../../lib/sessio.svelte';
  import Grafica from '../../components/Grafica.svelte';
  import type { Evolucio } from '../../lib/api';

  let r = $state<ResumEconomia | null>(null);
  let ev = $state<Evolucio | null>(null);
  let error = $state('');
  api.resumEconomia().then((x) => (r = x)).catch((x) => (error = comError(x).missatge));
  if (modul('caixa')) api.evolucio().then((x) => (ev = x)).catch(() => {});
  // «12.300 €» sense cèntims, per als eixos
  const eurosRodons = (x: number) => euros(Math.round(x)).replace(',00', '');
</script>

<div class="cap-pagina">
  <h1>{t('menu.economia')}</h1>
  <div class="accions">
    {#if pot('economia.edit')}<a class="boto" href={enllac('genera-rebuts')}>{t('genera.titol')}</a>{/if}
    {#if !basic()}<a class="boto secundari" href={enllac('remeses')}>{t('menu.remeses')}</a>{/if}
    {#if pot('config.manage') && !basic()}<a class="boto secundari" href={enllac('config-economia')}>{t('economia.config')}</a>{/if}
  </div>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if r}
  {#if !r.te_tarifes}
    <div class="avis pendent"><p>{t('economia.sense_tarifes')} {#if pot('economia.edit')}<a href={enllac('fila-form', { e: 'tarifes' })}>{t('economia.crea_tarifa')}</a>{/if}</p></div>
  {/if}
  {#if !r.creditor}
    <div class="avis pendent"><p>{t('remesa.falta_creditor')} {#if pot('config.manage')}<a href={enllac('config-economia')}>{t('economia.config')}</a>{/if}</p></div>
  {/if}

  <div class="xifres">
    <a class="xifra" href={enllac('llista', { e: 'rebuts', filtre: 'per_cobrar' })}>
      <span>{t('economia.per_cobrar', r.per_cobrar[0])}</span><strong>{euros(r.per_cobrar[1])}</strong>
    </a>
    <div class="xifra"><span>{t('economia.cobrat', String(r.any))}</span><strong>{euros(r.cobrat)}</strong></div>
    {#if !basic()}<a class="xifra" href={enllac('remeses')}><span>{t('economia.per_remesa')}</span><strong>{r.per_remesa}</strong></a>{/if}
    <a class={['xifra', { alerta: r.retornats > 0 }]} href={enllac('llista', { e: 'rebuts', filtre: 'retornats' })}><span>{t('economia.retornats')}</span><strong>{r.retornats}</strong></a>
  </div>

  <div class="dues">
    <section class="superficie">
      <div class="cap-seccio">
        <h2>{t('economia.deutes')}</h2>
        <a class="boto secundari" href={enllac('imprimeix', { doc: 'rebuts' })}>{t('economia.imprimeix_efectiu')}</a>
      </div>
      <p class="suau nota">{t('economia.nota_deutes')}</p>
      {#if r.deutes.length}
        <table class="taula">
          <tbody>
            {#each r.deutes as d}
              <tr>
                <td><a href={enllac('persona', { id: d.persona_id })}>{d.nom}</a>{#if d.retornats}<span class="etiqueta">{t('economia.n_retornats', d.retornats)}</span>{/if}</td>
                <td class="num">{d.rebuts}</td>
                <td class="num"><strong>{euros(d.import)}</strong></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="buit-petit">{t('economia.sense_deutes')}</p>
      {/if}
    </section>

    <section class="superficie">
      <h2>{t('economia.per_periode')}</h2>
      {#if r.periodes.length}
        <table class="taula">
          <thead><tr><th>{t('genera.periode')}</th><th class="num">{t('economia.emes')}</th><th class="num">{t('economia.cobrat_col')}</th><th class="num">{t('economia.pendent')}</th></tr></thead>
          <tbody>
            {#each r.periodes as p}
              <tr><td>{p.periode} <small class="suau">({p.rebuts})</small></td><td class="num">{euros(p.emes)}</td><td class="num">{euros(p.cobrat)}</td><td class={['num', { pendent: p.pendent > 0 }]}>{euros(p.pendent)}</td></tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="buit-petit">{t('genera.cap')}</p>
      {/if}
    </section>
  </div>
  {#if ev && ev.ingressos.length > 1 && ev.ingressos.some((x, i) => x || ev!.despeses[i])}
    <section class="superficie evolucio">
      <div class="cap-seccio">
        <h2>{t('graf.economia_titol')}</h2>
        {#if !basic()}<a class="boto secundari" href={enllac('pressupost')}>{t('menu.pressupost')}</a>{/if}
      </div>
      <Grafica
        titol={t('graf.economia')}
        tipus="barres"
        etiquetes={ev.anys.map(String)}
        series={[{ nom: t('caixa.ingressos_col'), valors: ev.ingressos }, { nom: t('caixa.despeses_col'), valors: ev.despeses }]}
        format={eurosRodons}
      />
      <p class="suau nota">{t('graf.nota_caixa')}</p>
    </section>
  {/if}
  <p class="suau nota-final">{t('economia.nota_factures')}</p>
{/if}

<style>
  .evolucio { margin-top: 16px; }
  .xifres { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 12px; margin-bottom: 22px; }
  .xifra { display: flex; flex-direction: column; gap: 4px; padding: 16px 18px; background: var(--superficie); border: 1px solid var(--linia); border-radius: var(--radi); text-decoration: none; color: var(--tinta); }
  a.xifra:hover { border-color: var(--llauto); }
  .xifra span { color: var(--suau); font-size: .9375rem; }
  .xifra strong { font-size: 1.625rem; font-variant-numeric: tabular-nums; }
  .xifra.alerta strong { color: var(--alerta); }
  .dues { display: grid; grid-template-columns: repeat(auto-fit, minmax(380px, 1fr)); gap: 20px; align-items: start; }
  .cap-seccio { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }
  .cap-seccio h2, section h2 { margin: 0 0 8px; }
  .nota { font-size: .9375rem; margin: 6px 0 12px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .pendent { color: var(--alerta); font-weight: 700; }
  .etiqueta { margin-left: 8px; font-size: .8125rem; color: var(--alerta); font-weight: 700; }
  .taula tbody tr { cursor: default; }
  .buit-petit { color: var(--suau); margin: 8px 0 0; }
  .nota-final { margin-top: 22px; font-size: .9375rem; }
  @media (max-width: 500px) { .dues { grid-template-columns: 1fr; } }
</style>
