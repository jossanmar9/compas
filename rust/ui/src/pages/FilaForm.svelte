<script lang="ts">
  // Formulari genèric: els camps de l'esquema, amb els valors per defecte o els que vénen de la fitxa d'on s'ha vingut
  import { api, comError, type Esquema, type Fila } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { pareDe, enllacFitxa } from '../lib/molles';
  import { enllac, ruta, vesA } from '../lib/rutes.svelte';
  import { avisa } from '../lib/sessio.svelte';
  import CampEntitat from '../components/CampEntitat.svelte';

  let { entitat, id }: { entitat: string; id: number | null } = $props();

  let esquema = $state<Esquema | null>(null);
  let valors = $state<Fila>({});
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  const torna = $derived(ruta.params.torna_e ? { e: ruta.params.torna_e, id: Number(ruta.params.torna_id) } : null);

  $effect(() => {
    const e = entitat;
    const params = { ...ruta.params };
    (async () => {
      try {
        const es = await api.esquema(e);
        if (id) {
          valors = await api.fila(e, id);
        } else {
          const v: Fila = {};
          for (const c of es.camps) v[c.nom] = params['f_' + c.nom] !== undefined ? (c.tipus.tipus === 'ref' ? Number(params['f_' + c.nom]) : params['f_' + c.nom]) : c.defecte;
          valors = v;
        }
        esquema = es;
      } catch (x) {
        error = comError(x);
      }
    })();
  });

  async function envia(ev: SubmitEvent) {
    ev.preventDefault();
    if (!esquema) return;
    error = null;
    const dades: Fila = {};
    for (const c of esquema.camps) dades[c.nom] = valors[c.nom] ?? null;
    try {
      const nou = await api.desaFila(entitat, id, dades);
      // El fitxer d'un document es desa després, quan el document ja existeix
      for (const c of esquema.camps) {
        const v = valors[c.nom];
        if (c.tipus.tipus === 'fitxer' && typeof v === 'string' && v) {
          try {
            await api.desaFitxerDocument(nou, v);
          } catch (x) {
            // El document s'ha desat, però el fitxer no: es diu i es torna a la fitxa
            avisa(comError(x).missatge, 'error');
            vesA('fila', { e: entitat, id: nou });
            return;
          }
        }
      }
      avisa(id ? t('desat') : t('app.creada'));
      if (torna) location.hash = enllacFitxa(torna.e, torna.id).replace(/^#/, '');
      else vesA('fila', { e: entitat, id: nou });
    } catch (x) {
      error = comError(x);
      if (error.camp) document.getElementById('c-' + error.camp)?.focus();
    }
  }

  const cancel = $derived(torna ? enllacFitxa(torna.e, torna.id) : id ? enllac('fila', { e: entitat, id }) : enllac('llista', { e: entitat }));
  const molla = $derived(esquema ? pareDe(esquema, valors) : null);
  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

{#if esquema}
  <div class="cap-pagina">
    <div>
      <p class="tornar"><a href={enllac('llista', { e: entitat })}>{esquema.titol}</a>{#if molla}{' › '}<a href={molla.href}>{molla.text}</a>{/if}</p>
      <p class="mena">{id ? t('app.edicio') : t('app.registre_nou')}</p>
      <h1>{esquema.titol1}</h1>
    </div>
  </div>
  {#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}
  <form onsubmit={envia} novalidate class="superficie">
    <div class="fila-camps">
      {#each esquema.camps.filter((c) => c.tipus.tipus !== 'textarea') as c (c.nom)}
        <CampEntitat camp={c} bind:valor={valors[c.nom]} nom={String(valors[c.nom + '_nom'] ?? (c.tipus.tipus === 'fitxer' ? valors.fitxer_nom ?? '' : valors._persona ?? ''))} error={err(c.nom)} />
      {/each}
    </div>
    {#each esquema.camps.filter((c) => c.tipus.tipus === 'textarea') as c (c.nom)}
      <CampEntitat camp={c} bind:valor={valors[c.nom]} error={err(c.nom)} />
    {/each}
    <div class="botons">
      <button>{t('desa')}</button>
      <a class="boto secundari" href={cancel}>{t('cancel·la')}</a>
    </div>
  </form>
{:else if error}
  <div class="avis error" role="alert">{error.missatge}</div>
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .mena { margin: 0; color: var(--suau); font-size: .875rem; }
  form { max-width: 880px; }
  .botons { display: flex; gap: 12px; margin-top: 12px; flex-wrap: wrap; }
</style>
