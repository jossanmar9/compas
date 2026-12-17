<script lang="ts">
  // «He oblidat la contrasenya»: amb el codi de recuperació o amb el fitxer «recupera-acces»
  import { api, comError } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import Camp from '../components/Camp.svelte';
  import MostraCodi from '../components/MostraCodi.svelte';

  let { ontorna, onfet }: { ontorna: () => void; onfet: () => void } = $props();
  let d = $state({ usuari: '', codi: '', contrasenya: '', contrasenya2: '' });
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  let fitxer = $state(false);
  let carpeta = $state('');
  let codiNou = $state('');
  let senseCodi = $state(false);

  api.fitxerRecuperacio().then((f) => (fitxer = f));
  api.carpetaDades().then((c) => (carpeta = c));

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    try {
      codiNou = await api.recuperaAcces({ usuari: d.usuari, codi: fitxer ? null : d.codi, contrasenya: d.contrasenya, contrasenya2: d.contrasenya2 });
    } catch (err) {
      error = comError(err);
    }
  }

  async function comprova() {
    fitxer = await api.fitxerRecuperacio();
  }

  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

<main class="recupera">
  {#if codiNou}
    <MostraCodi codi={codiNou} onfet={onfet} />
  {:else}
    <h1>{t('app.oblit')}</h1>
    <p>{t('recup.nomes_admin')}</p>
    {#if fitxer}<div class="avis ok">{t('app.recup_fitxer_trobat')}</div>{:else}<p>{t('recup.amb_codi')}</p>{/if}
    {#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}
    <form onsubmit={envia} novalidate>
      <Camp id="usuari" etiqueta={t('recup.usuari_admin')}>
        <input id="usuari" bind:value={d.usuari} autocapitalize="none" spellcheck="false" autocomplete="username" />
      </Camp>
      {#if !fitxer}
        <Camp id="codi" etiqueta={t('recup.codi')}>
          <input id="codi" bind:value={d.codi} autocapitalize="characters" spellcheck="false" autocomplete="off" placeholder="XXXX-XXXX-XXXX-XXXX" class="codi" />
        </Camp>
      {/if}
      <Camp id="contrasenya" etiqueta={t('camp.contrasenya_nova')} error={err('contrasenya')} ajuda={t('err.contrasenya_curta', 8)}>
        <input id="contrasenya" type="password" bind:value={d.contrasenya} autocomplete="new-password" aria-invalid={!!err('contrasenya')} />
      </Camp>
      <Camp id="contrasenya2" etiqueta={t('camp.contrasenya2')} error={err('contrasenya2')}>
        <input id="contrasenya2" type="password" bind:value={d.contrasenya2} autocomplete="new-password" aria-invalid={!!err('contrasenya2')} />
      </Camp>
      <div class="fila">
        <button>{t('recup.canvia')}</button>
        <button type="button" class="secundari" onclick={ontorna}>{t('app.torna_entrada')}</button>
      </div>
    </form>
    {#if !fitxer}
      <details bind:open={senseCodi}>
        <summary>{t('app.recup_fitxer')}</summary>
        <p>{t('app.recup_fitxer_text', carpeta)}</p>
        <button type="button" class="secundari" onclick={comprova}>{t('app.comprova')}</button>
      </details>
    {/if}
  {/if}
</main>

<style>
  .recupera { max-width: 520px; margin: 8vh auto; padding: 0 20px 48px; }
  .codi { font-variant-numeric: tabular-nums; letter-spacing: .06em; text-transform: uppercase; }
  .fila { display: flex; gap: 12px; flex-wrap: wrap; margin-top: 6px; }
  details { margin-top: 32px; border-top: 1px solid var(--linia); padding-top: 16px; }
  summary { cursor: pointer; font-weight: 700; }
  details p { overflow-wrap: anywhere; }
</style>
