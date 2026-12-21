<script lang="ts">
  // Configuració de l'entitat: dades, tipus i exercici, logotip, textos dels documents i mòduls
  import { triaFitxer } from '../lib/fitxers';
  import { api, comError, type Configuracio, type InfoSistema, type Modul, type OpcioTipus } from '../lib/api';
  import { midaLlegible } from '../lib/dialeg';
  import { carregaTextos, t } from '../lib/i18n.svelte';
  import { app, avisa } from '../lib/sessio.svelte';
  import Camp from '../components/Camp.svelte';

  let cfg = $state<Configuracio | null>(null);
  let tipus = $state<OpcioTipus[]>([]);
  let moduls = $state<Modul[]>([]);
  let logo = $state<string | null>(null);
  let info = $state<InfoSistema | null>(null);
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  let tipusInicial = $state('');

  async function carrega() {
    cfg = await api.configuracio();
    tipusInicial = cfg.tipus_entitat;
    tipus = await api.tipusEntitat();
    moduls = await api.moduls();
    logo = await api.logo();
    info = await api.infoSistema();
  }
  carrega();

  async function desa(e: SubmitEvent) {
    e.preventDefault();
    if (!cfg) return;
    error = null;
    try {
      app.estat = await api.desaConfiguracio($state.snapshot(cfg));
      await carregaTextos(app.estat.idioma);
      avisa(t('desat'));
      await carrega();
    } catch (err) {
      error = comError(err);
    }
  }

  async function desaModuls(e: SubmitEvent) {
    e.preventDefault();
    try {
      await api.desaModuls(moduls.filter((m) => m.actiu).map((m) => m.clau));
      avisa(t('app.moduls_desats'));
    } catch (err) {
      error = comError(err);
    }
  }

  // Mode bàsic: es desa en el moment i el menú canvia de seguida
  async function canviaBasic(actiu: boolean) {
    try {
      await api.desaModeBasic(actiu);
      app.estat = await api.estat();
      avisa(t(actiu ? 'basic.activat' : 'basic.desactivat'));
    } catch (err) {
      error = comError(err);
    }
  }

  async function triaLogo() {
    try {
      const f = await triaFitxer([{ name: 'Imatge', extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif'] }]);
      if (!f) return;
      await api.desaLogo(f);
      logo = await api.logo();
    } catch (err) {
      error = comError(err);
    }
  }

  async function llevaLogo() {
    await api.esborraLogo();
    logo = null;
  }

  const camps = ['societat_nom', 'societat_cif', 'societat_adreca', 'societat_poblacio', 'societat_telefon', 'societat_email', 'societat_web'];
  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

<div class="cap-pagina"><h1>{t('menu.configuracio')}</h1></div>
{#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}

{#if cfg}
  <form onsubmit={desa} novalidate>
    <section class="superficie bloc">
      <h2>{t('app.dades_entitat')}</h2>
      <div class="fila-camps">
        {#each camps as c}
          <Camp id={c} etiqueta={t('camp.' + c)} error={err(c)} obligatori={c === 'societat_nom'}>
            <input id={c} value={cfg.valors[c] ?? ''} oninput={(e) => (cfg!.valors[c] = e.currentTarget.value)} maxlength="200" aria-invalid={!!err(c)} />
          </Camp>
        {/each}
      </div>
      <div class="logo">
        <span class="etiqueta">{t('logo.titol')}</span>
        {#if logo}<img src={logo} alt="" />{:else}<p class="suau">{t('app.sense_logo')}</p>{/if}
        <div class="fila">
          <button type="button" class="secundari" onclick={triaLogo}>{t('app.tria_imatge')}</button>
          {#if logo}<button type="button" class="enllac" onclick={llevaLogo}>{t('logo.esborra')}</button>{/if}
        </div>
        <span class="ajuda">{t('logo.ajuda')}</span>
        {#if err('logo')}<span class="error-camp" role="alert">{err('logo')}</span>{/if}
      </div>
    </section>

    <section class="superficie bloc">
      <h2>{t('app.tipus_i_exercici')}</h2>
      <div class="fila-camps">
        <Camp id="tipus" etiqueta={t('camp.tipus_entitat')} ajuda={t('config.tipus_ajuda')}>
          <select id="tipus" bind:value={cfg.tipus_entitat}>
            {#each tipus as tp}<option value={tp.clau}>{tp.nom}</option>{/each}
          </select>
        </Camp>
        <Camp id="mes" etiqueta={t('camp.mes_exercici')} ajuda={t('app.mes_exercici_ajuda')}>
          <select id="mes" bind:value={cfg.mes_exercici} disabled={cfg.aplica_moduls}>
            {#each Array.from({ length: 12 }, (_, i) => i + 1) as m}<option value={m}>{t('mes.' + m)}</option>{/each}
          </select>
        </Camp>
        <Camp id="idioma" etiqueta={t('config.idioma_defecte')}>
          <select id="idioma" bind:value={cfg.idioma}>
            <option value="ca">Valencià</option>
            <option value="es">Castellano</option>
          </select>
        </Camp>
      </div>
      {#if cfg.tipus_entitat !== tipusInicial}
        <label class="check"><input type="checkbox" bind:checked={cfg.aplica_moduls} /> {t('config.moduls_tipus')}</label>
      {/if}
    </section>

    <section class="superficie bloc">
      <h2>{t('config.documents')}</h2>
      <p class="suau">{t('config.documents_ajuda')}</p>
      <div class="fila-camps">
        {#each ['certificat_signant', 'certificat_carrec', 'certificat_president'] as c}
          <Camp id={c} etiqueta={t('camp.' + c)} ajuda={t('config.de_la_junta')}>
            <input id={c} value={cfg.valors[c] ?? ''} oninput={(e) => (cfg!.valors[c] = e.currentTarget.value)} maxlength="200" />
          </Camp>
        {/each}
      </div>
      {#each ['consentiment_extra', 'full_alta_intro', 'full_alta_peu', 'cessio_condicions'] as c}
        <Camp id={c} etiqueta={t('camp.' + c)}>
          <textarea id={c} value={cfg.valors[c] ?? ''} oninput={(e) => (cfg!.valors[c] = e.currentTarget.value)} maxlength="3000"></textarea>
        </Camp>
      {/each}
    </section>
    <button>{t('desa')}</button>
  </form>

  <section class="superficie bloc" aria-labelledby="titol-basic">
    <h2 id="titol-basic">{t('basic.titol')}</h2>
    <p class="suau">{t('basic.intro')}</p>
    <label class="check"><input type="checkbox" checked={!!app.estat?.basic} onchange={(e) => canviaBasic(e.currentTarget.checked)} /> <span><b>{t('basic.activa')}</b><br /><small>{t('basic.amaga')}</small></span></label>
  </section>

  <form class="superficie bloc moduls" onsubmit={desaModuls}>
    <h2>{t('moduls.titol')}</h2>
    <p class="suau">{t('moduls.intro')}</p>
    <div class="caselles">
      {#each moduls as m}
        <label class="check"><input type="checkbox" bind:checked={m.actiu} /> <span><b>{t('modul.' + m.clau)}</b><small>{t('modul_ajuda.' + m.clau)}</small></span></label>
      {/each}
    </div>
    <p class="suau">{t('moduls.nota')}</p>
    <button>{t('desa')}</button>
  </form>

  {#if info}
    <section class="bloc" aria-labelledby="titol-sistema">
      <h2 id="titol-sistema">{t('app.sistema')}</h2>
      <dl class="sistema">
        <dt>{t('config.versio')}</dt><dd>Compàs {info.versio} · SQLite {info.sqlite}</dd>
        <dt>{t('config.carpeta_dades')}</dt><dd><code>{info.carpeta}</code></dd>
        <dt>{t('config.mida_bd')}</dt><dd>{midaLlegible(info.mida_bd)}</dd>
      </dl>
    </section>
  {/if}
{/if}

<style>
  .bloc { max-width: 980px; margin-bottom: 24px; }
  .etiqueta { font-weight: 700; display: block; margin-bottom: 8px; }
  .logo { margin-top: 8px; }
  .logo img { max-height: 96px; max-width: 280px; display: block; margin-bottom: 10px; background: #fff; padding: 6px; border: 1px solid var(--linia); border-radius: var(--radi-petit); }
  .fila { display: flex; gap: 12px; align-items: center; flex-wrap: wrap; }
  .ajuda { display: block; font-size: .875rem; color: var(--suau); margin-top: 6px; }
  .error-camp { color: var(--alerta); font-weight: 700; }
  form > button { margin-bottom: 32px; }
  .moduls { margin-top: 8px; }
  .caselles { display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 12px 20px; margin: 12px 0 16px; }
  .caselles span { display: flex; flex-direction: column; }
  .caselles small { color: var(--suau); font-size: .875rem; }
  .sistema { display: grid; grid-template-columns: max-content 1fr; gap: 8px 18px; }
  .sistema dt { color: var(--suau); }
  .sistema dd { margin: 0; overflow-wrap: anywhere; }
  code { background: var(--paper); border: 1px solid var(--linia); border-radius: 4px; padding: 2px 6px; }
</style>
