<script lang="ts">
  // Accions pròpies d'algunes fitxes: cobrar o anul·lar un rebut, imprimir, obrir el resum d'una loteria…
  import { save } from '@tauri-apps/plugin-dialog';
  import { api, comError, type Fila } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { enllac } from '../lib/rutes.svelte';
  import { confirma } from '../lib/dialeg';
  import { avisa, pot } from '../lib/sessio.svelte';

  let { entitat, fila, recarrega }: { entitat: string; fila: Fila; recarrega: () => void } = $props();

  const id = $derived(Number(fila.id));
  const edita = $derived(pot('economia.edit'));
  let pagant = $state(false);
  let forma = $state('efectiu');
  let data = $state(new Date().toISOString().slice(0, 10));

  async function obri() {
    try {
      await api.obriDocument(id);
    } catch (x) {
      avisa(comError(x).missatge, 'error');
    }
  }
  async function baixa() {
    try {
      const nom = await api.baixaDocument(id, null);
      const desti = await save({ defaultPath: nom });
      if (!desti) return;
      await api.baixaDocument(id, desti);
      avisa(t('desat'));
    } catch (x) {
      avisa(comError(x).missatge, 'error');
    }
  }

  async function accio(a: string, pregunta?: string) {
    if (pregunta && !(await confirma(pregunta))) return;
    try {
      avisa(await api.accioRebut(id, a, a === 'pagat' ? forma : null, a === 'pagat' ? data : null));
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
  .pagament { flex-basis: 100%; order: 99; display: flex; flex-wrap: wrap; gap: 12px; align-items: end; padding: 14px; }
  .pagament label { display: grid; gap: 4px; font-weight: 700; }
</style>
