<script lang="ts">
  // Còpies de seguretat: fer-ne, configurar la carpeta externa i el xifrat, i restaurar
  import { open, save } from '@tauri-apps/plugin-dialog';
  import { api, comError, type EstatCopies } from '../lib/api';
  import { confirma, midaLlegible } from '../lib/dialeg';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { app, avisa, pot } from '../lib/sessio.svelte';
  import Camp from '../components/Camp.svelte';

  let e = $state<EstatCopies | null>(null);
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  let cfg = $state({ externa: null as string | null, mesos: 12, xifra: false, contrasenya: '', contrasenya2: '' });
  let treballant = $state(false);
  // Restaurar un fitxer xifrat
  let xifrat = $state<{ fitxer: string; contrasenya: string } | null>(null);

  async function carrega() {
    e = await api.estatCopies();
    cfg = { externa: e.externa, mesos: e.mesos, xifra: e.xifrat, contrasenya: '', contrasenya2: '' };
  }
  carrega();

  async function fes(accio: () => Promise<void>) {
    error = null;
    treballant = true;
    try {
      await accio();
    } catch (err) {
      error = comError(err);
    }
    treballant = false;
  }

  const fesCopia = () =>
    fes(async () => {
      const [nom, errExt] = await api.fesCopia();
      avisa(t('copia.feta', nom) + (e?.externa && !errExt ? ' ' + t('copia.feta_externa', e.externa) : ''));
      if (errExt) error = { camp: null, missatge: errExt };
      await carrega();
    });

  const desaA = () =>
    fes(async () => {
      const ara = new Date();
      const p = (n: number) => String(n).padStart(2, '0');
      const nom = `compas-${ara.getFullYear()}${p(ara.getMonth() + 1)}${p(ara.getDate())}-${p(ara.getHours())}${p(ara.getMinutes())}${p(ara.getSeconds())}.db`;
      const desti = await save({ defaultPath: nom, filters: [{ name: 'Compàs', extensions: ['db'] }] });
      if (!desti) return;
      await api.desaCopiaA(desti);
      avisa(t('app.copia_desada', desti));
    });

  const triaCarpeta = async () => {
    const d = await open({ directory: true, multiple: false });
    if (d) cfg.externa = d as string;
  };

  const desaCfg = () =>
    fes(async () => {
      await api.configuraCopies($state.snapshot(cfg));
      avisa(t('app.copies_desades'));
      await carrega();
    });

  async function restaura(nom: string) {
    if (!(await confirma(t('app.confirma_restaura')))) return;
    await fes(async () => {
      await api.restauraCopia(nom);
      acabaRestauracio();
    });
  }

  async function restauraFitxer() {
    const f = await open({ multiple: false, filters: [{ name: 'Compàs', extensions: ['db', 'xifrat'] }] });
    if (!f) return;
    if (await api.esXifrat(f as string)) {
      xifrat = { fitxer: f as string, contrasenya: '' };
      return;
    }
    if (!(await confirma(t('app.confirma_restaura')))) return;
    await fes(async () => {
      await api.restauraFitxer(f as string, null);
      acabaRestauracio();
    });
  }

  async function restauraXifrat(ev: SubmitEvent) {
    ev.preventDefault();
    if (!xifrat || !(await confirma(t('app.confirma_restaura')))) return;
    const x = xifrat;
    await fes(async () => {
      await api.restauraFitxer(x.fitxer, x.contrasenya);
      xifrat = null;
      acabaRestauracio();
    });
  }

  // Després de restaurar cal tornar a entrar amb els usuaris de la còpia
  async function acabaRestauracio() {
    avisa(t('copia.restaurada'));
    app.estat = await api.estat();
  }

  async function elimina(nom: string) {
    if (!(await confirma(t('app.confirma_elimina_copia')))) return;
    await fes(async () => {
      await api.eliminaCopia(nom);
      await carrega();
    });
  }

  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
  const tipusCopia = (tp: string) => t('copia.tipus.' + tp);
  const dataCopia = (nom: string) => {
    const m = nom.match(/compas-(\d{4})(\d{2})(\d{2})-(\d{2})(\d{2})/);
    return m ? `${Number(m[3])}/${Number(m[2])}/${m[1]} ${m[4]}:${m[5]}` : nom;
  };
</script>

<div class="cap-pagina">
  <h1>{t('menu.copia')}</h1>
  <div class="accions">
    <button onclick={fesCopia} disabled={treballant}>{t('app.fes_copia')}</button>
    <button class="secundari" onclick={desaA} disabled={treballant}>{t('app.desa_copia')}</button>
  </div>
</div>

{#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}

{#if e}
  <p class="intro">{t('copia.text')}</p>
  {#if e.error_externa}<div class="avis error">{e.error_externa}</div>{/if}
  {#if !e.externa}<div class="avis pendent"><p>{t('copia.avis_sense_externa')}</p></div>{/if}

  <dl class="estat">
    <dt>{t('copia.ultima')}</dt><dd>{e.ultima ? dataLlegible(e.ultima) + ' ' + e.ultima.slice(11, 16) : t('app.cap_copia')}</dd>
    <dt>{t('copia.externa')}</dt><dd>{e.externa ?? t('copia.no_configurada')}</dd>
    {#if e.externa}<dt>{t('copia.ultima_externa')}</dt><dd>{e.ultima_externa ? dataLlegible(e.ultima_externa) : '—'}</dd>{/if}
  </dl>

  {#if pot('config.manage')}
    <form class="superficie bloc" onsubmit={(ev) => { ev.preventDefault(); desaCfg(); }} novalidate>
      <h2>{t('copia.configuracio')}</h2>
      <div class="camp">
        <span class="etiqueta">{t('copia.externa')}</span>
        <p class="suau">{t('copia.externa_text')}</p>
        <div class="fila">
          <code>{cfg.externa ?? t('copia.no_configurada')}</code>
          <button type="button" class="secundari" onclick={triaCarpeta}>{t('app.tria_carpeta')}</button>
          {#if cfg.externa}<button type="button" class="enllac" onclick={() => (cfg.externa = null)}>{t('app.lleva_carpeta')}</button>{/if}
        </div>
        {#if err('externa')}<span class="error-camp" role="alert">{err('externa')}</span>{/if}
      </div>
      <Camp id="mesos" etiqueta={t('copia.mesos')} ajuda={t('copia.mesos_ajuda', 7, 5)}>
        <select id="mesos" bind:value={cfg.mesos}>
          {#each [1, 3, 6, 12, 24] as m}<option value={m}>{m === 1 ? t('copia.mesos_1') : m === 12 ? t('copia.mesos_12') : m === 24 ? t('copia.mesos_24') : t('app.mesos_n', m)}</option>{/each}
        </select>
      </Camp>
      <fieldset class="camp">
        <legend>{t('copia.xifrat')}</legend>
        <label class="check"><input type="checkbox" bind:checked={cfg.xifra} /> {t('copia.xifra')}</label>
        <span class="ajuda">{t('copia.xifrat_ajuda')}</span>
        {#if cfg.xifra}
          <div class="fila-camps xifrat">
            <Camp id="xifra_contrasenya" etiqueta={e.xifrat ? t('copia.xifrat_nova') : t('camp.contrasenya')} error={err('xifra_contrasenya')}>
              <input id="xifra_contrasenya" type="password" bind:value={cfg.contrasenya} autocomplete="new-password" aria-invalid={!!err('xifra_contrasenya')} />
            </Camp>
            <Camp id="xifra_contrasenya2" etiqueta={t('camp.contrasenya2')}>
              <input id="xifra_contrasenya2" type="password" bind:value={cfg.contrasenya2} autocomplete="new-password" />
            </Camp>
          </div>
          <p class="avis pendent">{t('copia.xifrat_avis')}</p>
        {/if}
      </fieldset>
      <button disabled={treballant}>{t('desa')}</button>
    </form>
  {/if}

  <section class="bloc" aria-labelledby="titol-llista">
    <h2 id="titol-llista">{t('copia.llista')}</h2>
    <p class="suau">{t('copia.llista_text', 7, e.mesos)} <code>{e.carpeta}</code> ({midaLlegible(e.mida_copies)})</p>
    {#if e.copies.length}
      <table class="taula responsiva">
        <thead><tr><th>{t('camp.data')}</th><th>{t('camp.tipus')}</th><th class="amaga-mobil">{t('copia.mida')}</th><th><span class="salta">{t('app.accions')}</span></th></tr></thead>
        <tbody>
          {#each e.copies as c}
            <tr class="sense-clic">
              <td class="num">{dataCopia(c.nom)}</td>
              <td class="secundaria">{tipusCopia(c.tipus)}</td>
              <td class="amaga-mobil num">{midaLlegible(c.mida)}</td>
              <td class="accions-fila">
                {#if e.pot_restaurar}
                  <button class="secundari petit" onclick={() => restaura(c.nom)} disabled={treballant}>{t('copia.restaura_curt')}</button>
                  <button class="enllac" onclick={() => elimina(c.nom)} disabled={treballant}>{t('elimina')}</button>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="buit">{t('app.cap_copia')}</p>
    {/if}
  </section>

  {#if e.pot_restaurar}
    <section class="superficie bloc" aria-labelledby="titol-restaura">
      <h2 id="titol-restaura">{t('app.restaura_fitxer')}</h2>
      <p>{t('app.restaura_fitxer_text')}</p>
      {#if xifrat}
        <form onsubmit={restauraXifrat}>
          <Camp id="contrasenya_copia" etiqueta={t('app.contrasenya_copia')} error={err('contrasenya')}>
            <!-- svelte-ignore a11y_autofocus -->
            <input id="contrasenya_copia" type="password" bind:value={xifrat.contrasenya} autofocus aria-invalid={!!err('contrasenya')} />
          </Camp>
          <div class="fila">
            <button disabled={treballant}>{t('copia.restaura_curt')}</button>
            <button type="button" class="secundari" onclick={() => (xifrat = null)}>{t('cancel·la')}</button>
          </div>
        </form>
      {:else}
        <button class="secundari" onclick={restauraFitxer} disabled={treballant}>{t('app.restaura_fitxer')}</button>
      {/if}
    </section>
  {/if}
{/if}

<style>
  .intro { color: var(--suau); }
  .estat { display: grid; grid-template-columns: max-content 1fr; gap: 8px 18px; margin: 0 0 24px; }
  .estat dt { color: var(--suau); }
  .estat dd { margin: 0; overflow-wrap: anywhere; }
  .bloc { max-width: 900px; margin-bottom: 28px; }
  .etiqueta { font-weight: 700; }
  .fila { display: flex; gap: 12px; align-items: center; flex-wrap: wrap; }
  code { background: var(--paper); border: 1px solid var(--linia); border-radius: 4px; padding: 4px 8px; overflow-wrap: anywhere; }
  .xifrat { margin-top: 12px; }
  .error-camp { color: var(--alerta); font-weight: 700; }
  .sense-clic { cursor: default; }
  .accions-fila { display: flex; gap: 14px; align-items: center; justify-content: flex-end; }
  button.petit { min-height: 36px; padding: 0 12px; }
</style>
