<script lang="ts">
  // Cerca general: persones, socis, alumnes, rebuts, obres, instruments… Ctrl+K (o /) per a anar-hi des de qualsevol pantalla.
  // Amb les fletxes es tria un resultat i amb Intro s'obri.
  import { api, type ResultatCerca } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { enllac } from '../lib/rutes.svelte';

  let text = $state('');
  let resultats = $state<ResultatCerca[]>([]);
  let actiu = $state(0);
  let obert = $state(false);
  let buscat = $state('');
  let camp: HTMLInputElement | undefined = $state();
  let temps: ReturnType<typeof setTimeout> | undefined;

  function busca() {
    clearTimeout(temps);
    const q = text.trim();
    if (q.length < 2) {
      resultats = [];
      buscat = '';
      return;
    }
    temps = setTimeout(async () => {
      try {
        resultats = await api.cercaGlobal(q);
      } catch {
        resultats = [];
      }
      buscat = q;
      actiu = 0;
      obert = true;
    }, 180);
  }

  const href = (r: ResultatCerca) => enllac(r.ruta, Object.fromEntries(r.params));
  function obri(r: ResultatCerca) {
    location.hash = href(r).replace(/^#/, '');
    tanca();
  }
  function tanca() {
    obert = false;
    text = '';
    resultats = [];
    buscat = '';
    camp?.blur();
  }

  function tecla(e: KeyboardEvent) {
    if (e.key === 'ArrowDown' && resultats.length) {
      e.preventDefault();
      actiu = (actiu + 1) % resultats.length;
    } else if (e.key === 'ArrowUp' && resultats.length) {
      e.preventDefault();
      actiu = (actiu - 1 + resultats.length) % resultats.length;
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (resultats[actiu]) obri(resultats[actiu]);
    } else if (e.key === 'Escape') {
      tanca();
    }
  }

  // Ctrl+K o / (fora d'un camp de text) porta a la cerca
  $effect(() => {
    const drecera = (e: KeyboardEvent) => {
      const dins = e.target instanceof HTMLElement && (e.target.closest('input, textarea, select, [contenteditable]') !== null);
      if ((e.key === 'k' && (e.ctrlKey || e.metaKey)) || (e.key === '/' && !dins)) {
        e.preventDefault();
        camp?.focus();
        camp?.select();
      }
    };
    window.addEventListener('keydown', drecera);
    return () => window.removeEventListener('keydown', drecera);
  });
</script>

<div class="cerca" role="search" aria-label={t('app.cerca_global')}>
  <input
    bind:this={camp}
    type="search"
    bind:value={text}
    oninput={busca}
    onkeydown={tecla}
    onfocus={() => (obert = true)}
    onblur={() => setTimeout(() => (obert = false), 150)}
    placeholder={t('app.cerca_global')}
    aria-label={t('app.cerca_global')}
    aria-expanded={obert && !!buscat}
    aria-controls="resultats-cerca"
    aria-activedescendant={resultats.length ? 'res-' + actiu : undefined}
    role="combobox"
    autocomplete="off"
  />
  <kbd aria-hidden="true">Ctrl K</kbd>
  {#if obert && buscat}
    <ul id="resultats-cerca" role="listbox" class="resultats">
      {#each resultats as r, i}
        <!-- Les opcions no porten enllaços dins (un control dins d'un altre confon els lectors de pantalla): es trien amb el teclat des del camp, o amb un clic -->
        <!-- svelte-ignore a11y_click_events_have_key_events -->
        <li id="res-{i}" role="option" aria-selected={i === actiu} class={['opcio', { actiu: i === actiu }]} onmousedown={(e) => { e.preventDefault(); obri(r); }} onmouseenter={() => (actiu = i)}>
          <span class="tipus">{r.tipus}</span>
          <span class="text"><strong>{r.titol}</strong>{#if r.detall}<small>{r.detall}</small>{/if}</span>
        </li>
      {:else}
        <li class="res-buit">{t('app.cerca_res', buscat)}</li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .cerca { position: relative; flex: 1 1 360px; max-width: 520px; }
  input { width: 100%; padding-right: 64px; }
  kbd {
    position: absolute; right: 10px; top: 50%; transform: translateY(-50%); pointer-events: none;
    font: inherit; font-size: .75rem; color: var(--suau); border: 1px solid var(--linia-forta); border-radius: 4px; padding: 1px 5px;
  }
  .resultats {
    position: absolute; z-index: 20; top: calc(100% + 4px); left: 0; right: 0; max-height: min(70vh, 520px); overflow-y: auto;
    list-style: none; margin: 0; padding: 6px; background: var(--superficie); border: 1px solid var(--linia-forta);
    border-radius: var(--radi); box-shadow: 0 8px 28px #0003;
  }
  .resultats .opcio { display: flex; gap: 12px; align-items: baseline; padding: 8px 10px; border-radius: var(--radi-petit); color: inherit; cursor: pointer; }
  .resultats .opcio.actiu { background: var(--paper); outline: 2px solid var(--focus); outline-offset: -2px; }
  .tipus { flex: 0 0 120px; font-size: .8125rem; color: var(--suau); }
  .text { display: grid; min-width: 0; }
  .text small { color: var(--suau); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .res-buit { padding: 10px; color: var(--suau); }
  @media (max-width: 760px) { kbd { display: none; } input { padding-right: 12px; } }
</style>
