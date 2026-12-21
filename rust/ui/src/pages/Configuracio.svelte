<script lang="ts">
  // Primera vegada: crear l'entitat i l'administrador/a, o obrir les dades d'un altre equip
  import { triaFitxer } from '../lib/fitxers';
  import { api, comError, type OpcioTipus } from '../lib/api';
  import { carregaTextos, t, textos } from '../lib/i18n.svelte';
  import Camp from '../components/Camp.svelte';

  let { onfet }: { onfet: () => void } = $props();

  let tipus = $state<OpcioTipus[]>([]);
  let d = $state({ entitat: '', tipus_entitat: 'societat_musical', idioma: textos.idioma || 'ca', usuari: 'admin', contrasenya: '', contrasenya2: '', accepta_avis: false });
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  let codi = $state('');
  let enviant = $state(false);
  let veure = $state(false);

  async function carregaTipus() {
    tipus = await api.tipusEntitat();
  }
  carregaTipus();

  async function canviaIdioma() {
    await api.triaIdioma(d.idioma);
    await carregaTextos(d.idioma);
    await carregaTipus();
  }

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    enviant = true;
    error = null;
    try {
      codi = await api.configura($state.snapshot(d));
    } catch (err) {
      error = comError(err);
    }
    enviant = false;
  }

  // Les dades de la versió anterior (2.x) en este mateix ordinador, si n'hi ha
  let anteriors = $state<string | null>(null);
  api.dadesAnteriors().then((x) => (anteriors = x)).catch(() => {});

  async function portaAnteriors() {
    if (!anteriors) return;
    error = null;
    enviant = true;
    try {
      await api.importaDades(anteriors);
      onfet();
    } catch (err) {
      error = comError(err);
    }
    enviant = false;
  }

  async function obriCopia() {
    error = null;
    try {
      const fitxer = await triaFitxer([{ name: 'Compàs', extensions: ['db'] }]);
      if (!fitxer) return;
      await api.importaDades(fitxer);
      onfet();
    } catch (err) {
      error = comError(err);
    }
  }

  // «Prova-ho amb dades d'exemple»: una entitat inventada de cada un d'estos tipus
  const TIPUS_EXEMPLE = ['societat_musical', 'club_esportiu', 'falla'];
  async function provaExemple(tp: string) {
    error = null;
    enviant = true;
    try {
      await api.carregaExemple(tp);
      onfet();
    } catch (err) {
      error = comError(err);
    }
    enviant = false;
  }

  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

<main class="configuracio">
  {#if codi}
    <h1>{t('app.codi_titol')}</h1>
    <p>{t('app.codi_text')}</p>
    <p class="codi" aria-label={codi.split('').join(' ')}>{codi}</p>
    <button onclick={onfet}>{t('app.codi_fet')}</button>
  {:else}
    <div class="idioma">
      <label for="idioma">{t('app.idioma')}</label>
      <select id="idioma" bind:value={d.idioma} onchange={canviaIdioma}>
        <option value="ca">Valencià</option>
        <option value="es">Castellano</option>
      </select>
    </div>
    <h1>{t('app.benvinguda')}</h1>
    <p class="entradeta">{t('app.benvinguda_text')}</p>

    {#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}

    {#if anteriors}
      <section class="anteriors" aria-labelledby="titol-anteriors">
        <h2 id="titol-anteriors">{t('app.anteriors_titol')}</h2>
        <p>{t('app.anteriors_text')}</p>
        <p class="cami"><code>{anteriors}</code></p>
        <button onclick={portaAnteriors} disabled={enviant}>{t('app.anteriors_boto')}</button>
        <p class="suau">{t('app.anteriors_nova')}</p>
      </section>
    {/if}

    <section class="exemple" aria-labelledby="titol-exemple">
      <h2 id="titol-exemple">{t('exemple.titol')}</h2>
      <p>{t('exemple.text')}</p>
      <div class="botons-exemple">
        {#each tipus.filter((tp) => TIPUS_EXEMPLE.includes(tp.clau)) as tp}
          <button class="secundari" onclick={() => provaExemple(tp.clau)} disabled={enviant}>{tp.nom}</button>
        {/each}
      </div>
    </section>

    <h2 class="comenca">{t('exemple.de_veritat')}</h2>
    <form onsubmit={envia} novalidate>
      <Camp id="entitat" etiqueta={t('camp.societat_nom')} error={err('entitat')} obligatori>
        <input id="entitat" bind:value={d.entitat} placeholder={t('setup.exemple_nom')} autocomplete="organization" aria-invalid={!!err('entitat')} />
      </Camp>

      <fieldset class="camp">
        <legend>{t('camp.tipus_entitat')}</legend>
        <span class="ajuda">{t('app.tria_tipus')}</span>
        <div class="tipus">
          {#each tipus as tp}
            <label class={['opcio', { triada: d.tipus_entitat === tp.clau }]}>
              <input type="radio" name="tipus" value={tp.clau} bind:group={d.tipus_entitat} />
              <span><b>{tp.nom}</b><small>{tp.descripcio}</small></span>
            </label>
          {/each}
        </div>
      </fieldset>

      <div class="fila-camps">
        <Camp id="usuari" etiqueta={t('setup.usuari_admin')} error={err('usuari')} obligatori>
          <input id="usuari" bind:value={d.usuari} autocapitalize="none" spellcheck="false" autocomplete="username" aria-invalid={!!err('usuari')} />
        </Camp>
      </div>
      <div class="fila-camps">
        <Camp id="contrasenya" etiqueta={t('camp.contrasenya')} error={err('contrasenya')} ajuda={t('err.contrasenya_curta', 8)} obligatori>
          <input id="contrasenya" type={veure ? 'text' : 'password'} bind:value={d.contrasenya} autocomplete="new-password" aria-invalid={!!err('contrasenya')} />
        </Camp>
        <Camp id="contrasenya2" etiqueta={t('camp.contrasenya2')} error={err('contrasenya2')} obligatori>
          <input id="contrasenya2" type={veure ? 'text' : 'password'} bind:value={d.contrasenya2} autocomplete="new-password" aria-invalid={!!err('contrasenya2')} />
        </Camp>
      </div>
      <label class="check veure"><input type="checkbox" bind:checked={veure} /> {t('app.mostra')}</label>

      <div class="responsabilitat">
        <h2>{t('avis_resp.titol')}</h2>
        <p>{t('avis_resp.text')}</p>
        <label class="check"><input type="checkbox" bind:checked={d.accepta_avis} /> <b>{t('avis_resp.accepte')}</b></label>
        {#if err('accepta_avis')}<p class="error-camp" role="alert">{err('accepta_avis')}</p>{/if}
      </div>

      <button disabled={enviant}>{t('setup.comenca')}</button>
    </form>

    <section class="ja-tinc">
      <h2>{t('app.ja_tinc')}</h2>
      <p>{t('app.ja_tinc_text')}</p>
      <button class="secundari" onclick={obriCopia}>{t('app.obri_copia')}</button>
    </section>
  {/if}
</main>

<style>
  .configuracio { max-width: 760px; margin: 0 auto; padding: 48px 20px 80px; }
  .idioma { display: flex; gap: 10px; align-items: center; justify-content: flex-end; margin-bottom: 24px; }
  .idioma select { width: auto; }
  .entradeta { font-size: 1.125rem; color: var(--suau); margin-bottom: 28px; }
  .tipus { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 8px; margin-top: 8px; }
  .opcio { display: flex; gap: 10px; align-items: flex-start; padding: 12px; border: 1.5px solid var(--linia); border-radius: var(--radi-petit); background: var(--superficie); cursor: pointer; font-weight: 400; }
  .opcio.triada { border-color: var(--llauto); background: var(--llauto-clar); }
  .opcio span { display: flex; flex-direction: column; }
  .opcio small { font-size: .875rem; }
  .veure { margin: -6px 0 22px; }
  .responsabilitat { border-top: 1px solid var(--linia); padding-top: 18px; margin: 8px 0 24px; }
  .responsabilitat p { font-size: .9375rem; color: var(--suau); }
  .error-camp { color: var(--alerta); font-weight: 700; }
  .anteriors { padding: 20px 22px; margin-bottom: 32px; border: 2px solid var(--llauto); border-radius: var(--radi); background: var(--llauto-clar); }
  .anteriors h2 { margin-top: 0; }
  .anteriors .cami { font-size: .875rem; word-break: break-all; }
  .exemple { padding: 18px 22px; margin-bottom: 32px; border: 1.5px dashed var(--linia-forta); border-radius: var(--radi); background: var(--superficie); }
  .exemple h2 { margin-top: 0; }
  .botons-exemple { display: flex; flex-wrap: wrap; gap: 10px; }
  .comenca { margin-bottom: 16px; }
  .ja-tinc { margin-top: 48px; padding-top: 24px; border-top: 1px solid var(--linia); }
  .codi { font-size: 2rem; font-weight: 700; letter-spacing: .08em; font-variant-numeric: tabular-nums; padding: 18px 22px; border: 2px dashed var(--llauto); border-radius: var(--radi); display: inline-block; background: var(--superficie); }
</style>
