<script lang="ts">
  // L'app: configuració inicial, entrada i, dins, el menú i les pàgines
  import { api, comError } from './lib/api';
  import { carregaTextos, t } from './lib/i18n.svelte';
  import { ruta, enllac, vesA } from './lib/rutes.svelte';
  import { app } from './lib/sessio.svelte';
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

  let error = $state('');
  let menuObert = $state(false);
  let recuperant = $state(false);

  async function refresca() {
    try {
      app.estat = await api.estat();
      await carregaTextos(app.estat.idioma);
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
  // Pàgina activa al menú (les fitxes pengen de la seua llista)
  const seccio = $derived(
    ruta.nom.startsWith('soci') ? 'socis' : ruta.nom.startsWith('persona') ? 'persones' : ruta.nom.startsWith('usuari') ? 'usuaris' : ruta.nom,
  );
  const admin = $derived(menuAdmin.filter((m) => app.estat?.usuari?.capacitats.includes(m.cap)));
  $effect(() => {
    ruta.nom;
    menuObert = false;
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
