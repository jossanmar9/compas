<script lang="ts">
  // L'app: configuració inicial, entrada i, dins, el menú i les pàgines
  import { api, comError } from './lib/api';
  import { carregaTextos, t } from './lib/i18n.svelte';
  import { ruta, enllac, vesA } from './lib/rutes.svelte';
  import { app, carregaModuls, modul } from './lib/sessio.svelte';
  import Configuracio from './pages/Configuracio.svelte';
  import Entrada from './pages/Entrada.svelte';
  import Inici from './pages/Inici.svelte';
  import Persones from './pages/Persones.svelte';
  import Persona from './pages/Persona.svelte';
  import PersonaForm from './pages/PersonaForm.svelte';
  import Socis from './pages/Socis.svelte';
  import SociForm from './pages/SociForm.svelte';
  import Compte from './pages/Compte.svelte';
  import Usuaris from './pages/Usuaris.svelte';
  import UsuariForm from './pages/UsuariForm.svelte';
  import Copies from './pages/Copies.svelte';
  import Entitat from './pages/Entitat.svelte';
  import Recupera from './pages/Recupera.svelte';
  import Llista from './pages/Llista.svelte';
  import Fila from './pages/Fila.svelte';
  import FilaForm from './pages/FilaForm.svelte';
  import Notes from './pages/escola/Notes.svelte';
  import Horari from './pages/escola/Horari.svelte';
  import Butlletins from './pages/escola/Butlletins.svelte';
  import AltaAlumne from './pages/escola/AltaAlumne.svelte';
  import PassaCurs from './pages/escola/PassaCurs.svelte';
  import ResumEconomia from './pages/economia/Resum.svelte';
  import GeneraRebuts from './pages/economia/GeneraRebuts.svelte';
  import Remeses from './pages/economia/Remeses.svelte';
  import Remesa from './pages/economia/Remesa.svelte';
  import ConfigEconomia from './pages/economia/ConfigEconomia.svelte';
  import Loteria from './pages/economia/Loteria.svelte';
  import Caixa from './pages/economia/Caixa.svelte';
  import Imprimeix from './pages/Imprimeix.svelte';

  let error = $state('');
  let menuObert = $state(false);
  let recuperant = $state(false);

  async function refresca() {
    try {
      app.estat = await api.estat();
      await carregaTextos(app.estat.idioma);
      if (app.estat.usuari) await carregaModuls();
    } catch (e) {
      error = comError(e).missatge;
    }
  }
  refresca();

  async function ix() {
    await api.surt();
    await refresca();
    vesA('inici');
  }

  const menu = [
    { ruta: 'inici', clau: 'menu.inici', cap: '' },
    { ruta: 'persones', clau: 'ent.persones', cap: 'persones.view' },
    { ruta: 'socis', clau: 'ent.socis', cap: 'socis.view' },
  ];
  const menuAdmin = [
    { ruta: 'usuaris', clau: 'menu.usuaris', cap: 'usuaris.manage' },
    { ruta: 'copies', clau: 'menu.copia', cap: 'copia.manage' },
    { ruta: 'configuracio', clau: 'menu.configuracio', cap: 'config.manage' },
  ];
  const menuEscola = [
    { ruta: 'llista:alumnes', clau: 'ent.alumnes', cap: 'escola.view' },
    { ruta: 'llista:professors', clau: 'ent.professors', cap: 'escola.view' },
    { ruta: 'notes', clau: 'menu.notes', cap: 'escola.notes' },
    { ruta: 'horari', clau: 'menu.horari', cap: 'escola.view' },
    { ruta: 'butlletins', clau: 'menu.butlletins', cap: 'escola.view' },
    { ruta: 'llista:cursos', clau: 'ent.cursos', cap: 'escola.view' },
    { ruta: 'llista:grups', clau: 'ent.grups', cap: 'escola.view' },
    { ruta: 'llista:assignatures', clau: 'ent.assignatures', cap: 'escola.view' },
    { ruta: 'llista:aules', clau: 'ent.aules', cap: 'escola.view' },
  ];
  const menuEconomia = [
    { ruta: 'economia', clau: 'menu.resum_economic', cap: 'economia.view', modul: 'economia' },
    { ruta: 'llista:rebuts', clau: 'ent.rebuts', cap: 'economia.view', modul: 'economia' },
    { ruta: 'remeses', clau: 'menu.remeses', cap: 'economia.view', modul: 'economia' },
    { ruta: 'llista:mandats', clau: 'ent.mandats', cap: 'economia.view', modul: 'economia' },
    { ruta: 'llista:tarifes', clau: 'ent.tarifes', cap: 'economia.view', modul: 'economia' },
    { ruta: 'llista:loteries', clau: 'ent.loteries', cap: 'economia.view', modul: 'loteria' },
    { ruta: 'caixa', clau: 'menu.caixa', cap: 'economia.view', modul: 'caixa' },
    { ruta: 'llista:moviments', clau: 'ent.moviments', cap: 'economia.view', modul: 'caixa' },
  ];
  // Les entitats sense entrada pròpia al menú pengen d'una altra
  const pare: Record<string, string> = {
    matricules: 'alumnes', tutories: 'alumnes', periodes: 'cursos', horaris: 'grups', matricula_grups: 'grups',
    rebut_linies: 'rebuts', remeses: 'remeses', loteria_entregues: 'loteries', formes_pagament: 'loteries', categories_caixa: 'moviments',
  };
  const seccioDe: Record<string, string> = {
    'alta-alumne': 'llista:alumnes', 'passa-curs': 'llista:cursos', 'genera-rebuts': 'llista:rebuts', remesa: 'remeses',
    'config-economia': 'economia', loteria: 'llista:loteries',
  };
  const href = (r: string) => (r.startsWith('llista:') ? enllac('llista', { e: r.slice(7) }) : enllac(r));
  // Pàgina activa al menú (les fitxes pengen de la seua llista)
  const seccio = $derived(
    ['llista', 'fila', 'fila-form'].includes(ruta.nom)
      ? (pare[ruta.params.e] === 'remeses' ? 'remeses' : 'llista:' + (pare[ruta.params.e] ?? ruta.params.e))
      : seccioDe[ruta.nom] ? seccioDe[ruta.nom]
      : ruta.nom.startsWith('soci') ? 'socis' : ruta.nom.startsWith('persona') ? 'persones' : ruta.nom.startsWith('usuari') ? 'usuaris' : ruta.nom,
  );
  const economia = $derived(menuEconomia.filter((m) => modul(m.modul) && app.estat?.usuari?.capacitats.includes(m.cap)));
  const escola = $derived(modul('escola') ? menuEscola.filter((m) => app.estat?.usuari?.capacitats.includes(m.cap)) : []);
  const admin = $derived(menuAdmin.filter((m) => app.estat?.usuari?.capacitats.includes(m.cap)));
  $effect(() => {
    ruta.nom;
    menuObert = false;
    // Si s'han canviat els mòduls a Configuració, el menú ho ha de saber
    if (ruta.nom === 'inici' && app.estat?.usuari) carregaModuls();
  });
  // Escape tanca el menú del mòbil
  $effect(() => {
    const tecla = (e: KeyboardEvent) => e.key === 'Escape' && (menuObert = false);
    window.addEventListener('keydown', tecla);
    return () => window.removeEventListener('keydown', tecla);
  });
</script>

{#if error}
  <main class="sol"><div class="avis error">{error}</div></main>
{:else if !app.estat}
  <main class="sol"><p class="suau">…</p></main>
{:else if !app.estat.installat}
  <Configuracio onfet={refresca} />
{:else if !app.estat.usuari && recuperant}
  <Recupera ontorna={() => (recuperant = false)} onfet={() => { recuperant = false; refresca(); vesA('inici'); }} />
{:else if !app.estat.usuari}
  <Entrada onfet={refresca} onoblit={() => (recuperant = true)} />
{:else}
  <a class="salta" href="#contingut">{t('app.salta')}</a>
  <div class="marc" class:menu-obert={menuObert}>
    <header class="barra-mobil">
      <button class="secundari" aria-expanded={menuObert} aria-controls="rail" onclick={() => (menuObert = !menuObert)}>{t('app.menu')}</button>
      <span class="entitat-mobil">{app.estat.entitat}</span>
    </header>
    <nav class="rail" id="rail" aria-label={t('app.menu')}>
      <div class="entitat">
        <span class="marca">Compàs</span>
        <strong>{app.estat.entitat}</strong>
      </div>
      <ul>
        {#each menu.filter((m) => !m.cap || app.estat?.usuari?.capacitats.includes(m.cap)) as m}
          <li><a href={enllac(m.ruta)} aria-current={seccio === m.ruta ? 'page' : undefined}>{t(m.clau)}</a></li>
        {/each}
      </ul>
      {#if escola.length}
        <p class="grup" id="grup-escola">{t('menu.escola')}</p>
        <ul aria-labelledby="grup-escola">
          {#each escola as m}
            <li><a href={href(m.ruta)} aria-current={seccio === m.ruta ? 'page' : undefined}>{t(m.clau)}</a></li>
          {/each}
        </ul>
      {/if}
      {#if economia.length}
        <p class="grup" id="grup-economia">{t('menu.economia')}</p>
        <ul aria-labelledby="grup-economia">
          {#each economia as m}
            <li><a href={href(m.ruta)} aria-current={seccio === m.ruta ? 'page' : undefined}>{t(m.clau)}</a></li>
          {/each}
        </ul>
      {/if}
      {#if admin.length}
        <p class="grup" id="grup-admin">{t('app.administracio')}</p>
        <ul aria-labelledby="grup-admin">
          {#each admin as m}
            <li><a href={enllac(m.ruta)} aria-current={seccio === m.ruta ? 'page' : undefined}>{t(m.clau)}</a></li>
          {/each}
        </ul>
      {/if}
      <div class="peu-rail">
        <a href={enllac('compte')} aria-current={seccio === 'compte' ? 'page' : undefined}>{app.estat.usuari.usuari}</a>
        <button class="enllac" onclick={ix}>{t('app.ix')}</button>
      </div>
    </nav>
    {#if menuObert}<button class="tel" aria-label={t('app.tanca_menu')} onclick={() => (menuObert = false)}></button>{/if}
    <main id="contingut" tabindex="-1">
      {#if app.avis}
        <div class="avis {app.avis.tipus}" role="status">{app.avis.text}</div>
      {/if}
      {#if ruta.nom === 'persones'}<Persones />
      {:else if ruta.nom === 'persona'}<Persona id={Number(ruta.params.id)} />
      {:else if ruta.nom === 'persona-form'}<PersonaForm id={ruta.params.id ? Number(ruta.params.id) : null} />
      {:else if ruta.nom === 'socis'}<Socis />
      {:else if ruta.nom === 'soci-form'}<SociForm id={ruta.params.id ? Number(ruta.params.id) : null} persona={ruta.params.persona ? Number(ruta.params.persona) : null} />
      {:else if ruta.nom === 'compte'}<Compte />
      {:else if ruta.nom === 'usuaris'}<Usuaris />
      {:else if ruta.nom === 'usuari-form'}<UsuariForm id={ruta.params.id ? Number(ruta.params.id) : null} />
      {:else if ruta.nom === 'copies'}<Copies />
      {:else if ruta.nom === 'configuracio'}<Entitat />
      {:else if ruta.nom === 'llista'}<Llista entitat={ruta.params.e} />
      {:else if ruta.nom === 'fila'}<Fila entitat={ruta.params.e} id={Number(ruta.params.id)} />
      {:else if ruta.nom === 'fila-form'}<FilaForm entitat={ruta.params.e} id={ruta.params.id ? Number(ruta.params.id) : null} />
      {:else if ruta.nom === 'notes'}<Notes />
      {:else if ruta.nom === 'horari'}<Horari />
      {:else if ruta.nom === 'butlletins'}<Butlletins />
      {:else if ruta.nom === 'alta-alumne'}<AltaAlumne />
      {:else if ruta.nom === 'passa-curs'}<PassaCurs curs={Number(ruta.params.curs)} />
      {:else if ruta.nom === 'economia'}<ResumEconomia />
      {:else if ruta.nom === 'genera-rebuts'}<GeneraRebuts />
      {:else if ruta.nom === 'remeses'}<Remeses />
      {:else if ruta.nom === 'remesa'}<Remesa id={Number(ruta.params.id)} />
      {:else if ruta.nom === 'config-economia'}<ConfigEconomia />
      {:else if ruta.nom === 'loteria'}<Loteria id={Number(ruta.params.id)} />
      {:else if ruta.nom === 'caixa'}<Caixa />
      {:else if ruta.nom === 'imprimeix'}<Imprimeix />
      {:else}<Inici />{/if}
    </main>
  </div>
{/if}

<style>
  .sol { max-width: 640px; margin: 10vh auto; padding: 0 20px; }
  .marc { display: grid; grid-template-columns: var(--rail) 1fr; min-height: 100vh; }
  .rail {
    background: var(--nit);
    color: #e9eef6;
    display: flex; flex-direction: column;
    position: sticky; top: 0; height: 100vh;
    padding: 22px 14px 18px;
    overflow-y: auto;
  }
  .entitat { padding: 0 10px 22px; display: flex; flex-direction: column; gap: 4px; }
  .marca { font-size: .875rem; color: #9fb0c8; }
  .entitat strong { font-size: 1.0625rem; line-height: 1.3; }
  .rail ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .rail a { display: block; color: inherit; text-decoration: none; padding: 10px 12px; border-radius: var(--radi-petit); border-left: 4px solid transparent; }
  .rail a:hover { background: var(--nit-2); }
  .rail a[aria-current='page'] { background: var(--nit-2); border-left-color: var(--focus); font-weight: 700; }
  .grup { margin: 22px 12px 6px; font-size: .875rem; color: #9fb0c8; }
  .peu-rail { margin-top: auto; display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 12px 0 0 0; border-top: 1px solid #ffffff22; }
  .peu-rail a { padding: 8px 10px; border-left: 0; }
  .peu-rail button { color: #c9d4e4; margin-right: 10px; }
  main#contingut { padding: 32px clamp(16px, 4vw, 48px) 64px; max-width: 1180px; width: 100%; outline: none; }
  .barra-mobil { display: none; }

  @media (max-width: 760px) {
    .marc { grid-template-columns: 1fr; }
    .barra-mobil {
      display: flex; align-items: center; gap: 12px;
      position: sticky; top: 0; z-index: 5;
      background: var(--nit); color: #fff;
      padding: calc(8px + env(safe-area-inset-top)) 12px 8px;
    }
    .barra-mobil button { color: #fff; border-color: #ffffff55; }
    .entitat-mobil { font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    .rail { display: none; position: fixed; inset: 0 auto 0 0; width: min(84vw, 300px); z-index: 6; height: 100vh; }
    .menu-obert .rail { display: flex; }
    .tel { position: fixed; inset: 0; z-index: 5; background: #0008; border: 0; border-radius: 0; min-height: 0; padding: 0; }
    .tel:hover { background: #0008; }
    main#contingut { padding-top: 20px; }
  }
</style>
