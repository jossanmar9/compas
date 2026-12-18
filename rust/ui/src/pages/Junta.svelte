<script lang="ts">
  // Junta directiva: els càrrecs actuals, l'historial, el certificat de la composició, el mandat i el canvi de junta
  import { api, comError, type Junta } from '../lib/api';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { confirma } from '../lib/dialeg';
  import { avisa } from '../lib/sessio.svelte';

  let j = $state<Junta | null>(null);
  let error = $state('');
  let anys = $state<number | null>(null);
  let data = $state(new Date().toISOString().slice(0, 10));

  async function carrega() {
    try {
      j = await api.junta();
      anys = j.anys_mandat;
    } catch (x) {
      error = comError(x).missatge;
    }
  }
  carrega();

  async function desaMandat(e: SubmitEvent) {
    e.preventDefault();
    try {
      await api.desaMandatJunta(anys || null);
      avisa(t('desat'));
      carrega();
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function tanca(e: SubmitEvent) {
    e.preventDefault();
    if (!(await confirma(t('junta.confirma_tanca')))) return;
    try {
      avisa(await api.tancaJunta(data));
      carrega();
    } catch (x) {
      error = comError(x).missatge;
    }
  }
</script>

<div class="cap-pagina">
  <h1>{t('menu.junta')}</h1>
  {#if j?.pot_editar}
    <div class="accions">
      <a class="boto" href={enllac('fila-form', { e: 'carrecs' })}>{t('junta.afig')}</a>
      {#if j.vigents.length}<a class="boto secundari" href={enllac('imprimeix', { doc: 'junta' })}>{t('junta.certificat')}</a>{/if}
      <a class="boto secundari" href={enllac('llista', { e: 'reunions' })}>{t('ent.reunions')}</a>
    </div>
  {/if}
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if j}
  {#if j.renovacio}
    <div class="avis {j.renovacio.dies < 0 ? 'error' : j.renovacio.dies <= 120 ? 'pendent' : 'info'}">{j.renovacio.text} {t('junta.registre')}</div>
  {/if}

  <section class="superficie">
    <h2>{t('junta.actual')} <span class="compte">{j.vigents.length}</span></h2>
    {#if j.vigents.length}
      <table class="taula">
        <thead><tr><th>{t('camp.carrec')}</th><th>{t('camp.persona_id')}</th><th>{t('camp.data_inici')}</th><th>{t('camp.data_fi')}</th></tr></thead>
        <tbody>
          {#each j.vigents as c}
            <tr onclick={() => vesA('fila', { e: 'carrecs', id: c.id })}>
              <td><a href={enllac('fila', { e: 'carrecs', id: c.id })}>{c.carrec}</a></td>
              <td>{c.persona}</td>
              <td>{dataLlegible(c.data_inici ?? '')}</td>
              <td>{dataLlegible(c.data_fi ?? '')}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="suau">{t('junta.buida')}</p>
    {/if}
  </section>

  {#if j.historial.length}
    <section class="superficie">
      <h2>{t('junta.historial')}</h2>
      {#each j.historial as [periode, carrecs]}
        <h3>{periode}</h3>
        <ul>
          {#each carrecs as c}<li><a href={enllac('fila', { e: 'carrecs', id: c.id })}>{c.carrec}</a> — {c.persona}</li>{/each}
        </ul>
      {/each}
    </section>
  {/if}

  {#if j.pot_editar}
    <section class="superficie">
      <h2>{t('junta.gestio')}</h2>
      <div class="dos">
        <form onsubmit={desaMandat}>
          <h3>{t('junta.mandat')}</h3>
          <p class="suau">{t('junta.mandat_ajuda')}</p>
          <label for="anys">{t('junta.anys')}</label>
          <div class="en-linia"><input id="anys" type="number" min="1" max="20" bind:value={anys} /><button>{t('desa')}</button></div>
        </form>
        {#if j.vigents.length}
          <form onsubmit={tanca}>
            <h3>{t('junta.nova')}</h3>
            <p class="suau">{t('junta.nova_ajuda')}</p>
            <label for="data-fi">{t('junta.data_fi')}</label>
            <div class="en-linia"><input id="data-fi" type="date" bind:value={data} required /><button class="secundari">{t('junta.tanca')}</button></div>
          </form>
        {/if}
      </div>
    </section>
  {/if}
{/if}

<style>
  section { margin-bottom: 18px; }
  h2 { margin: 0 0 12px; }
  h3 { margin: 14px 0 6px; font-size: 1rem; }
  .compte { font-size: .875rem; color: var(--suau); font-weight: 400; margin-left: 6px; }
  .dos { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 24px; }
  .dos form { display: grid; gap: 6px; align-content: start; }
  .dos label { font-weight: 700; }
  .en-linia { display: flex; gap: 10px; flex-wrap: wrap; }
  .en-linia input { max-width: 180px; }
  .accions { display: flex; flex-wrap: wrap; gap: 10px; }
</style>
