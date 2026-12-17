<script lang="ts">
  // L'horari de la setmana: un curs, i si es vol, només un professor/a o una aula
  import { api, comError, type Horari } from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../../lib/rutes.svelte';

  let cursos = $state<[number, string][]>([]);
  let professors = $state<[number, string][]>([]);
  let aules = $state<[number, string][]>([]);
  let h = $state<Horari | null>(null);
  let curs = $state<number | null>(null);
  let error = $state('');

  Promise.all([api.opcionsRef('cursos'), api.opcionsRef('professors'), api.opcionsRef('aules'), api.cursActual()]).then(([c, p, a, actual]) => {
    cursos = c; professors = p; aules = a;
    curs = ruta.params.curs ? Number(ruta.params.curs) : actual;
  });

  const prof = $derived(ruta.params.professor ? Number(ruta.params.professor) : null);
  const aula = $derived(ruta.params.aula ? Number(ruta.params.aula) : null);
  $effect(() => {
    if (ruta.params.curs) curs = Number(ruta.params.curs);
  });
  $effect(() => {
    if (curs === null && !cursos.length) return;
    api.horari(curs, prof, aula).then((r) => (h = r)).catch((x) => (error = comError(x).missatge));
  });

  const ves = (canvi: Record<string, number | string | undefined>) =>
    vesA('horari', { curs: curs ?? undefined, professor: prof ?? undefined, aula: aula ?? undefined, ...canvi });
</script>

<div class="cap-pagina"><h1>{t('menu.horari')}</h1></div>
{#if error}<div class="avis error" role="alert">{error}</div>{/if}

<div class="barra-filtres">
  <select aria-label={t('camp.curs_id')} value={curs ? String(curs) : ''} onchange={(e) => ves({ curs: e.currentTarget.value })}>
    {#each cursos as [k, v]}<option value={String(k)}>{v}</option>{/each}
  </select>
  <select aria-label={t('ent1.professors')} value={prof ? String(prof) : ''} onchange={(e) => ves({ professor: e.currentTarget.value || undefined })}>
    <option value="">{t('filtre.tot_professorat')}</option>
    {#each professors as [k, v]}<option value={String(k)}>{v}</option>{/each}
  </select>
  <select aria-label={t('ent1.aules')} value={aula ? String(aula) : ''} onchange={(e) => ves({ aula: e.currentTarget.value || undefined })}>
    <option value="">{t('filtre.totes_aules')}</option>
    {#each aules as [k, v]}<option value={String(k)}>{v}</option>{/each}
  </select>
</div>

{#if !cursos.length}
  <p class="buit">{t('inici.sense_curs')}</p>
{:else if h}
  <div class="setmana">
    {#each h.dies as [, nom, sessions]}
      <section class="dia" aria-label={nom}>
        <h2>{nom}</h2>
        {#each sessions as s}
          <a class="sessio" href={enllac('fila', { e: 'grups', id: s.grup_id })}>
            <span class="hora">{s.hora_inici}–{s.hora_fi}</span>
            <strong>{s.assignatura}</strong>
            <span>{s.grup}</span>
            {#if s.professor || s.aula}<small>{[s.professor, s.aula].filter(Boolean).join(', ')}</small>{/if}
          </a>
        {/each}
      </section>
    {/each}
  </div>
  {#if h.buit}<p class="buit petit">{t('horari.buit')}</p>{/if}
{/if}

<style>
  .setmana { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 12px; margin-bottom: 18px; }
  .dia { background: var(--superficie); border: 1px solid var(--linia); border-radius: var(--radi); padding: 12px; min-height: 120px; }
  .dia h2 { font-size: 1rem; margin: 0 0 10px; padding-bottom: 8px; border-bottom: 2px solid var(--nit); }
  .sessio { display: flex; flex-direction: column; gap: 1px; text-decoration: none; padding: 8px 10px; border-radius: var(--radi-petit); border-left: 4px solid var(--llauto); background: var(--paper); margin-bottom: 8px; }
  .sessio:hover { background: var(--llauto-clar); }
  .hora { font-variant-numeric: tabular-nums; font-weight: 700; font-size: .9375rem; }
  .sessio small { color: var(--suau); }
  .petit { padding: 16px; }
</style>
