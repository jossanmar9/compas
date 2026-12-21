<script lang="ts">
  // El que penja d'una persona (fitxes de membre, cessions, rebuts, càrrecs, llicències…): només les llistes que tenen alguna fila
  import { api, type Esquema, type Fila } from '../lib/api';
  import { t, valorLlegible } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';

  let { id }: { id: number } = $props();

  // Les mateixes que la fitxa de persona de PHP (les de soci, alumne i professor ja són a «Fitxes»)
  const FILLS: [string, string][] = [
    ['membres', 'persona_id'], ['tutories', 'tutor_id'], ['cessions', 'persona_id'], ['mandats', 'persona_id'], ['rebuts', 'persona_id'],
    ['carrecs', 'persona_id'], ['carrecs_festa', 'persona_id'], ['llicencies', 'persona_id'], ['activitat_inscripcions', 'persona_id'],
    ['entitats_federades', 'persona_id'], ['documents', 'persona_id'], ['uniforme_lliuraments', 'persona_id'],
  ];
  let llistes = $state<{ entitat: string; camp: string; esquema: Esquema; files: Fila[] }[]>([]);

  $effect(() => {
    const p = id;
    Promise.all(
      FILLS.map(async ([e, camp]) => {
        try {
          const [esquema, pag] = await Promise.all([api.esquema(e), api.llista(e, { pare: [camp, p], totes: true })]);
          return { entitat: e, camp, esquema, files: pag.files };
        } catch {
          return null; // sense permís per a veure-ho
        }
      }),
    ).then((r) => (llistes = r.filter((x) => x !== null && x.files.length > 0) as typeof llistes));
  });

  const columnes = (l: { esquema: Esquema; camp: string }) =>
    l.esquema.camps.filter((c) => c.llista && c.nom !== l.camp && c.nom !== 'persona_id').slice(0, 5);
</script>

{#each llistes as l}
  <section class="superficie fill" aria-labelledby="fill-{l.entitat}">
    <h2 id="fill-{l.entitat}">{l.esquema.titol} <span class="compte">{l.files.length}</span></h2>
    <div class="taula-wrap">
      <table class="taula">
        <thead><tr>{#each columnes(l) as c}<th class={{ num: c.euros }}>{c.etiqueta}</th>{/each}</tr></thead>
        <tbody>
          {#each l.files as r}
            <tr onclick={() => vesA('fila', { e: l.entitat, id: Number(r.id) })}>
              {#each columnes(l) as c, i}
                <td class={{ num: c.euros }}>{#if i === 0}<a href={enllac('fila', { e: l.entitat, id: Number(r.id) })}>{valorLlegible(r, c) || '—'}</a>{:else}{valorLlegible(r, c)}{/if}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
{/each}

<style>
  .fill { margin-top: 20px; }
  h2 { margin: 0 0 12px; }
  .compte { font-size: .875rem; color: var(--suau); font-weight: 400; margin-left: 6px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
</style>
