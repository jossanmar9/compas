<script lang="ts">
  import { api, comError, type EstatCodi, type UsuariFila } from '../lib/api';
  import { confirma } from '../lib/dialeg';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import MostraCodi from '../components/MostraCodi.svelte';

  let usuaris = $state<UsuariFila[]>([]);
  let codi = $state<EstatCodi | null>(null);
  let codiNou = $state('');
  let error = $state('');

  async function carrega() {
    usuaris = await api.usuaris();
    codi = await api.estatCodi();
  }
  carrega();

  async function genera() {
    if (codi?.te_codi && !(await confirma(t('recup.confirma_nou')))) return;
    try {
      codiNou = await api.generaCodi();
    } catch (e) {
      error = comError(e).missatge;
    }
  }
</script>

{#if codiNou}
  <MostraCodi codi={codiNou} onfet={() => { codiNou = ''; carrega(); }} />
{:else}
  <div class="cap-pagina">
    <h1>{t('menu.usuaris')}</h1>
    <div class="accions"><a class="boto" href={enllac('usuari-form')}>{t('app.nou_usuari')}</a></div>
  </div>
  {#if error}<div class="avis error" role="alert">{error}</div>{/if}

  <table class="taula responsiva">
    <thead><tr><th>{t('camp.usuari')}</th><th>{t('camp.rol')}</th><th class="amaga-mobil">{t('camp.ultim_acces')}</th></tr></thead>
    <tbody>
      {#each usuaris as u}
        <tr onclick={() => vesA('usuari-form', { id: u.id })}>
          <td><a href={enllac('usuari-form', { id: u.id })}>{u.usuari}</a>{#if !u.actiu}<small class="inactiu">{t('app.inactiu').toLowerCase()}</small>{/if}</td>
          <td class="secundaria">{t('rol.' + u.rol)}</td>
          <td class="amaga-mobil num">{u.ultim_acces ? dataLlegible(u.ultim_acces) : t('app.mai')}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <p class="suau nota">{t('usuaris.nota')}</p>

  <section class="superficie codi" aria-labelledby="titol-recup">
    <h2 id="titol-recup">{t('recup.titol')}</h2>
    <p>{t('recup.explicacio')}</p>
    {#if codi}<p><strong>{codi.te_codi ? t('recup.estat_si', dataLlegible(codi.data)) : t('recup.estat_no')}</strong></p>{/if}
    <button class={codi?.te_codi ? 'secundari' : ''} onclick={genera}>{codi?.te_codi ? t('recup.genera_nou') : t('recup.genera')}</button>
  </section>
{/if}

<style>
  .inactiu { margin-left: 8px; color: var(--alerta); }
  .nota { margin-top: 12px; font-size: .9375rem; }
  .codi { max-width: 760px; margin-top: 28px; }
</style>
