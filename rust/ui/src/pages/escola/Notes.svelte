<script lang="ts">
  // Qualificacions: un grup del curs actual, un període i la nota de cada alumne (text lliure: 7, Notable, Apte…)
  import { api, comError, type FullNotes } from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../../lib/rutes.svelte';
  import { avisa, pot } from '../../lib/sessio.svelte';

  let full = $state<FullNotes | null>(null);
  let error = $state('');
  let canvis = $state(false);

  $effect(() => {
    const g = ruta.params.grup ? Number(ruta.params.grup) : null;
    const p = ruta.params.periode ? Number(ruta.params.periode) : null;
    canvis = false;
    api.fullNotes(g, p).then((r) => (full = r)).catch((x) => (error = comError(x).missatge));
  });

  async function desa(e: SubmitEvent) {
    e.preventDefault();
    if (!full?.grup || !full.periode) return;
    error = '';
    try {
      await api.desaNotes(full.grup, full.periode, $state.snapshot(full.notes));
      canvis = false;
      avisa(t('desat'));
    } catch (x) {
      error = comError(x).missatge;
    }
  }

</script>

<div class="cap-pagina">
  <h1>{t('menu.notes')}</h1>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if full}
  {#if !full.grups.length && !full.grup}
    <p class="buit">{t('escola.sense_grups')}</p>
  {:else}
    <div class="barra-filtres" hidden={!full.grup}>
      <select aria-label={t('camp.grup_id')} value={full.grup ? String(full.grup) : ''} onchange={(e) => vesA('notes', { grup: e.currentTarget.value })}>
        <option value="">{t('tria_grup')}</option>
        {#each full.grups as g}<option value={String(g.id)}>{g.nom}</option>{/each}
      </select>
      {#if full.periodes.length}
        <div class="periodes" role="group" aria-label={t('butlleti.periode')}>
          {#each full.periodes as p}
            <a class={['boto', { secundari: p.id !== full.periode }]} aria-current={p.id === full.periode ? 'true' : undefined} href={enllac('notes', { grup: full.grup ?? undefined, periode: p.id })}>{p.nom}</a>
          {/each}
        </div>
      {/if}
    </div>

    {#if !full.grup}
      <ul class="grups" aria-label={t('tria_grup')}>
        {#each full.grups as g}<li><a href={enllac('notes', { grup: g.id })}>{g.nom}</a></li>{/each}
      </ul>
    {:else if !full.periodes.length}
      <div class="avis pendent">
        <p>{t('notes.sense_periodes')}
          {#if pot('escola.edit')}<a href={enllac('fila-form', { e: 'periodes', f_curs_id: full.curs_id ?? undefined })}>{t('notes.crea_periode')}</a>{/if}</p>
      </div>
    {:else if !full.notes.length}
      <p class="buit">{t('escola.grup_buit')}</p>
    {:else}
      <form onsubmit={desa} oninput={() => (canvis = true)}>
        <table class="taula notes">
          <thead><tr><th>{t('ent1.alumnes')}</th><th class="col-nota">{t('camp.nota')}</th><th>{t('notes.observacions')}</th></tr></thead>
          <tbody>
            {#each full.notes as n}
              <tr>
                <td class="alumne">{n.alumne}</td>
                <td><input class="nota" maxlength="20" bind:value={n.nota} aria-label="{t('camp.nota')}: {n.alumne}" /></td>
                <td><textarea rows="1" bind:value={n.observacions} aria-label="{t('camp.observacions')}: {n.alumne}"></textarea></td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="suau ajuda">{t('notes.ajuda')}</p>
        <div class="botons">
          <button>{t('desa')}</button>
          {#if canvis}<span class="pendents" role="status">{t('app.canvis_sense_desar')}</span>{/if}
          <a class="boto secundari" href={enllac('butlletins', { curs: full.curs_id ?? undefined, grup: full.grup })}>{t('menu.butlletins')}</a>
        </div>
      </form>
    {/if}
  {/if}
{/if}

<style>
  .grups { list-style: none; padding: 0; margin: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 10px; }
  .grups a { display: block; padding: 14px 16px; background: var(--superficie); border: 1px solid var(--linia); border-left: 4px solid var(--llauto); border-radius: var(--radi-petit); text-decoration: none; font-weight: 700; }
  .grups a:hover { background: var(--llauto-clar); }
  .periodes { display: flex; flex-wrap: wrap; gap: 6px; }
  .notes tbody tr { cursor: default; }
  .notes tbody tr:hover td { background: none; }
  .notes td { vertical-align: middle; padding: 8px 14px; }
  .alumne { font-weight: 700; }
  .col-nota { width: 9.5rem; }
  .nota { font-variant-numeric: tabular-nums; font-weight: 700; text-align: center; }
  textarea { min-height: 44px; }
  .ajuda { margin: 10px 0 0; font-size: .9375rem; }
  .botons { display: flex; gap: 12px; align-items: center; margin-top: 16px; flex-wrap: wrap; }
  .pendents { color: var(--avis-tinta); background: var(--avis-fons); padding: 4px 10px; border-radius: var(--radi-petit); font-weight: 700; }
  @media (max-width: 760px) {
    .notes thead { display: none; }
    .notes tr { display: grid; grid-template-columns: 1fr 7rem; gap: 6px 10px; padding: 10px 12px; border-bottom: 1px solid var(--linia); }
    .notes td { padding: 0; border: 0; }
    .notes td:last-child { grid-column: 1 / -1; }
  }
</style>
