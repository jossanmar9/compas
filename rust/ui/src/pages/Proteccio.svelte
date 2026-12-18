<script lang="ts">
  // Protecció de dades: anonimitzar les persones que fa anys que no tenen relació amb l'entitat.
  // L'exportació de les dades d'una persona es fa des de la seua fitxa.
  import { api, comError, type EstatRgpd } from '../lib/api';
  import { confirma } from '../lib/dialeg';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac } from '../lib/rutes.svelte';
  import { avisa } from '../lib/sessio.svelte';

  let e = $state<EstatRgpd | null>(null);
  let error = $state('');
  let anys = $state('');
  let triades = $state<Record<number, boolean>>({});
  let fent = $state(false);

  function carrega() {
    api.estatRgpd(null).then((x) => {
      e = x;
      anys = String(x.anys);
      triades = {};
      error = '';
    }).catch((x) => (error = comError(x).missatge));
  }
  $effect(() => carrega());

  const ids = $derived(Object.entries(triades).filter(([, v]) => v).map(([k]) => Number(k)));
  const totes = $derived(!!e && e.candidats.length > 0 && ids.length === e.candidats.length);

  async function desaAnys(ev: SubmitEvent) {
    ev.preventDefault();
    try {
      await api.desaAnysRgpd(Number(anys));
      avisa(t('desat'));
      carrega();
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function anonimitza() {
    if (!ids.length) return;
    if (!(await confirma(t('prot.confirma', ids.length)))) return;
    fent = true;
    try {
      const n = await api.anonimitza(ids);
      avisa(t('prot.fet', n));
      carrega();
    } catch (x) {
      error = comError(x).missatge;
    } finally {
      fent = false;
    }
  }
</script>

<p class="tornar"><a href={enllac('ajustos')}>{t('menu.ajustos')}</a></p>
<h1>{t('prot.titol')}</h1>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

<section class="superficie bloc explica">
  <h2>{t('prot.exporta_titol')}</h2>
  <p>{t('prot.exporta_text')}</p>
  <h2>{t('prot.anonim_titol')}</h2>
  <p>{t('prot.anonim_text')}</p>
  <ul>
    <li>{t('prot.anonim_lleva')}</li>
    <li>{t('prot.anonim_queda')}</li>
    <li>{t('prot.anonim_copia')}</li>
  </ul>
</section>

{#if e}
  <form class="superficie bloc anys" onsubmit={desaAnys}>
    <div class="camp">
      <label for="anys">{t('prot.anys')}</label>
      <input id="anys" type="number" min="1" max="50" step="1" required bind:value={anys} />
      <p class="ajuda">{t('prot.anys_ajuda')}</p>
    </div>
    <button class="secundari">{t('desa')}</button>
  </form>

  <section class="superficie bloc">
    <h2>{t('prot.candidats', e.anys)}</h2>
    {#if e.anonimitzades}<p class="suau">{t('prot.ja_anonimitzades', e.anonimitzades)}</p>{/if}
    {#if e.candidats.length}
      <table class="taula">
        <thead>
          <tr>
            <th class="marca">
              <input type="checkbox" aria-label={t('prot.totes')} checked={totes}
                onchange={(x) => (triades = Object.fromEntries(e!.candidats.map((c) => [c.id, x.currentTarget.checked])))} />
            </th>
            <th>{t('ent1.persones')}</th>
            <th>{t('prot.darrera')}</th>
          </tr>
        </thead>
        <tbody>
          {#each e.candidats as c}
            <tr>
              <td class="marca"><input type="checkbox" aria-label={c.nom} bind:checked={triades[c.id]} /></td>
              <td><a href={enllac('persona', { id: c.id })}>{c.nom}</a></td>
              <td>{c.darrera ? dataLlegible(c.darrera) : t('prot.sense_data')}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <div class="peu">
        <button class="perill" onclick={anonimitza} disabled={!ids.length || fent}>{t('prot.anonimitza', ids.length)}</button>
        <span class="suau">{t('prot.no_es_desfa')}</span>
      </div>
    {:else}
      <p class="buit">{t('prot.cap')}</p>
    {/if}
  </section>
{/if}

<style>
  .bloc { margin-bottom: 16px; max-width: 860px; }
  .bloc h2 { margin-top: 0; }
  .explica h2 + p { margin-bottom: 18px; }
  .explica li { margin-bottom: 6px; }
  .anys { display: flex; align-items: flex-end; gap: 16px; flex-wrap: wrap; }
  .anys .camp { margin: 0; }
  .anys input { width: 7em; }
  .marca { width: 2.5em; }
  .peu { display: flex; align-items: center; gap: 12px; margin-top: 12px; flex-wrap: wrap; }
</style>
