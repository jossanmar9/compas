<script lang="ts">
  // Passar de curs: crea el curs nou a partir de l'anterior, copiant-ne el que es trie (les notes, mai)
  import { api, comError, type DadesPas, type PreparaPas } from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import { enllac, vesA } from '../../lib/rutes.svelte';
  import { avisa } from '../../lib/sessio.svelte';
  import Camp from '../../components/Camp.svelte';

  let { curs }: { curs: number } = $props();
  let prep = $state<PreparaPas | null>(null);
  let d = $state<DadesPas>({ nom: '', data_inici: null, data_fi: null, periodes: true, grups: true, professors: true, horaris: true, matricules: false, actual: true, tanca: false });
  let error = $state<{ camp: string | null; missatge: string } | null>(null);

  $effect(() => {
    api.preparaPasCurs(curs).then((r) => {
      prep = r;
      d.nom = r.nom;
      d.data_inici = r.data_inici;
      d.data_fi = r.data_fi;
    }).catch((x) => (error = comError(x)));
  });
  // Sense grups no hi ha ni professorat ni horari per copiar
  $effect(() => {
    if (!d.grups) { d.professors = false; d.horaris = false; }
  });

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    try {
      const r = await api.passaCurs(curs, $state.snapshot(d));
      avisa(r.missatge);
      vesA('fila', { e: 'cursos', id: r.curs_id });
    } catch (x) {
      error = comError(x);
    }
  }
  const err = (c: string) => (error?.camp === c ? error.missatge : '');
</script>

{#if prep}
  <div class="cap-pagina">
    <div>
      <p class="tornar"><a href={enllac('fila', { e: 'cursos', id: curs })}>{prep.curs}</a></p>
      <h1>{t('passa.titol')}</h1>
    </div>
  </div>
  {#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}
  <p>{t('passa.intro', prep.curs)}</p>
  <form class="superficie" onsubmit={envia} novalidate>
    <div class="fila-camps">
      <Camp id="nom" etiqueta={t('passa.nom_nou')} obligatori error={err('nom')}><input id="nom" bind:value={d.nom} aria-invalid={!!err('nom')} /></Camp>
      <Camp id="inici" etiqueta={t('camp.data_inici')}><input id="inici" type="date" bind:value={d.data_inici} /></Camp>
      <Camp id="fi" etiqueta={t('camp.data_fi')} error={err('data_fi')}><input id="fi" type="date" bind:value={d.data_fi} /></Camp>
    </div>
    <fieldset class="camp">
      <legend>{t('passa.que_copia')}</legend>
      <div class="opcions">
        <label class="check"><input type="checkbox" bind:checked={d.periodes} /> <span>{t('passa.periodes')} <span class="compte">{prep.periodes}</span></span></label>
        <label class="check"><input type="checkbox" bind:checked={d.grups} /> <span>{t('passa.grups')} <span class="compte">{prep.grups}</span></span></label>
        <label class="check sub"><input type="checkbox" bind:checked={d.professors} disabled={!d.grups} /> <span>{t('passa.professors')}</span></label>
        <label class="check sub"><input type="checkbox" bind:checked={d.horaris} disabled={!d.grups} /> <span>{t('passa.horaris')} <span class="compte">{prep.horaris}</span></span></label>
        <label class="check"><input type="checkbox" bind:checked={d.matricules} /> <span>{t('passa.matricules')} <span class="compte">{prep.matricules}</span></span></label>
      </div>
      <span class="ajuda">{t('passa.matricules_ajuda')}</span>
    </fieldset>
    <fieldset class="camp">
      <legend>{t('passa.despres')}</legend>
      <div class="opcions">
        <label class="check"><input type="checkbox" bind:checked={d.actual} /> {t('passa.actual')}</label>
        <label class="check"><input type="checkbox" bind:checked={d.tanca} /> {t('passa.tanca', prep.curs)}</label>
      </div>
    </fieldset>
    <div class="botons">
      <button>{t('passa.crea')}</button>
      <a class="boto secundari" href={enllac('fila', { e: 'cursos', id: curs })}>{t('cancel·la')}</a>
    </div>
  </form>
  <p class="suau nota">{t('passa.nota')}</p>
{:else if error}
  <div class="avis error" role="alert">{error.missatge}</div>
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  form { max-width: 820px; }
  .opcions { display: grid; gap: 10px; margin-top: 4px; }
  .sub { margin-left: 32px; }
  .compte { display: inline-block; min-width: 1.8em; text-align: center; font-size: .875rem; font-weight: 700; border-radius: 999px; background: var(--paper); border: 1px solid var(--linia-forta); padding: 0 6px; margin-left: 4px; }
  .ajuda { font-size: .875rem; color: var(--suau); }
  .botons { display: flex; gap: 12px; flex-wrap: wrap; margin-top: 8px; }
  .nota { margin-top: 16px; }
</style>
