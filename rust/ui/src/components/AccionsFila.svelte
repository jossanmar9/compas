<script lang="ts">
  // Accions pròpies d'algunes fitxes: cobrar o anul·lar un rebut, imprimir, obrir el resum d'una loteria…
  import { desaFitxer, mobil } from '../lib/fitxers';
  import { api, comError, type Fila } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { enllac } from '../lib/rutes.svelte';
  import { confirma } from '../lib/dialeg';
  import { avisa, avisaDesfer, pot } from '../lib/sessio.svelte';
  import { descarrega } from '../lib/descarrega';
  import { vesA } from '../lib/rutes.svelte';

  let { entitat, fila, recarrega }: { entitat: string; fila: Fila; recarrega: () => void } = $props();

  const id = $derived(Number(fila.id));
  const edita = $derived(pot('economia.edit'));
  let pagant = $state(false);
  let forma = $state('efectiu');
  let data = $state(new Date().toISOString().slice(0, 10));

  async function obri() {
    try {
      // En el mòbil no es pot obrir amb un altre programa: es desa on vulga la persona
      if (mobil()) return await baixa();
      await api.obriDocument(id);
    } catch (x) {
      avisa(comError(x).missatge, 'error');
    }
  }
  async function baixa() {
    try {
      const nom = await api.baixaDocument(id, null);
      if (await desaFitxer(nom, (d) => api.baixaDocument(id, d))) avisa(t('desat'));
    } catch (x) {
      avisa(comError(x).missatge, 'error');
    }
  }

  // Acords d'una reunió, per al certificat d'un acord
  const acords = $derived(
    entitat === 'reunions'
      ? String(fila.acords ?? '').split(/\r?\n/).map((l) => l.replace(/^\s*(\d+[.)-]|[-•*])\s*/, '').trim()).filter(Boolean)
      : [],
  );
  let acord = $state(1);

  async function duplica() {
    try {
      const nou = await api.duplicaSubvencio(id);
      avisa(t('subv.duplicada'));
      vesA('fila-form', { e: 'subvencions', id: nou });
    } catch (x) {
      avisa(comError(x).missatge, 'error');
    }
  }

  async function accio(a: string, pregunta?: string) {
    if (pregunta && !(await confirma(pregunta))) return;
    try {
      avisaDesfer(await api.accioRebut(id, a, a === 'pagat' ? forma : null, a === 'pagat' ? data : null));
      pagant = false;
      recarrega();
    } catch (x) {
      avisa(comError(x).missatge, 'error');
    }
  }
</script>

{#if entitat === 'rebuts'}
  {#if edita && (fila.estat === 'per_cobrar' || fila.estat === 'retornat')}
    <button onclick={() => (pagant = !pagant)} aria-expanded={pagant}>{t('rebut.marca_pagat')}</button>
    <button class="secundari" onclick={() => accio('anulla', t('rebut.confirma_anulla'))}>{t('rebut.anulla')}</button>
  {/if}
  {#if edita && fila.estat === 'pagat' && fila.remesa_id}
    <button class="secundari" onclick={() => accio('retornat', t('rebut.confirma_retornat'))}>{t('rebut.retornat')}</button>
  {/if}
  {#if edita && (fila.estat === 'pagat' || fila.estat === 'anullat')}
    <button class="secundari" onclick={() => accio('desfes', t('rebut.confirma_desfes'))}>{t('rebut.desfes_pagament')}</button>
  {/if}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'rebut', id })}>{t('rebut.imprimeix')}</a>
{:else if entitat === 'mandats'}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'mandat', id })}>{t('mandat.full')}</a>
{:else if entitat === 'loteries'}
  <a class="boto" href={enllac('loteria', { id })}>{t('loteria.resum')}</a>
{:else if entitat === 'loteria_entregues' && fila.des_de}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'participacions', entrega: id })}>{t('loteria.imprimeix')}</a>
{:else if entitat === 'documents' && fila.fitxer_nom}
  <button onclick={obri}>{t('doc.obri')}</button>
  <button class="secundari" onclick={baixa}>{t('doc.baixa')}</button>
{:else if entitat === 'remeses'}
  <a class="boto" href={enllac('remesa', { id })}>{t('remesa.obri')}</a>
{:else if entitat === 'membres' || entitat === 'matricules' || entitat === 'carrecs_festa'}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'certificat', tipus: entitat === 'membres' ? 'membre' : entitat === 'matricules' ? 'matricula' : 'carrec_festa', id })}>{t('cert.boto')}</a>
{:else if entitat === 'cessions'}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'cessio', id })}>{t('cessio.boto')}</a>
{:else if entitat === 'reunions'}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'reunio', tipus: 'convocatoria', id })}>{t('reunio.convocatoria')}</a>
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'reunio', tipus: 'acta', id })}>{t('reunio.acta')}</a>
  {#if acords.length}
    <span class="en-linia">
      <select bind:value={acord} aria-label={t('camp.acords')}>
        {#each acords as a, i}<option value={i + 1}>{i + 1}. {a.length > 60 ? a.slice(0, 59) + '…' : a}</option>{/each}
      </select>
      <a class="boto secundari" href={enllac('imprimeix', { doc: 'reunio', tipus: 'certificat', id, acord })}>{t('reunio.certificat')}</a>
    </span>
  {/if}
{:else if entitat === 'subvencions'}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'subvencio', id })}>{t('subv.relacio')}</a>
  <button class="secundari" onclick={() => descarrega((d) => api.csvSubvencio(id, d))}>{t('subv.relacio_csv')}</button>
  {#if edita}
    <button class="secundari" title={t('subv.duplica_ajuda')} onclick={duplica}>{t('subv.duplica', (Number(fila.exercici) || new Date().getFullYear()) + 1)}</button>
  {/if}
{:else if entitat === 'activitats'}
  <a class="boto secundari" href={enllac('imprimeix', { doc: 'activitat', id })}>{t('act.llista_inscrits')}</a>
  {#if edita}<a class="boto secundari" href={enllac('genera-rebuts', { tipus: 'activitat', activitat: id })}>{t('act.crea_rebuts')}</a>{/if}
{:else if entitat === 'agrupacions' && pot('dades.exporta')}
  <button class="secundari" onclick={() => descarrega((d) => api.assistencia(id, d))}>{t('assist.boto')}</button>
{/if}

{#if pagant}
  <form class="pagament superficie" onsubmit={(e) => { e.preventDefault(); accio('pagat'); }}>
    <label>{t('camp.forma_pagament')}
      <select bind:value={forma}>
        {#each ['efectiu', 'transferencia', 'domiciliacio'] as f}<option value={f}>{t('opt.' + f)}</option>{/each}
      </select>
    </label>
    <label>{t('camp.data_pagament')} <input type="date" bind:value={data} /></label>
    <button>{t('desa')}</button>
  </form>
{/if}

<style>
  .en-linia { display: inline-flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .en-linia select { max-width: 320px; }
  .pagament { flex-basis: 100%; order: 99; display: flex; flex-wrap: wrap; gap: 12px; align-items: end; padding: 14px; }
  .pagament label { display: grid; gap: 4px; font-weight: 700; }
</style>
