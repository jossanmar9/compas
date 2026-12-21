<script lang="ts">
  // Un sorteig de loteria: paperets i diners, entregar paperets i la llista d'entregues
  import { api, comError, type ResumLoteria } from '../../lib/api';
  import { dataLlegible, euros, t } from '../../lib/i18n.svelte';
  import { enllac, vesA } from '../../lib/rutes.svelte';
  import { avisa, pot } from '../../lib/sessio.svelte';

  let { id }: { id: number } = $props();
  let r = $state<ResumLoteria | null>(null);
  let error = $state('');
  // Entrega nova
  let cerca = $state('');
  let trobades = $state<{ id: number; nom: string }[]>([]);
  let persona = $state<{ id: number; nom: string } | null>(null);
  let caixa = $state(false);
  let quants = $state('');
  let desDe = $state('');
  let errEntrega = $state('');
  // L'última entrega, per si s'ha fet per error i es vol desfer
  let ultima = $state<{ missatge: string; id: number } | null>(null);

  const carrega = () => api.resumLoteria(id).then((x) => {
    r = x;
    if (!quants) quants = String(x.mida);
  }).catch((x) => (error = comError(x).missatge));
  $effect(() => {
    id;
    carrega();
  });

  let temps: ReturnType<typeof setTimeout> | undefined;
  function busca() {
    clearTimeout(temps);
    temps = setTimeout(async () => {
      trobades = cerca.trim() ? (await api.persones({ cerca, filtre: 'tots' })).files.slice(0, 8).map((p) => ({ id: p.id!, nom: p.nom_complet })) : [];
    }, 150);
  }

  async function entrega(e: SubmitEvent) {
    e.preventDefault();
    errEntrega = '';
    if (!persona && !caixa) {
      errEntrega = t('loteria.a_qui');
      return;
    }
    try {
      const [missatge, eid] = await api.entregaLoteria(id, caixa ? null : persona!.id, Number(quants), desDe ? Number(desDe) : null);
      ultima = { missatge, id: eid };
      persona = null;
      caixa = false;
      desDe = '';
      carrega();
    } catch (x) {
      errEntrega = comError(x).missatge;
    }
  }
  async function desfes() {
    if (!ultima) return;
    try {
      await api.desfesEntrega(ultima.id);
      avisa(t('loteria.desfeta'));
      ultima = null;
      carrega();
    } catch (x) {
      errEntrega = comError(x).missatge;
    }
  }
  const num = (n: number | null) => (n === null ? '' : String(n).padStart(4, '0'));
</script>

{#if error}<div class="avis error" role="alert">{error}</div>{/if}
{#if r}
  <div class="cap-pagina">
    <div>
      <p class="tornar"><a href={enllac('llista', { e: 'loteries' })}>{t('ent.loteries')}</a></p>
      <h1>{r.nom}</h1>
      <p class="suau subt">{r.descripcio}</p>
    </div>
    <div class="accions">
      <a class="boto secundari" href={enllac('imprimeix', { doc: 'participacions', loteria: id })}>{t('loteria.imprimeix_totes')}</a>
      <a class="boto secundari" href={enllac('fila', { e: 'loteries', id })}>{t('loteria.fitxa')}</a>
    </div>
  </div>

  {#if r.fets === null}<div class="avis pendent"><p>{t('loteria.sense_talonaris_fets')}</p></div>{/if}

  <div class="dues">
    <section class="superficie">
      <h2>{t('loteria.paperets')}</h2>
      <dl class="xifres">
        {#if r.fets !== null}<dt>{t('loteria.fets_n', r.talonaris ?? 0, r.mida)}</dt><dd>{r.fets}</dd>{/if}
        <dt>{t('loteria.repartits_n', r.persones)}</dt><dd>{r.repartits}</dd>
        <dt>{t('loteria.tornats')}</dt><dd>{r.tornats}</dd>
        <dt>{t('loteria.venuts')}</dt><dd>{r.venuts}</dd>
        <dt>{t('loteria.fora', r.oberts)}</dt><dd>{r.fora}</dd>
        {#if r.a_caixa !== null}<dt>{t('loteria.a_caixa_n', r.sense_repartir ?? 0, r.tornats)}</dt><dd>{r.a_caixa}</dd>{/if}
      </dl>
    </section>
    <section class="superficie">
      <h2>{t('loteria.diners')}</h2>
      <dl class="xifres">
        <dt>{t('loteria.d_hauriem')} <small>{t('loteria.d_hauriem_n', r.venuts, euros(r.preu))}</small></dt><dd>{euros(r.hauriem)}</dd>
        <dt>{t('loteria.d_cobrat')} {#if r.per_forma.length}<small>{r.per_forma.map(([f, s]) => `${f}: ${euros(s)}`).join(', ')}</small>{/if}</dt><dd>{euros(r.cobrat)}</dd>
        <dt>{t('loteria.d_falta_cobrar')} <small>{t('loteria.d_falta_cobrar_n')}</small></dt><dd class={{ alerta: r.falta_cobrar > 0 }}>{euros(r.falta_cobrar)}</dd>
        <dt>{t('loteria.d_fora')} <small>{t('loteria.d_fora_n', r.fora, r.oberts)}</small></dt><dd>{euros(r.si_venen)}</dd>
        <dt>{t('loteria.d_a_pagar')} <small>{r.amb_decims ? t('loteria.d_decims', r.decims, euros(r.preu_decim)) : t('loteria.d_sense_decims', r.venuts, euros(r.juga))}</small></dt><dd>{euros(r.a_pagar)}</dd>
        <dt>{t('loteria.d_pagat')} {#if r.data_pagament}<small>{dataLlegible(r.data_pagament)}</small>{/if}</dt><dd>{euros(r.pagat)}</dd>
        <dt>{t('loteria.d_falta_pagar')}</dt><dd class={{ alerta: r.falta_pagar > 0 }}>{euros(r.falta_pagar)}</dd>
        <dt>{t('loteria.d_tindre')} <small>{t('loteria.d_tindre_n', euros(r.caixa), euros(r.banc))}</small></dt><dd><strong>{euros(r.tindre)}</strong></dd>
        <dt>{t('loteria.d_benefici')} <small>{r.fora ? t('loteria.d_benefici_fora') : t('loteria.d_benefici_n')}</small></dt><dd><strong>{euros(r.benefici)}</strong></dd>
      </dl>
      {#if r.amb_decims && r.juguen_fets !== null && Math.abs(r.juguen_fets - r.a_pagar) > 0.01}
        <p class="avis pendent">{t('loteria.d_no_quadra', euros(r.juguen_fets), euros(r.a_pagar))}</p>
      {/if}
    </section>
  </div>

  {#if pot('economia.edit')}
    <section class="superficie entrega">
      <h2>{t('loteria.entrega')}</h2>
      {#if ultima}
        <div class="avis ok desfer" role="status">
          <span>{ultima.missatge}</span>
          <button type="button" class="secundari" onclick={desfes}>{t('loteria.desfes')}</button>
        </div>
      {/if}
      <form onsubmit={entrega}>
        <div class="fila-camps">
          <div class="camp">
            <span class="etiqueta-camp">{t('loteria.a_qui')}</span>
            {#if persona}
              <p class="triada"><strong>{persona.nom}</strong> <button type="button" class="enllac" onclick={() => (persona = null)}>{t('app.canvia')}</button></p>
            {:else if !caixa}
              <input type="search" bind:value={cerca} oninput={busca} placeholder={t('app.cerca_persona')} aria-label={t('loteria.a_qui')} autocomplete="off" />
              {#if trobades.length}
                <ul class="trobades">{#each trobades as o}<li><button type="button" class="secundari" onclick={() => { persona = o; trobades = []; cerca = ''; }}>{o.nom}</button></li>{/each}</ul>
              {/if}
            {/if}
            <label class="check"><input type="checkbox" bind:checked={caixa} onchange={() => (persona = null)} /> {t('loteria.caixa')}</label>
          </div>
          <div class="camp">
            <label for="quants">{t('loteria.quants')}</label>
            <input id="quants" inputmode="numeric" bind:value={quants} />
          </div>
          <div class="camp">
            <label for="des">{t('loteria.des_de')}</label>
            <input id="des" inputmode="numeric" bind:value={desDe} placeholder={r.seguent ? num(r.seguent) : ''} />
          </div>
        </div>
        {#if errEntrega}<p class="error-camp" role="alert">{errEntrega}</p>{/if}
        <button>{t('loteria.entrega_boto')}</button>
        <p class="suau nota">{t('loteria.entrega_ajuda')}</p>
      </form>
    </section>
  {/if}

  <section class="entregues">
    <h2>{t('ent.loteria_entregues')}</h2>
    {#if r.entregues.length}
      <table class="taula">
        <thead>
          <tr><th>{t('loteria.col_persona')}</th><th>{t('loteria.col_numeros')}</th><th class="num">{t('loteria.col_paperets')}</th><th class="num amaga-mobil">{t('loteria.col_venuts')}</th><th class="num amaga-mobil">{t('loteria.col_deute')}</th><th class="num">{t('loteria.col_pagat')}</th><th class="num">{t('loteria.col_falta')}</th></tr>
        </thead>
        <tbody>
          {#each r.entregues as e}
            <tr onclick={() => vesA('fila', { e: 'loteria_entregues', id: e.id })}>
              <td><a href={enllac('fila', { e: 'loteria_entregues', id: e.id })}>{e.persona ?? t('loteria.caixa')}</a></td>
              <td>{#if e.des_de}{num(e.des_de)}–{num(e.fins_a)} <small class="suau">{e.talonaris}</small>{/if}</td>
              <td class="num">{e.participacions}</td>
              <td class="num amaga-mobil">{e.oberta ? '' : e.venuts}</td>
              <td class="num amaga-mobil">{e.oberta ? '' : euros(e.deute)}</td>
              <td class="num">{e.pagat !== null ? euros(e.pagat) : ''}{#if e.forma}<small class="suau forma">{e.forma}</small>{/if}</td>
              <td class="num">{#if e.oberta}<span class="obert">{t('loteria.sense_liquidar')}</span>{:else if e.falta > 0.004}<strong class="alerta">{euros(e.falta)}</strong>{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="buit">{t('loteria.sense_entregues')}</p>
    {/if}
    <p class="suau nota">{t('loteria.nota')}</p>
  </section>
{/if}

<style>
  .desfer { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap; }
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .subt { margin: 6px 0 0; max-width: 70ch; }
  .dues { display: grid; grid-template-columns: repeat(auto-fit, minmax(360px, 1fr)); gap: 20px; align-items: start; }
  section h2 { margin: 0 0 12px; }
  .xifres { display: grid; grid-template-columns: 1fr auto; gap: 8px 18px; margin: 0; }
  .xifres dt small { display: block; color: var(--suau); font-size: .875rem; }
  .xifres dd { margin: 0; text-align: right; font-variant-numeric: tabular-nums; font-weight: 700; white-space: nowrap; }
  .alerta { color: var(--alerta); }
  .entrega, .entregues { margin-top: 22px; }
  .entrega { max-width: 880px; }
  .etiqueta-camp { font-weight: 700; display: block; margin-bottom: 6px; }
  .triada { margin: 0 0 8px; min-height: 44px; display: flex; gap: 12px; align-items: center; }
  .trobades { list-style: none; padding: 0; margin: 8px 0; display: flex; flex-wrap: wrap; gap: 8px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .obert { color: var(--avis-tinta); background: var(--avis-fons); padding: 2px 8px; border-radius: var(--radi-petit); font-size: .875rem; font-weight: 700; }
  .nota { font-size: .9375rem; margin: 14px 0 0; }
  .forma { display: block; }
  @media (max-width: 500px) { .dues { grid-template-columns: 1fr; } }
</style>
