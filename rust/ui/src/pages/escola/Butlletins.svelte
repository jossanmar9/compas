<script lang="ts">
  import { imprimeix } from '../../lib/fitxers';
  // Butlletins de qualificacions: es trien el curs, l'avaluació i de qui, es veuen i s'imprimeixen (o es guarden en PDF)
  import { api, comError, type Butlletins, type OpcionsButlleti } from '../../lib/api';
  import { dataLlegible, t, tn } from '../../lib/i18n.svelte';
  import { enllac, ruta } from '../../lib/rutes.svelte';
  import { pot } from '../../lib/sessio.svelte';

  let cursos = $state<[number, string][]>([]);
  let curs = $state<number | null>(null);
  let op = $state<OpcionsButlleti | null>(null);
  let periode = $state<number | null>(null);
  let ambit = $state(ruta.params.alumne ? 'alumne' : ruta.params.grup ? 'grup' : 'tots');
  let grup = $state<number | null>(ruta.params.grup ? Number(ruta.params.grup) : null);
  let alumne = $state<number | null>(ruta.params.alumne ? Number(ruta.params.alumne) : null);
  let peu = $state('');
  let fets = $state<Butlletins | null>(null);
  let logo = $state<string | null>(null);
  let error = $state('');

  Promise.all([api.opcionsRef('cursos'), api.cursActual(), api.logo().catch(() => null)]).then(([c, actual, l]) => {
    cursos = c;
    logo = l;
    curs = ruta.params.curs ? Number(ruta.params.curs) : actual;
  });

  $effect(() => {
    if (!curs) return;
    fets = null;
    api.opcionsButlleti(curs).then((r) => {
      op = r;
      peu = r.peu;
      periode = r.periodes[r.periodes.length - 1]?.id ?? null;
    });
  });

  async function prepara(e: SubmitEvent) {
    e.preventDefault();
    if (!curs) return;
    error = '';
    try {
      fets = await api.butlletins({ curs, periode, ambit, grup, alumne, peu });
      setTimeout(() => document.getElementById('vista')?.focus(), 50);
    } catch (x) {
      error = comError(x).missatge;
    }
  }
</script>

<div class="no-imprimeix">
  <div class="cap-pagina"><h1>{t('menu.butlletins')}</h1></div>
  {#if error}<div class="avis error" role="alert">{error}</div>{/if}

  {#if !cursos.length}
    <p class="buit">{t('inici.sense_curs')}</p>
  {:else}
    <div class="barra-filtres">
      <select aria-label={t('camp.curs_id')} value={curs ? String(curs) : ''} onchange={(e) => (curs = Number(e.currentTarget.value))}>
        {#each cursos as [k, v]}<option value={String(k)}>{v}</option>{/each}
      </select>
    </div>
    {#if op && !op.alumnes.length}
      <p class="buit">{t('butlleti.sense_alumnes')}</p>
    {:else if op}
      <form class="superficie" onsubmit={prepara}>
        {#if op.periodes.length}
          <div class="camp">
            <label for="periode">{t('butlleti.periode')}</label>
            <select id="periode" bind:value={periode}>
              {#each op.periodes as p}<option value={p.id}>{p.nom}</option>{/each}
            </select>
            <span class="ajuda">{t('butlleti.periode_ajuda')}</span>
          </div>
        {:else}
          <div class="avis pendent"><p>{t('notes.sense_periodes')}</p></div>
        {/if}
        <fieldset class="camp">
          <legend>{t('butlleti.qui')}</legend>
          <div class="opcions">
            <label class="check"><input type="radio" bind:group={ambit} value="tots" /> {t('butlleti.tots', op.alumnes.length)}</label>
            <label class="check"><input type="radio" bind:group={ambit} value="grup" /> {t('butlleti.un_grup')}</label>
            <label class="check"><input type="radio" bind:group={ambit} value="alumne" /> {t('butlleti.un_alumne')}</label>
          </div>
        </fieldset>
        {#if ambit === 'grup'}
          <div class="camp">
            <label for="grup">{t('camp.grup_id')}</label>
            <select id="grup" bind:value={grup}>{#each op.grups as g}<option value={g.id}>{g.nom}</option>{/each}</select>
          </div>
        {:else if ambit === 'alumne'}
          <div class="camp">
            <label for="alumne">{t('camp.alumne_id')}</label>
            <select id="alumne" bind:value={alumne}>{#each op.alumnes as a}<option value={a.id}>{a.nom}</option>{/each}</select>
          </div>
        {/if}
        <div class="camp">
          <label for="peu">{t('butlleti.text_peu')}</label>
          <textarea id="peu" rows="2" bind:value={peu} placeholder={t('butlleti.text_peu_ajuda')}></textarea>
        </div>
        <button>{t('butlleti.prepara')}</button>
        {#if !logo && pot('config.manage')}
          <p class="suau nota">{t('butlleti.sense_logo')} <a href={enllac('configuracio')}>{t('menu.configuracio')}</a>.</p>
        {/if}
      </form>
    {/if}
  {/if}
</div>

{#if fets}
  <div class="barra-impressio no-imprimeix" id="vista" tabindex="-1">
    <strong>{tn('butlleti.n_butlletins', fets.butlletins.length)}</strong>
    <button onclick={imprimeix} disabled={!fets.butlletins.length}>{t('butlleti.imprimeix')}</button>
    <small>{t('butlleti.consell_pdf')}</small>
  </div>
  {#if !fets.butlletins.length}<p class="buit no-imprimeix">{t('butlleti.sense_alumnes')}</p>{/if}
  <div class="impressio">
    {#each fets.butlletins as b}
      <article class="full">
        <header class="capcalera">
          {#if logo}<img src={logo} alt="" />{/if}
          <div>
            <h2>{fets.entitat}</h2>
            {#if fets.dades_entitat.length}<p>{fets.dades_entitat.join(', ')}</p>{/if}
          </div>
        </header>
        <h3 class="titol">{t('butlleti.titol')}</h3>
        <p class="curs">{t('camp.curs_id')} {fets.curs}{#if fets.periode}, {fets.periode}{/if}</p>
        <dl class="alumne">
          <div><dt>{t('ent1.alumnes')}</dt><dd><strong>{b.nom}</strong></dd></div>
          {#if b.data_naixement}<div><dt>{t('camp.data_naixement')}</dt><dd>{dataLlegible(b.data_naixement)}</dd></div>{/if}
          {#if b.nia}<div><dt>{t('camp.nia')}</dt><dd>{b.nia}</dd></div>{/if}
        </dl>
        <table class="qualificacions">
          <thead>
            <tr><th>{t('camp.assignatura_id')}</th><th>{t('camp.professor_id')}</th>{#each fets.periodes as p, i}<th class={['n', { actual: i === fets.actual }]}>{p}</th>{/each}</tr>
          </thead>
          <tbody>
            {#each b.files as f}
              <tr>
                <td>{f.assignatura} <small>{f.grup}</small></td>
                <td>{f.professor ?? ''}</td>
                {#each f.notes as n, i}<td class={['n', { actual: i === fets.actual }]}>{n ?? ''}</td>{/each}
              </tr>
            {:else}
              <tr><td colspan={fets.periodes.length + 2}>{t('butlleti.sense_grups')}</td></tr>
            {/each}
          </tbody>
        </table>
        {#if b.observacions.length}
          <h4>{t('notes.observacions')}</h4>
          <dl class="obs">
            {#each b.observacions as [a, o]}<dt>{a}</dt><dd>{o}</dd>{/each}
          </dl>
        {/if}
        {#if fets.peu}<p class="peu-text">{fets.peu}</p>{/if}
        <footer>
          <p>{t('butlleti.data', dataLlegible(fets.avui))}</p>
          <div class="signatures"><div>{t('butlleti.signa_direccio')}</div><div>{t('butlleti.signa_familia')}</div></div>
        </footer>
      </article>
    {/each}
  </div>
{/if}

<style>
  form { max-width: 760px; }
  .opcions { display: flex; flex-wrap: wrap; gap: 10px 24px; }
  .nota { margin: 14px 0 0; font-size: .9375rem; }
  .barra-impressio { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; margin: 28px 0 16px; padding: 14px 16px; border-radius: var(--radi); background: var(--nit); color: #fff; outline: none; }
  .barra-impressio small { color: #c9d4e4; flex-basis: 100%; }
  .barra-impressio button { background: var(--focus); border-color: var(--focus); color: #1b1203; }

  /* El full: sempre en blanc i negre de paper, també amb el tema fosc */
  .impressio { display: grid; gap: 24px; }
  .full { background: #fff; color: #111; width: min(100%, 210mm); min-height: 270mm; padding: 16mm 15mm; box-shadow: 0 1px 4px #0003; display: flex; flex-direction: column; font-size: 11pt; }
  .capcalera { display: flex; gap: 14px; align-items: center; border-bottom: 2px solid #0e2340; padding-bottom: 10px; }
  .capcalera img { max-height: 22mm; max-width: 40mm; object-fit: contain; }
  .capcalera h2 { margin: 0; font-size: 15pt; }
  .capcalera p { margin: 2px 0 0; font-size: 9pt; color: #444; }
  .titol { text-align: center; font-size: 14pt; margin: 18px 0 2px; }
  .curs { text-align: center; margin: 0 auto 14px; color: #333; }
  .alumne { display: flex; flex-wrap: wrap; gap: 6px 26px; margin: 0 0 14px; padding: 8px 10px; border: 1px solid #bbb; }
  .alumne div { display: flex; gap: 6px; }
  .alumne dt { color: #555; }
  .alumne dd { margin: 0; }
  .qualificacions { width: 100%; border-collapse: collapse; }
  .qualificacions th, .qualificacions td { border: 1px solid #999; padding: 5px 7px; text-align: left; }
  .qualificacions th { background: #eef1f5; font-size: 9.5pt; }
  .qualificacions small { color: #555; }
  .n { text-align: center !important; width: 18mm; }
  .actual { font-weight: 700; background: #f6e7c8; }
  th.actual { background: #ecd7aa; }
  h4 { margin: 16px 0 6px; font-size: 11pt; }
  .obs { margin: 0; }
  .obs dt { font-weight: 700; }
  .obs dd { margin: 0 0 6px; white-space: pre-line; }
  .peu-text { margin: 14px 0 0; white-space: pre-line; max-width: none; }
  footer { margin-top: auto; padding-top: 18px; }
  .signatures { display: grid; grid-template-columns: 1fr 1fr; gap: 30px; margin-top: 10px; }
  .signatures div { border-top: 1px solid #333; padding-top: 4px; margin-top: 24mm; font-size: 9.5pt; }

  @media print {
    .impressio { display: block; }
    .full { box-shadow: none; width: auto; min-height: 0; height: 100vh; padding: 0; page-break-after: always; break-after: page; }
    .full:last-child { page-break-after: auto; break-after: auto; }
  }
</style>
