<script lang="ts">
  import { api, comError } from '../lib/api';
  import { carregaTextos, t, textos } from '../lib/i18n.svelte';
  import { app, avisa } from '../lib/sessio.svelte';
  import Camp from '../components/Camp.svelte';
  import { MIDES, triaContrast, triaMida, vista } from '../lib/vista.svelte';

  let actual = $state('');
  let nova = $state('');
  let nova2 = $state('');
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  let carpeta = $state('');
  api.carpetaDades().then((c) => (carpeta = c));

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    try {
      await api.canviaContrasenya(actual, nova, nova2);
      actual = nova = nova2 = '';
      avisa(t('app.contrasenya_canviada'));
    } catch (err) {
      error = comError(err);
    }
  }

  async function idioma(l: string) {
    app.estat = await api.triaIdioma(l);
    await carregaTextos(l);
  }

  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

<div class="cap-pagina"><h1>{t('app.perfil')}</h1></div>

<section class="superficie bloc">
  <h2>{t('app.idioma')}</h2>
  <div class="idiomes">
    {#each [['ca', 'Valencià'], ['es', 'Castellano']] as [l, nom]}
      <button class={textos.idioma === l ? '' : 'secundari'} aria-pressed={textos.idioma === l} onclick={() => idioma(l)}>{nom}</button>
    {/each}
  </div>
</section>

<section class="superficie bloc" id="vista">
  <h2>{t('vista.titol')}</h2>
  <p class="suau">{t('vista.intro')}</p>
  <fieldset>
    <legend>{t('vista.mida')}</legend>
    <div class="mides">
      {#each MIDES as m, i}
        <button class={vista.mida === m ? '' : 'secundari'} aria-pressed={vista.mida === m} onclick={() => triaMida(m)} style="font-size: {m}rem">{t('vista.mida_' + (i + 1))}</button>
      {/each}
    </div>
    <p class="suau drecera">{t('vista.drecera')}</p>
  </fieldset>
  <label class="check"><input type="checkbox" checked={vista.contrast} onchange={(e) => triaContrast(e.currentTarget.checked)} /> <span><b>{t('vista.contrast')}</b><br /><small>{t('vista.contrast_ajuda')}</small></span></label>
</section>

<section class="superficie bloc">
  <h2>{t('app.canvia_contrasenya')}</h2>
  {#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}
  <form onsubmit={envia} novalidate>
    <Camp id="actual" etiqueta={t('camp.contrasenya_actual')} error={err('actual')}>
      <input id="actual" type="password" bind:value={actual} autocomplete="current-password" />
    </Camp>
    <Camp id="contrasenya" etiqueta={t('app.contrasenya_nova')} error={err('contrasenya')} ajuda={t('err.contrasenya_curta', 8)}>
      <input id="contrasenya" type="password" bind:value={nova} autocomplete="new-password" />
    </Camp>
    <Camp id="contrasenya2" etiqueta={t('camp.contrasenya2')} error={err('contrasenya2')}>
      <input id="contrasenya2" type="password" bind:value={nova2} autocomplete="new-password" />
    </Camp>
    <button>{t('desa')}</button>
  </form>
</section>

{#if carpeta}<p class="suau">{t('app.dades_a', carpeta)}</p>{/if}

<style>
  .bloc { max-width: 560px; margin-bottom: 20px; }
  .idiomes { display: flex; gap: 10px; }
  legend { font-weight: 700; margin-bottom: 8px; }
  .mides { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; }
  .drecera { margin: 8px 0 0; font-size: .9375rem; }
  fieldset { margin-bottom: 16px; }
</style>
