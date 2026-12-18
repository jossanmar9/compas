<script lang="ts">
  // Un camp d'una entitat genèrica, segons el seu tipus (text, data, desplegable, referència…)
  import { open } from '@tauri-apps/plugin-dialog';
  import { api, type CampEsquema, type Valor } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import Camp from './Camp.svelte';

  let { camp, valor = $bindable(), nom = '', error = '' }: { camp: CampEsquema; valor: Valor; nom?: string; error?: string } = $props();

  const id = $derived('c-' + camp.nom);
  const tipus = $derived(camp.tipus.tipus);
  const referencia = $derived(camp.tipus.tipus === 'ref' ? camp.tipus.valor : '');
  const multiple = $derived(camp.tipus.tipus === 'refs' ? camp.tipus.valor[0] : '');
  $effect(() => {
    if (multiple) api.opcionsRef(multiple).then((r) => (opcions = r));
  });
  const marcats = $derived(Array.isArray(valor) ? valor : []);
  function marca(id: number, si: boolean) {
    valor = si ? [...marcats, id] : marcats.filter((x) => x !== id);
  }
  // Documents: el fitxer es tria ací i es desa després de desar el document
  async function triaFitxer() {
    const ext = await api.extensionsDocuments();
    const f = await open({ multiple: false, filters: [{ name: camp.etiqueta, extensions: ext }] });
    if (typeof f === 'string') valor = f;
  }

  // Referències: un desplegable; per a les persones, que en poden ser moltes, una cerca
  let opcions = $state<[number, string][]>([]);
  $effect(() => {
    if (referencia && referencia !== 'persones') api.opcionsRef(referencia).then((r) => (opcions = r));
  });
  let cerca = $state('');
  let trobades = $state<{ id: number; nom: string }[]>([]);
  let nomTriat = $state('');
  $effect(() => {
    nomTriat = nom;
  });
  let temps: ReturnType<typeof setTimeout> | undefined;
  function busca() {
    clearTimeout(temps);
    temps = setTimeout(async () => {
      trobades = cerca.trim() ? (await api.persones({ cerca, filtre: 'tots' })).files.slice(0, 8).map((p) => ({ id: p.id!, nom: p.nom_complet + (p.data_naixement ? ` (${p.data_naixement.slice(0, 4)})` : '') })) : [];
    }, 150);
  }
</script>

{#if multiple}
  <fieldset class="camp">
    <legend>{camp.etiqueta}</legend>
    {#if opcions.length}
      <div class="marques">
        {#each opcions as [k, v]}
          <label class="check"><input type="checkbox" checked={marcats.includes(k)} onchange={(e) => marca(k, e.currentTarget.checked)} /> {v}</label>
        {/each}
      </div>
    {:else}<p class="suau">—</p>{/if}
    {#if camp.ajuda}<span class="ajuda">{camp.ajuda}</span>{/if}
  </fieldset>
{:else if tipus === 'fitxer'}
  <div class="camp">
    <span class="etiqueta-camp">{camp.etiqueta}</span>
    <p class="triada">
      {#if typeof valor === 'string' && valor}<strong>{valor.split(/[\\/]/).pop()}</strong>{:else if nom}<span>{nom}</span>{/if}
      <button type="button" class="secundari" onclick={triaFitxer}>{t('app.tria_fitxer')}</button>
    </p>
    {#if camp.ajuda}<span class="ajuda">{camp.ajuda}</span>{/if}
    {#if error}<span class="error-camp">{error}</span>{/if}
  </div>
{:else if tipus === 'bool'}
  <div class="camp">
    <label class="check"><input type="checkbox" checked={valor === 1 || valor === true || valor === '1'} onchange={(e) => (valor = e.currentTarget.checked ? 1 : 0)} /> {camp.etiqueta}</label>
    {#if camp.ajuda}<span class="ajuda">{camp.ajuda}</span>{/if}
  </div>
{:else if referencia === 'persones'}
  <Camp {id} etiqueta={camp.etiqueta} ajuda={camp.ajuda ?? ''} {error} obligatori={camp.req}>
    {#if valor}
      <p class="triada"><strong>{nomTriat}</strong> <button type="button" class="enllac" onclick={() => { valor = null; nomTriat = ''; }}>{t('app.canvia')}</button></p>
    {:else}
      <input {id} type="search" bind:value={cerca} oninput={busca} placeholder={t('app.cerca_persona')} autocomplete="off" aria-invalid={!!error} />
    {/if}
  </Camp>
  {#if !valor && trobades.length}
    <ul class="trobades">
      {#each trobades as o}
        <li><button type="button" class="secundari" onclick={() => { valor = o.id; nomTriat = o.nom; cerca = ''; trobades = []; }}>{o.nom}</button></li>
      {/each}
    </ul>
  {/if}
{:else}
  <Camp {id} etiqueta={camp.etiqueta} ajuda={camp.ajuda ?? ''} {error} obligatori={camp.req}>
    {#if referencia}
      <select {id} value={valor === null || valor === undefined ? '' : String(valor)} onchange={(e) => (valor = e.currentTarget.value ? Number(e.currentTarget.value) : null)} aria-invalid={!!error}>
        <option value="">—</option>
        {#each opcions as [k, v]}<option value={String(k)}>{v}</option>{/each}
      </select>
    {:else if tipus === 'select' || tipus === 'dia' || tipus === 'opcions'}
      <select {id} value={valor === null || valor === undefined ? '' : String(valor)} onchange={(e) => (valor = e.currentTarget.value || null)} aria-invalid={!!error}>
        {#if !camp.req && tipus !== 'select'}<option value="">—</option>{/if}
        {#if (tipus === 'select' || tipus === 'opcions') && camp.defecte === null}<option value="">—</option>{/if}
        {#each camp.opcions as [k, v]}<option value={String(k)}>{v}</option>{/each}
      </select>
    {:else if tipus === 'textarea'}
      <textarea {id} value={(valor as string) ?? ''} oninput={(e) => (valor = e.currentTarget.value)}></textarea>
    {:else}
      <input
        {id}
        type={tipus === 'date' ? 'date' : tipus === 'time' ? 'time' : tipus === 'email' ? 'email' : tipus === 'tel' ? 'tel' : 'text'}
        list={camp.suggeriments.length ? 'l-' + camp.nom : undefined}
        inputmode={tipus === 'number' ? 'numeric' : tipus === 'decimal' ? 'decimal' : undefined}
        class:iban={tipus === 'iban'}
        autocomplete="off"
        value={valor === null || valor === undefined ? '' : String(valor)}
        oninput={(e) => (valor = e.currentTarget.value)}
        aria-invalid={!!error}
      />
      {#if camp.suggeriments.length}<datalist id={'l-' + camp.nom}>{#each camp.suggeriments as x}<option value={x}></option>{/each}</datalist>{/if}
    {/if}
  </Camp>
{/if}

<style>
  .marques { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 6px 16px; margin: 6px 0; }
  .etiqueta-camp { font-weight: 700; display: block; margin-bottom: 6px; }
  .iban { font-variant-numeric: tabular-nums; letter-spacing: .03em; }
  .triada { margin: 0; min-height: 44px; display: flex; align-items: center; gap: 12px; }
  .trobades { list-style: none; padding: 0; margin: -8px 0 18px; display: flex; flex-wrap: wrap; gap: 8px; }
</style>
