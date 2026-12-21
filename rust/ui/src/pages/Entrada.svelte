<script lang="ts">
  import { api, comError } from '../lib/api';
  import { carregaTextos, t, textos } from '../lib/i18n.svelte';
  import { app } from '../lib/sessio.svelte';
  import Camp from '../components/Camp.svelte';

  let { onfet, onoblit }: { onfet: () => void; onoblit: () => void } = $props();
  let usuari = $state('');
  let contrasenya = $state('');
  let error = $state('');
  let enviant = $state(false);

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    enviant = true;
    error = '';
    try {
      await api.entra(usuari, contrasenya);
      onfet();
    } catch (err) {
      error = comError(err).missatge;
      contrasenya = '';
    }
    enviant = false;
  }

  async function idioma(l: string) {
    app.estat = await api.triaIdioma(l);
    await carregaTextos(l);
  }
</script>

<main class="entrada">
  <p class="entitat">{app.estat?.entitat}</p>
  <h1>{t('app.entra_titol')}</h1>
  {#if error}<div class="avis error" role="alert">{error}</div>{/if}
  {#if app.estat?.exemple}<div class="avis pendent" role="note">{t('exemple.avis')}</div>{/if}
  <form onsubmit={envia}>
    <Camp id="usuari" etiqueta={t('camp.usuari')}>
      <!-- svelte-ignore a11y_autofocus -->
      <input id="usuari" bind:value={usuari} autocapitalize="none" spellcheck="false" autocomplete="username" required autofocus />
    </Camp>
    <Camp id="contrasenya" etiqueta={t('camp.contrasenya')}>
      <input id="contrasenya" type="password" bind:value={contrasenya} autocomplete="current-password" required />
    </Camp>
    <button disabled={enviant}>{t('entra')}</button>
  </form>
  <p class="suau oblit">{t('entrada.oblit')} <button class="enllac" onclick={onoblit}>{t('app.oblit')}</button></p>
  <p class="idiomes">
    {#each [['ca', 'Valencià'], ['es', 'Castellano']] as [l, nom]}
      {#if textos.idioma === l}<strong>{nom}</strong>{:else}<button class="enllac" onclick={() => idioma(l)}>{nom}</button>{/if}
    {/each}
  </p>
</main>

<style>
  .entrada { max-width: 420px; margin: 12vh auto; padding: 0 20px; }
  .entitat { color: var(--suau); font-weight: 700; margin-bottom: 4px; }
  form button { width: 100%; margin-top: 6px; }
  .oblit { margin-top: 20px; font-size: .9375rem; }
  .idiomes { display: flex; gap: 16px; }
</style>
