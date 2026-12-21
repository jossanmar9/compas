<script lang="ts">
  // Repertori: el catàleg de l'arxiu musical amb filtres, ordre, CSV i impressió (per pàgines si és molt gran)
  import { api, comError, type FiltreRepertori, type Repertori } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../lib/rutes.svelte';
  import { descarrega } from '../lib/descarrega';
  import { pot } from '../lib/sessio.svelte';

  const PER_PAGINA = 100;
  let r = $state<Repertori | null>(null);
  let error = $state('');
  let cerca = $state(ruta.params.q ?? '');
  let temps: ReturnType<typeof setTimeout> | undefined;

  const filtre = $derived<FiltreRepertori>({
    q: ruta.params.q ?? '',
    tipus: ruta.params.tipus ?? '',
    agrupacio: ruta.params.agrupacio ?? '',
    estat: ruta.params.estat ?? '',
    dig: ruta.params.dig ?? '',
    ordre: ruta.params.ordre ?? 'titol',
  });
  const pag = $derived(Math.max(1, Number(ruta.params.p ?? 1)));
  const totes = $derived(ruta.params.tot === '1');

  $effect(() => {
    const f = filtre;
    api.repertori(f).then((x) => (r = x)).catch((x) => (error = comError(x).missatge));
  });

  function canvia(k: keyof FiltreRepertori, v: string) {
    vesA('repertori', { ...filtre, [k]: v });
  }
  function busca() {
    clearTimeout(temps);
    temps = setTimeout(() => canvia('q', cerca.trim()), 250);
  }
  const filtrat = $derived(!!(filtre.q || filtre.tipus || filtre.agrupacio || filtre.estat || filtre.dig));
  const pagines = $derived(r ? Math.ceil(r.obres.length / PER_PAGINA) : 0);
  const mostrades = $derived(r ? (totes || pagines <= 1 ? r.obres : r.obres.slice((pag - 1) * PER_PAGINA, pag * PER_PAGINA)) : []);
  const ordres = ['titol', 'compositor', 'numero', 'tipus', 'ubicacio'];
  const etOrdre = (o: string) => t(o === 'numero' ? 'camp.numero_arxiu' : o === 'tipus' ? 'rep.tipus_obra' : 'camp.' + o);
</script>

<div class="cap-pagina">
  <h1>{t('menu.repertori')}</h1>
  <div class="accions">
    {#if r?.pot_editar}<a class="boto" href={enllac('fila-form', { e: 'obres' })}>+ {t('rep.nova')}</a>{/if}
    {#if r?.pot_editar && pot('persones.edit')}<a class="boto secundari" href={enllac('importa')}>{t('rep.importa')}</a>{/if}
    <a class="boto secundari" href={enllac('llista', { e: 'tipus_obres' })}>{t('ent.tipus_obres')}</a>
    <button class="secundari" onclick={() => descarrega((d) => api.csvRepertori(filtre, d))}>{t('exporta_csv')}</button>
    <a class="boto secundari" href={enllac('imprimeix', { doc: 'repertori', ...filtre })}>{t('llist.imprimeix')}</a>
  </div>
</div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

{#if r}
  <form class="filtres superficie" role="search" aria-label={t('cerca.filtres')} onsubmit={(e) => { e.preventDefault(); canvia('q', cerca.trim()); }}>
    <input type="search" bind:value={cerca} oninput={busca} placeholder={t('rep.cerca')} aria-label={t('rep.cerca')} />
    <select value={filtre.tipus} onchange={(e) => canvia('tipus', e.currentTarget.value)} aria-label={t('rep.tots_tipus')}>
      <option value="">{t('rep.tots_tipus')}</option>{#each r.tipus as [k, v]}<option value={k}>{v}</option>{/each}
    </select>
    <select value={filtre.agrupacio} onchange={(e) => canvia('agrupacio', e.currentTarget.value)} aria-label={t('rep.totes_agrupacions')}>
      <option value="">{t('rep.totes_agrupacions')}</option>{#each r.agrupacions as [k, v]}<option value={k}>{v}</option>{/each}
    </select>
    <select value={filtre.estat} onchange={(e) => canvia('estat', e.currentTarget.value)} aria-label={t('rep.tots_estats')}>
      <option value="">{t('rep.tots_estats')}</option>{#each r.estats as [k, v]}<option value={k}>{v}</option>{/each}
    </select>
    <select value={filtre.dig} onchange={(e) => canvia('dig', e.currentTarget.value)} aria-label={t('rep.digitalitzades_totes')}>
      <option value="">{t('rep.digitalitzades_totes')}</option>
      <option value="1">{t('rep.digitalitzades')}</option>
      <option value="0">{t('rep.no_digitalitzades')}</option>
    </select>
    <label class="ordre">{t('rep.ordena')}
      <select value={filtre.ordre} onchange={(e) => canvia('ordre', e.currentTarget.value)}>
        {#each ordres as o}<option value={o}>{etOrdre(o)}</option>{/each}
      </select>
    </label>
    {#if filtrat}<a class="boto secundari" href={enllac('repertori')} onclick={() => (cerca = '')}>{t('rep.neteja')}</a>{/if}
  </form>

  <div class="xifres">
    <a class="superficie" href={enllac('repertori')}><strong>{r.total}</strong><span>{t('rep.obres')}</span></a>
    {#if filtrat}<div class="superficie"><strong>{r.obres.length}</strong><span>{t('rep.trobades')}</span></div>{/if}
    <a class="superficie" href={enllac('repertori', { estat: 'incomplet' })}><strong>{r.per_revisar}</strong><span>{t('rep.per_revisar')}</span></a>
    <a class="superficie" href={enllac('repertori', { dig: '1' })}><strong>{r.digitalitzades}</strong><span>{t('rep.digitalitzades')}</span></a>
  </div>

  {#if !r.obres.length}
    <p class="buit">{r.total ? t('rep.cap_trobada') : t('rep.buit')}</p>
  {:else}
    <div class="taula-wrap">
      <table class="taula">
        <thead>
          <tr>
            <th>{t('rep.num')}</th><th>{t('camp.titol')}</th><th>{t('rep.tipus_obra')}</th><th>{t('camp.compositor')}</th>
            <th>{t('camp.agrupacions')}</th><th>{t('camp.ubicacio')}</th><th>{t('camp.estat')}</th><th title={t('camp.digitalitzada')}>{t('rep.dig')}</th>
          </tr>
        </thead>
        <tbody>
          {#each mostrades as o}
            <tr onclick={() => vesA('fila', { e: 'obres', id: o.id })}>
              <td class="arxiu">{o.numero_arxiu ?? ''}</td>
              <td><a href={enllac('fila', { e: 'obres', id: o.id })}>{o.titol}</a>{#if o.observacions} <span title={o.observacions} aria-label={o.observacions}>💬</span>{/if}</td>
              <td>{o.tipus ?? ''}</td>
              <td>{o.compositor ?? ''}{#if o.arranjador}<small class="arr">{t('rep.arr', o.arranjador)}</small>{/if}</td>
              <td>{o.agrupacions ?? ''}</td>
              <td>{o.ubicacio ?? ''}</td>
              <td><span class="estat {o.estat}">{t('opt.' + o.estat)}</span></td>
              <td class="centrat">{o.digitalitzada ? '✔' : ''}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    {#if pagines > 1 && !totes}
      <nav class="pagines" aria-label={t('app.pagines')}>
        {#each Array.from({ length: pagines }, (_, i) => i + 1) as n}
          <a href={enllac('repertori', { ...filtre, p: n })} aria-current={n === pag ? 'page' : undefined}>{n}</a>
        {/each}
        <a class="boto secundari" href={enllac('repertori', { ...filtre, tot: '1' })}>{t('rep.totes', r.obres.length)}</a>
        <small>{t('rep.paginat', PER_PAGINA, PER_PAGINA)}</small>
      </nav>
    {/if}
  {/if}
  <p class="suau">{t('rep.nota')}</p>
{/if}

<style>
  .filtres { display: flex; flex-wrap: wrap; gap: 10px; align-items: center; padding: 14px; margin-bottom: 16px; }
  .filtres input[type='search'] { flex: 1 1 100%; }
  .filtres select { width: auto; flex: 1 1 180px; min-width: 0; }
  .ordre { display: flex; align-items: center; gap: 8px; white-space: nowrap; flex: 1 1 220px; }
  .ordre select { flex: 1; }
  .xifres { display: flex; flex-wrap: wrap; gap: 12px; margin-bottom: 16px; }
  .xifres > * { display: grid; padding: 12px 16px; min-width: 150px; color: inherit; text-decoration: none; }
  .xifres strong { font-size: 1.5rem; }
  .arxiu { font-variant-numeric: tabular-nums; white-space: nowrap; }
  .arr { display: block; }
  .centrat { text-align: center; }
  .estat { border-radius: 999px; padding: 1px 9px; font-size: .8125rem; border: 1px solid var(--linia-forta); white-space: nowrap; }
  .estat.incomplet, .estat.en_revisio { background: var(--avis-fons); color: var(--avis-tinta); border-color: var(--llauto); }
  .estat.retirat { color: var(--suau); }
  .pagines { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin: 12px 0; }
  .pagines a[aria-current='page'] { font-weight: 700; text-decoration: none; }
</style>
