<script lang="ts">
  // Comunicats: les adreces de correu d'un grup, a punt per a copiar-les a la còpia oculta, i el registre del que s'ha enviat.
  // Compàs no envia res: només prepara les adreces.
  import { api, comError, type Destinataris } from '../lib/api';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../lib/rutes.svelte';
  import { avisa } from '../lib/sessio.svelte';

  let d = $state<Destinataris | null>(null);
  let error = $state('');
  let copiat = $state(false);
  let assumpte = $state('');
  let cos = $state('');
  let data = $state(new Date().toISOString().slice(0, 10));

  async function carrega(grup: string | null) {
    try {
      d = await api.destinataris(grup);
      copiat = false;
    } catch (x) {
      error = comError(x).missatge;
    }
  }
  $effect(() => {
    carrega(ruta.params.a ?? null);
  });

  const llista = $derived(d ? d.adreces.join('; ') : '');

  async function copia() {
    try {
      await navigator.clipboard.writeText(llista);
      copiat = true;
    } catch {
      (document.getElementById('adreces') as HTMLTextAreaElement | null)?.select();
    }
  }

  async function registra(e: SubmitEvent) {
    e.preventDefault();
    if (!d) return;
    try {
      await api.registraComunicat(d.grup, data, assumpte, cos || null);
      avisa(t('com.registrat'));
      assumpte = cos = '';
      carrega(d.grup);
    } catch (x) {
      error = comError(x).missatge;
    }
  }
</script>

<div class="cap-pagina"><h1>{t('menu.comunicats')}</h1></div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if d}
  <div class="camp a-qui">
    <label for="grup">{t('com.a_qui')}</label>
    <select id="grup" value={d.grup} onchange={(e) => vesA('comunicats', { a: e.currentTarget.value })}>
      {#each d.grups as [k, n]}<option value={k}>{n}</option>{/each}
    </select>
  </div>

  <div class="xifres">
    <div class="superficie"><strong>{d.adreces.length}</strong><span>{t('com.adreces')}</span></div>
    <div class="superficie"><strong>{d.sense.length}</strong><span>{t('com.sense_correu')}</span></div>
  </div>

  {#if d.adreces.length}
    <section class="superficie">
      <h2>{t('com.llista')}</h2>
      <p>{t('com.llista_ajuda')}</p>
      <textarea id="adreces" rows="4" readonly aria-label={t('a11y.adreces')}>{llista}</textarea>
      <div class="accions">
        <button onclick={copia}>{copiat ? t('com.copiat') : t('com.copia')}</button>
        {#if llista.length < 1800}
          <button class="secundari" onclick={() => api.obriCorreu(d!.adreces).catch((x) => (error = comError(x).missatge))}>{t('com.obri_correu')}</button>
        {/if}
      </div>
    </section>
  {/if}

  {#if d.sense.length}
    <details class="superficie">
      <summary>{t('com.sense_llista', d.sense.length)}</summary>
      <ul>{#each d.sense as [id, nom]}<li><a href={enllac('persona', { id })}>{nom}</a></li>{/each}</ul>
    </details>
  {/if}

  {#if d.adreces.length && d.pot_editar}
    <section class="superficie">
      <h2>{t('com.registra')}</h2>
      <p class="suau">{t('com.registra_ajuda')}</p>
      <form onsubmit={registra} class="registre">
        <div class="camp">
          <label for="assumpte">{t('camp.assumpte')} <span class="obl" aria-hidden="true">*</span></label>
          <input id="assumpte" bind:value={assumpte} required />
        </div>
        <div class="camp">
          <label for="data">{t('camp.data')}</label>
          <input id="data" type="date" bind:value={data} />
        </div>
        <div class="camp ample">
          <label for="cos">{t('camp.cos')}</label>
          <textarea id="cos" rows="4" bind:value={cos}></textarea>
        </div>
        <div class="accions"><button>{t('com.registra_boto')}</button></div>
      </form>
    </section>
  {/if}

  {#if d.historial.length}
    <section class="superficie">
      <div class="cap-fill">
        <h2>{t('com.historial')}</h2>
        <a class="boto secundari" href={enllac('llista', { e: 'comunicats' })}>{t('com.tots')}</a>
      </div>
      <ul class="historial">
        {#each d.historial as c}
          <li>
            <span class="data">{dataLlegible(String(c.data ?? ''))}</span>
            <a href={enllac('fila', { e: 'comunicats', id: Number(c.id) })}>{c.assumpte}</a> — {c.destinataris}
            <span class="etiqueta">{c.n_destinataris}</span>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
  <p class="suau">{t('com.nota')}</p>
{/if}

<style>
  section, details { margin-bottom: 18px; }
  h2 { margin: 0 0 10px; }
  .a-qui { display: grid; gap: 4px; max-width: 520px; margin-bottom: 18px; }
  .a-qui label { font-weight: 700; }
  .xifres { display: flex; gap: 14px; flex-wrap: wrap; margin-bottom: 18px; }
  .xifres div { display: grid; padding: 14px 18px; min-width: 160px; }
  .xifres strong { font-size: 1.75rem; }
  textarea#adreces { width: 100%; font-family: inherit; }
  .accions { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 10px; }
  .registre { display: grid; grid-template-columns: 2fr 1fr; gap: 12px 18px; }
  .registre .camp { display: grid; gap: 4px; }
  .registre label { font-weight: 700; }
  .registre .ample, .registre .accions { grid-column: 1 / -1; }
  .cap-fill { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-bottom: 10px; }
  .cap-fill h2 { margin: 0; }
  .historial { list-style: none; padding: 0; margin: 0; display: grid; gap: 6px; }
  .data { color: var(--suau); font-variant-numeric: tabular-nums; margin-right: 6px; }
  .etiqueta { border: 1px solid var(--linia-forta); border-radius: 999px; padding: 0 8px; font-size: .8125rem; }
  summary { cursor: pointer; font-weight: 700; }
  @media (max-width: 640px) { .registre { grid-template-columns: 1fr; } }
</style>
