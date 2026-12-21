<script lang="ts">
  // L'app: configuració inicial, entrada i, dins, el menú i les pàgines
  import { api, comError } from './lib/api';
  import { carregaTextos, t } from './lib/i18n.svelte';
  import { ruta, enllac, vesA } from './lib/rutes.svelte';
  import { app, avisa, basic, carregaModuls, modul } from './lib/sessio.svelte';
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
  import Banc from './pages/economia/Banc.svelte';
  import Pressupost from './pages/economia/Pressupost.svelte';
  import Proteccio from './pages/Proteccio.svelte';
  import { captures } from './lib/captures';
  import Imprimeix from './pages/Imprimeix.svelte';
  import Llistats from './pages/Llistats.svelte';
  import Junta from './pages/Junta.svelte';
  import Comunicats from './pages/Comunicats.svelte';
  import Repertori from './pages/Repertori.svelte';
  import Importa from './pages/Importa.svelte';
  import Ajustos from './pages/Ajustos.svelte';
  import CercaGlobal from './components/CercaGlobal.svelte';
  import Ajuda from './components/Ajuda.svelte';
  import Icona from './components/Icona.svelte';
  import { carregaVista, dreceraMida } from './lib/vista.svelte';
  import { confirma } from './lib/dialeg';

  let error = $state('');
  let menuObert = $state(false);
  let recuperant = $state(false);

  async function refresca() {
    try {
      app.estat = await api.estat();
      carregaVista(app.estat.usuari?.usuari);
      await carregaTextos(app.estat.idioma);
      if (app.estat.usuari) await carregaModuls();
    } catch (e) {
      error = comError(e).missatge;
    }
  }
  refresca();

  // Les dades d'exemple: s'esborren per a començar de veritat (torna a la primera pantalla)
  async function esborraExemple() {
    if (!(await confirma(t('exemple.confirma')))) return;
    try {
      app.estat = await api.esborraExemple();
      vesA('inici');
    } catch (e) {
      error = comError(e).missatge;
    }
  }

  // «Desfés»: torna les dades com estaven i la pàgina on s'estava
  async function desfes() {
    const torna = app.avis?.desfer;
    try {
      await api.desfes();
      if (torna && location.hash !== torna) location.hash = torna.replace(/^#/, '');
      app.versio++;
      avisa(t('desfer.fet'));
    } catch (e) {
      avisa(comError(e).missatge, 'error');
    }
  }

  async function ix() {
    await api.surt();
    await refresca();
    vesA('inici');
  }

  // El menú, com el de PHP: entrades soltes i grups que es pleguen. [ruta, text, capacitat, mòdul]
  // avancat: s'amaga en el mode bàsic
  type Entrada = { ruta: string; clau: string; cap: string; modul?: string; icona?: string; avancat?: boolean };
  // Cada grup té el color d'una peça del logotip (blau, verd, groc, taronja, roig i lila), i les seues icones també
  // Al menú, només el que es fa sovint; el que es prepara una vegada (quotes, tipus, cursos…) és a «Llistes i opcions»
  const menu: (Entrada | { grup: string; peca: number; entrades: Entrada[] })[] = [
    { ruta: 'inici', clau: 'menu.inici', cap: '', icona: 'inici' },
    { ruta: 'persones', clau: 'ent.persones', cap: 'persones.view', icona: 'persones' },
    { ruta: 'socis', clau: 'ent.socis', cap: 'socis.view', icona: 'socis' },
    {
      grup: 'menu.escola',
      peca: 1,
      entrades: [
        { ruta: 'llista:alumnes', clau: 'ent.alumnes', cap: 'escola.view', modul: 'escola', icona: 'alumnes' },
        { ruta: 'llista:professors', clau: 'ent.professors', cap: 'escola.view', modul: 'escola', icona: 'professors' },
        { ruta: 'llista:grups', clau: 'ent.grups', cap: 'escola.view', modul: 'escola', icona: 'grups' },
        { ruta: 'horari', clau: 'menu.horari', cap: 'escola.view', modul: 'escola', icona: 'horari' },
        { ruta: 'notes', clau: 'menu.notes', cap: 'escola.notes', modul: 'escola', icona: 'notes' },
        { ruta: 'butlletins', clau: 'menu.butlletins', cap: 'escola.view', modul: 'escola', icona: 'butlletins' },
      ],
    },
    {
      grup: 'menu.agrupacions',
      peca: 2,
      entrades: [
        { ruta: 'llista:agrupacions', clau: 'ent.agrupacions', cap: 'agrupacions.view', modul: 'agrupacions', icona: 'agrupacions' },
        { ruta: 'llista:membres', clau: 'ent.membres', cap: 'agrupacions.view', modul: 'agrupacions', icona: 'membres' },
        { ruta: 'repertori', clau: 'menu.repertori', cap: 'agrupacions.view', modul: 'repertori', icona: 'repertori' },
        { ruta: 'llista:instruments', clau: 'ent.instruments', cap: 'instruments.view', modul: 'instruments', icona: 'instruments' },
        { ruta: 'llista:cessions', clau: 'ent.cessions', cap: 'instruments.view', modul: 'instruments', icona: 'cessions' },
        { ruta: 'llista:uniformes', clau: 'menu.uniformes', cap: 'instruments.view', modul: 'uniformes', icona: 'uniformes' },
      ],
    },
    {
      grup: 'menu.economia',
      peca: 3,
      entrades: [
        { ruta: 'economia', clau: 'menu.resum_economic', cap: 'economia.view', modul: 'economia', icona: 'resum_economic' },
        { ruta: 'llista:rebuts', clau: 'ent.rebuts', cap: 'economia.view', modul: 'economia', icona: 'rebuts' },
        { ruta: 'remeses', clau: 'menu.remeses', cap: 'economia.view', modul: 'economia', icona: 'remeses', avancat: true },
        { ruta: 'llista:mandats', clau: 'ent.mandats', cap: 'economia.view', modul: 'economia', icona: 'mandats', avancat: true },
        { ruta: 'caixa', clau: 'menu.caixa', cap: 'economia.view', modul: 'caixa', icona: 'caixa' },
        { ruta: 'pressupost', clau: 'menu.pressupost', cap: 'economia.view', modul: 'caixa', icona: 'pressupost', avancat: true },
        { ruta: 'llista:loteries', clau: 'ent.loteries', cap: 'economia.view', modul: 'loteria', icona: 'loteries' },
        { ruta: 'llista:subvencions', clau: 'ent.subvencions', cap: 'economia.view', modul: 'subvencions', icona: 'subvencions' },
      ],
    },
    {
      grup: 'menu.societat',
      peca: 4,
      entrades: [
        { ruta: 'llista:activitats', clau: 'ent.activitats', cap: 'societat.view', modul: 'activitats', icona: 'activitats' },
        { ruta: 'comunicats', clau: 'menu.comunicats', cap: 'societat.view', modul: 'comunicats', icona: 'comunicats' },
        { ruta: 'junta', clau: 'menu.junta', cap: 'societat.view', modul: 'junta', icona: 'junta' },
        { ruta: 'llista:reunions', clau: 'ent.reunions', cap: 'societat.view', modul: 'junta', icona: 'reunions' },
        { ruta: 'llista:documents', clau: 'ent.documents', cap: 'societat.view', modul: 'documents', icona: 'documents' },
        { ruta: 'llista:llicencies', clau: 'ent.llicencies', cap: 'socis.view', modul: 'llicencies', icona: 'llicencies' },
        { ruta: 'llista:entitats_federades', clau: 'ent.entitats_federades', cap: 'socis.view', modul: 'entitats', icona: 'entitats_federades' },
        { ruta: 'llista:carrecs_festa', clau: 'ent.carrecs_festa', cap: 'societat.view', modul: 'carrecs_festa', icona: 'carrecs_festa' },
      ],
    },
    {
      grup: 'menu.documents',
      peca: 5,
      entrades: [
        { ruta: 'llistats', clau: 'menu.llistats', cap: '', icona: 'llistats' },
        { ruta: 'importa', clau: 'menu.importa', cap: 'persones.edit', icona: 'importa', avancat: true },
      ],
    },
    { ruta: 'ajustos', clau: 'menu.ajustos', cap: '', icona: 'ajustos' },
  ];
  const COLORS = ['blau', 'verd', 'groc', 'taronja', 'roig', 'lila'];
  const visible = (m: Entrada) => (!m.cap || !!app.estat?.usuari?.capacitats.includes(m.cap)) && (!m.modul || modul(m.modul)) && !(m.avancat && basic());
  // Grups plegats (es recorda en este equip)
  let plegats = $state<string[]>((() => {
    try {
      return JSON.parse(localStorage.getItem('menu-plegats') ?? '[]');
    } catch {
      return [];
    }
  })());
  function plega(g: string) {
    plegats = plegats.includes(g) ? plegats.filter((x) => x !== g) : [...plegats, g];
    try {
      localStorage.setItem('menu-plegats', JSON.stringify(plegats));
    } catch {
      /* sense memòria: només dura la sessió */
    }
  }
  // Les entitats sense entrada pròpia al menú pengen d'una altra
  const pare: Record<string, string> = {
    matricules: 'alumnes', tutories: 'alumnes', periodes: 'ajustos', horaris: 'grups', matricula_grups: 'grups',
    rebut_linies: 'rebuts', remeses: 'remeses', loteria_entregues: 'loteries', formes_pagament: 'ajustos', categories_caixa: 'ajustos',
    manteniments: 'instruments', uniforme_compres: 'uniformes', uniforme_lliuraments: 'uniformes', tipus_obres: 'ajustos', organismes: 'ajustos',
    requisits_justificacio: 'ajustos', subvencio_cobraments: 'subvencions', subvencio_despeses: 'subvencions', activitat_inscripcions: 'activitats',
    tipus_socis: 'ajustos', categories: 'ajustos', tarifes: 'ajustos', moviments: 'ajustos', cursos: 'ajustos', assignatures: 'ajustos',
    aules: 'ajustos',
  };
  const seccioDe: Record<string, string> = {
    'alta-alumne': 'llista:alumnes', 'passa-curs': 'ajustos', configuracio: 'ajustos', usuaris: 'ajustos', copies: 'ajustos', 'genera-rebuts': 'llista:rebuts', remesa: 'remeses',
    'config-economia': 'ajustos', loteria: 'llista:loteries', 'proteccio-dades': 'ajustos', banc: 'caixa',
  };
  // Les entitats que tenen una pantalla pròpia al menú
  const seccioEntitat: Record<string, string> = { obres: 'repertori', carrecs: 'junta', comunicats: 'comunicats', remeses: 'remeses', ajustos: 'ajustos' };
  const href = (r: string) => (r.startsWith('llista:') ? enllac('llista', { e: r.slice(7) }) : enllac(r));
  // Pàgina activa al menú (les fitxes pengen de la seua llista)
  const seccio = $derived(
    ['llista', 'fila', 'fila-form'].includes(ruta.nom)
      ? (seccioEntitat[pare[ruta.params.e] ?? ruta.params.e] ?? 'llista:' + (pare[ruta.params.e] ?? ruta.params.e))
      : seccioDe[ruta.nom] ? seccioDe[ruta.nom]
      : ruta.nom.startsWith('soci') ? 'socis' : ruta.nom.startsWith('persona') ? 'persones' : ruta.nom.startsWith('usuari') ? 'ajustos' : ruta.nom,
  );
  // L'ajuda de cada pantalla: les llistes i fitxes, per entitat
  const clauAjuda = $derived(['llista', 'fila', 'fila-form'].includes(ruta.nom) ? 'e.' + ruta.params.e : ruta.nom);
  // Captures per als manuals (només en desenvolupament): comencen quan ja s'ha entrat
  let capturant = false;
  $effect(() => {
    if (app.estat && !capturant) {
      capturant = true;
      captures(app.estat.installat, !!app.estat.usuari, refresca).catch(() => {});
    }
  });
  $effect(() => {
    ruta.nom;
    menuObert = false;
    // Si s'han canviat els mòduls a Configuració, el menú ho ha de saber
    if (ruta.nom === 'inici' && app.estat?.usuari) carregaModuls();
  });
  // Escape tanca el menú del mòbil; Ctrl + / Ctrl − / Ctrl 0 canvien la mida de la lletra
  $effect(() => {
    const tecla = (e: KeyboardEvent) => {
      if (dreceraMida(e)) return;
      if (e.key === 'Escape') menuObert = false;
    };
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
  <div class={['marc', { 'menu-obert': menuObert }]}>
    <header class="barra-mobil">
      <button class="secundari" aria-expanded={menuObert} aria-controls="rail" onclick={() => (menuObert = !menuObert)}><Icona nom="menu" />{t('app.menu')}</button>
      <span class="entitat-mobil">{app.estat.entitat}</span>
    </header>
    <nav class="rail" id="rail" aria-label={t('app.menu')}>
      <div class="entitat">
        <span class="marca"><Icona peca="totes" mida={16} />Compàs</span>
        <strong>{app.estat.entitat}</strong>
      </div>
      {#each menu as m}
        {#if 'grup' in m}
          {const entrades = $derived(m.entrades.filter(visible))}
          {#if entrades.length}
            {const obert = $derived(!plegats.includes(m.grup) || entrades.some((x) => x.ruta === seccio))}
            <button class="grup" aria-expanded={obert} onclick={() => plega(m.grup)}><Icona peca={m.peca} mida={18} /><span>{t(m.grup)}</span></button>
            {#if obert}
              <ul>
                {#each entrades as x}
                  <li><a href={href(x.ruta)} aria-current={seccio === x.ruta ? 'page' : undefined}><Icona nom={x.icona} color={COLORS[m.peca]} />{t(x.clau)}</a></li>
                {/each}
              </ul>
            {/if}
          {/if}
        {:else if visible(m)}
          <ul><li><a href={href(m.ruta)} aria-current={seccio === m.ruta ? 'page' : undefined}>{#if m.ruta === 'inici'}<Icona peca="totes" />{:else}<Icona nom={m.icona} color={m.ruta === 'ajustos' ? '' : 'blau'} />{/if}{t(m.clau)}</a></li></ul>
        {/if}
      {/each}
      <div class="peu-rail">
        <a href={enllac('compte')} aria-current={seccio === 'compte' ? 'page' : undefined}><Icona nom="compte" color="blau" />{app.estat.usuari.usuari}</a>
        <button class="enllac" onclick={ix}><Icona nom="ix" mida={18} />{t('app.ix')}</button>
      </div>
    </nav>
    {#if menuObert}<button class="tel" aria-label={t('app.tanca_menu')} onclick={() => (menuObert = false)}></button>{/if}
    <main id="contingut" tabindex="-1">
      {#if ruta.nom !== 'imprimeix'}
        <div class="barra-dalt no-imprimeix">
          {#if ruta.nom !== 'inici'}
            <button class="enllac arrere" onclick={() => history.back()}><Icona nom="arrere" mida={18} />{t('app.arrere')}</button>
          {/if}
          {#if ruta.nom !== 'inici'}<CercaGlobal />{/if}
          <Ajuda clau={clauAjuda} />
        </div>
      {/if}
      {#if app.estat.exemple}
        <div class="avis pendent exemple no-imprimeix" role="note">
          <p>{t('exemple.avis')}</p>
          <button class="secundari" onclick={esborraExemple}>{t('exemple.esborra')}</button>
        </div>
      {/if}
      {#if app.avis}
        <div class={[`avis ${app.avis.tipus}`, { 'amb-desfer': app.avis.desfer !== undefined }]} role="status">
          <span>{app.avis.text}</span>
          {#if app.avis.desfer !== undefined}<button class="secundari" onclick={desfes}><Icona nom="arrere" mida={18} />{t('desfer.boto')}</button>{/if}
        </div>
      {/if}
      {#key app.versio}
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
      {:else if ruta.nom === 'banc'}<Banc />
      {:else if ruta.nom === 'pressupost'}<Pressupost />
      {:else if ruta.nom === 'proteccio-dades'}<Proteccio />
      {:else if ruta.nom === 'imprimeix'}<Imprimeix />
      {:else if ruta.nom === 'llistats'}<Llistats />
      {:else if ruta.nom === 'junta'}<Junta />
      {:else if ruta.nom === 'comunicats'}<Comunicats />
      {:else if ruta.nom === 'repertori'}<Repertori />
      {:else if ruta.nom === 'importa'}<Importa />
      {:else if ruta.nom === 'ajustos'}<Ajustos />
      {:else}<Inici />{/if}
      {/key}
    </main>
  </div>
{/if}

<style>
  .sol { max-width: 640px; margin: 10vh auto; padding: 0 20px; }
  .marc { display: grid; grid-template-columns: var(--rail) minmax(0, 1fr); min-height: 100vh; }
  .rail {
    /* Damunt del blau fosc, els colors del logotip un poc més clars perquè es vegen */
    --c-blau: #7aa5ec; --c-verd: #6cc070; --c-groc: #f3bd3a; --c-taronja: #f5814f; --c-roig: #f06373; --c-lila: #b18ae0;
    background: var(--nit);
    color: #e9eef6;
    display: flex; flex-direction: column;
    position: sticky; top: 0; height: 100vh;
    padding: 22px 14px 18px;
    overflow-y: auto;
  }
  .entitat { padding: 0 10px 22px; display: flex; flex-direction: column; gap: 4px; }
  .marca { font-size: .875rem; color: #9fb0c8; display: flex; align-items: center; gap: 7px; }
  .entitat strong { font-size: 1.0625rem; line-height: 1.3; }
  .rail ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 2px; }
  .rail a { display: flex; align-items: center; gap: 11px; color: inherit; text-decoration: none; padding: 10px 12px; border-radius: var(--radi-petit); border-left: 4px solid transparent; }
  .rail a:hover { background: var(--nit-2); }
  .rail a[aria-current='page'] { background: var(--nit-2); border-left-color: var(--focus); font-weight: 700; }
  .rail ul + ul { margin-top: 2px; }
  .grup {
    margin: 16px 0 4px; padding: 6px 12px; min-height: 36px; width: 100%; display: flex; justify-content: space-between; align-items: center;
    background: none; border: 0; border-radius: var(--radi-petit); color: #9fb0c8; font-size: .875rem; font-weight: 400; text-align: left; gap: 9px;
  }
  .grup span { flex: 1; }
  .grup:hover { background: var(--nit-2); color: #fff; }
  .grup::after { content: '−'; font-size: 1rem; }
  .grup[aria-expanded='false']::after { content: '+'; }
  .peu-rail { margin-top: auto; display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 12px 0 0 0; border-top: 1px solid #ffffff22; }
  .peu-rail a { padding: 8px 10px; border-left: 0; }
  .peu-rail button { color: #c9d4e4; margin-right: 10px; display: inline-flex; align-items: center; gap: 6px; }
  main#contingut { padding: 32px clamp(16px, 4vw, 48px) 64px; max-width: 1180px; width: 100%; min-width: 0; outline: none; }
  .barra-mobil { display: none; }
  .barra-dalt { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 10px 14px; margin: -12px 0 24px; }
  .arrere { color: var(--suau); text-decoration: none; padding: 8px 4px; margin-right: auto; display: inline-flex; align-items: center; gap: 6px; }
  .arrere:hover { color: var(--tinta); }
  .exemple { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 16px; }
  .exemple p { margin: 0; }
  .amb-desfer { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; }

  @media (max-width: 760px) {
    .marc { grid-template-columns: minmax(0, 1fr); }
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
