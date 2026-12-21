<script lang="ts">
  // La fitxa d'una entitat genèrica: les dades, les llistes que en pengen (períodes d'un curs, horari d'un grup…) i el que se'n pot fer
  import { api, comError, type Esquema, type Fila } from '../lib/api';
  import { t, valorLlegible } from '../lib/i18n.svelte';
  import { enllacFitxa, pareDe } from '../lib/molles';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { confirma } from '../lib/dialeg';
  import { avisa, avisaDesfer, pot } from '../lib/sessio.svelte';
  import AccionsFila from '../components/AccionsFila.svelte';
  import SeccioFila from '../components/SeccioFila.svelte';

  let { entitat, id }: { entitat: string; id: number } = $props();

  let esquema = $state<Esquema | null>(null);
  let fila = $state<Fila | null>(null);
  let fills = $state<{ entitat: string; camp: string; titol: string; esquema: Esquema; files: Fila[] }[]>([]);
  let error = $state('');

  async function carrega() {
    error = '';
    try {
      const [e, f] = await Promise.all([api.esquema(entitat), api.fila(entitat, id)]);
      esquema = e;
      fila = f;
      fills = await Promise.all(
        e.fills.map(async ([fe, camp, titol]) => ({
          entitat: fe,
          camp,
          titol,
          esquema: await api.esquema(fe),
          files: (await api.llista(fe, { pare: [camp, id], totes: true })).files,
        })),
      );
    } catch (x) {
      error = comError(x).missatge;
    }
  }
  $effect(() => {
    entitat; id;
    carrega();
  });

  const molla = $derived(esquema && fila ? pareDe(esquema, fila) : null);

  async function elimina() {
    if (!(await confirma(t('app.confirma_elimina')))) return;
    // Si penja d'una altra fitxa (una entrega de la seua loteria…), es torna a eixa fitxa
    const pareFila = esquema && fila ? pareDe(esquema, fila) : null;
    try {
      await api.eliminaFila(entitat, id);
      avisaDesfer(t('eliminat'));
      if (pareFila) location.hash = pareFila.href.replace(/^#/, '');
      else vesA('llista', { e: entitat });
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function eliminaFill(fe: string, fid: number) {
    if (!(await confirma(t('app.confirma_elimina')))) return;
    try {
      await api.eliminaFila(fe, fid);
      avisaDesfer(t('eliminat'));
      carrega();
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  // El títol: el primer camp de la llista que no siga la fitxa de la qual penja (eixa ja ix a les molles de dalt)
  const titol = $derived.by(() => {
    if (!fila || !esquema) return '';
    if (esquema.persona) return String(fila._persona ?? '');
    const pares = esquema.pares.map(([, c]) => c);
    const candidats = esquema.camps.filter((c) => c.llista && !pares.includes(c.nom));
    for (const c of candidats) {
      const v = valorLlegible(fila, c);
      if (v) return v;
    }
    return valorLlegible(fila, esquema.camps.find((c) => c.llista) ?? esquema.camps[0]);
  });
  const camps = $derived(esquema ? esquema.camps.filter((c) => !(esquema!.persona && c.nom === 'persona_id')) : []);
  // Les llistes de dins són curtes: només les columnes que diuen alguna cosa
  const columnesFill = (f: { esquema: Esquema; camp: string }) =>
    f.esquema.camps.filter((c) => c.llista && c.nom !== f.camp && !(f.esquema.persona && c.nom === 'persona_id'));
</script>

{#if error}<div class="avis error" role="alert">{error}</div>{/if}
{#if esquema && fila}
  <div class="cap-pagina">
    <div>
      <p class="tornar"><a href={enllac('llista', { e: entitat })}>{esquema.titol}</a>{#if molla}{' › '}<a href={molla.href}>{molla.text}</a>{/if}</p>
      <h1>{titol}</h1>
      <p class="subtitol">{esquema.titol1}{#if fila.estat === 'baixa' || fila.estat === 'tancat'}<span class="baixa">{valorLlegible(fila, { nom: 'estat', tipus: { tipus: 'select' } })}</span>{/if}{#if fila.actual === 1}<span class="actual">{t('app.curs_actual')}</span>{/if}</p>
    </div>
    <div class="accions">
      {#if entitat === 'cursos' && pot('escola.edit')}<a class="boto" href={enllac('passa-curs', { curs: id })}>{t('passa.boto')}</a>{/if}
      {#if entitat === 'cursos'}<a class="boto secundari" href={enllac('butlletins', { curs: id })}>{t('menu.butlletins')}</a>{/if}
      {#if entitat === 'grups' && pot('escola.notes')}<a class="boto secundari" href={enllac('notes', { grup: id })}>{t('menu.notes')}</a>{/if}
      <AccionsFila {entitat} {fila} recarrega={carrega} />
      {#if esquema.pot_editar && !esquema.nomes_lectura}
        <a class="boto" href={enllac('fila-form', { e: entitat, id })}>{t('edita')}</a>
        <button class="perill" onclick={elimina}>{t('elimina')}</button>
      {/if}
    </div>
  </div>

  <div class="fitxa">
    <section class="superficie dades" aria-label={t('fitxa.dades')}>
      <dl>
        {#if esquema.persona}
          <dt>{t('ent1.persones')}</dt>
          <dd><a href={enllac('persona', { id: Number(fila.persona_id) })}>{fila._persona}</a></dd>
        {/if}
        {#each esquema.extres as [n, et]}
          {#if fila[n] !== null && fila[n] !== ''}<dt>{et}</dt><dd>{fila[n]}</dd>{/if}
        {/each}
        {#each camps as c}
          {const v = $derived(valorLlegible(fila, c))}
          {#if v || c.req}
            <dt>{c.etiqueta}</dt>
            <dd class={{ llarg: c.tipus.tipus === 'textarea' }}>
              {#if c.tipus.tipus === 'ref' && fila[c.nom] !== null && fila[c.nom] !== undefined}
                <a href={enllacFitxa(c.tipus.valor, Number(fila[c.nom]))}>{v}</a>
              {:else}{v || '—'}{/if}
            </dd>
          {/if}
        {/each}
      </dl>
    </section>

    <SeccioFila {entitat} {fila} />

    {#each fills as f}
      <section class="superficie fill" aria-labelledby="fill-{f.entitat}">
        <div class="cap-fill">
          <h2 id="fill-{f.entitat}">{f.titol} <span class="compte">{f.files.length}</span></h2>
          {#if f.esquema.pot_editar && !f.esquema.nomes_lectura && !(entitat === 'remeses')}
            <a class="boto secundari" href={enllac('fila-form', { e: f.entitat, ['f_' + f.camp]: id, torna_e: entitat, torna_id: id })}>{t('afegeix')}</a>
          {/if}
        </div>
        {#if f.files.length}
          <table class="taula">
            <thead><tr>{#if f.esquema.persona}<th>{t('camp.nom')}</th>{/if}{#each columnesFill(f) as c}<th class={{ num: c.euros }}>{c.etiqueta}</th>{/each}{#each f.esquema.extres as [, et]}<th>{et}</th>{/each}{#if f.esquema.pot_editar && entitat !== 'remeses'}<th><span class="amagat">{t('app.accions')}</span></th>{/if}</tr></thead>
            <tbody>
              {#each f.files as r}
                <tr onclick={() => vesA('fila', { e: f.entitat, id: Number(r.id) })}>
                  {#if f.esquema.persona}<td><a href={enllac('fila', { e: f.entitat, id: Number(r.id) })}>{r._persona}</a></td>{/if}
                  {#each columnesFill(f) as c, i}
                    <td class={{ num: c.euros }}>{#if i === 0 && !f.esquema.persona}<a href={enllac('fila', { e: f.entitat, id: Number(r.id) })}>{valorLlegible(r, c) || '—'}</a>{:else}{valorLlegible(r, c)}{/if}</td>
                  {/each}
                  {#each f.esquema.extres as [n]}<td>{r[n] ?? ''}</td>{/each}
                  {#if f.esquema.pot_editar && entitat !== 'remeses'}
                    <td class="curt"><button class="enllac" onclick={(e) => { e.stopPropagation(); eliminaFill(f.entitat, Number(r.id)); }}>{t('elimina')}</button></td>
                  {/if}
                </tr>
              {/each}
            </tbody>
          </table>
        {:else}
          <p class="suau buit-fill">{t('app.encara_cap', f.esquema.titol1.toLowerCase())}</p>
        {/if}
      </section>
    {/each}
  </div>
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .subtitol { display: flex; gap: 12px; align-items: center; color: var(--suau); margin: 6px 0 0; }
  .baixa { color: var(--alerta); font-weight: 700; }
  .actual { border: 1.5px solid var(--llauto); background: var(--llauto-clar); color: var(--tinta); border-radius: 999px; padding: 0 10px; font-weight: 700; font-size: .875rem; }
  .fitxa { display: grid; gap: 20px; max-width: 980px; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 10px 22px; margin: 0; }
  dt { color: var(--suau); }
  dd { margin: 0; overflow-wrap: anywhere; }
  dd.llarg { white-space: pre-line; }
  .cap-fill { display: flex; justify-content: space-between; align-items: center; gap: 12px; margin-bottom: 12px; }
  .cap-fill h2 { margin: 0; }
  .compte { font-size: .875rem; color: var(--suau); font-weight: 400; margin-left: 6px; }
  .fill .taula { border-radius: var(--radi-petit); }
  .buit-fill { margin: 0; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .accions { flex-wrap: wrap; }
  .amagat { position: absolute; left: -9999px; }
  @media (max-width: 600px) { dl { grid-template-columns: 1fr; gap: 2px; } dd { margin-bottom: 10px; } }
</style>
