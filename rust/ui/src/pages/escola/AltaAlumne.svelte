<script lang="ts">
  // Alta d'un alumne en una sola pantalla: les seues dades, la família (si és menor) i els grups del curs actual
  import { api, comError, type DadesAlta, type PreparaAlta } from '../../lib/api';
  import { dataLlegible, deNom, t } from '../../lib/i18n.svelte';
  import { enllac, ruta, vesA } from '../../lib/rutes.svelte';
  import { avisa } from '../../lib/sessio.svelte';
  import Camp from '../../components/Camp.svelte';

  let prep = $state<PreparaAlta | null>(null);
  let d = $state<DadesAlta>({
    persona_id: null,
    alumne: { consentiment_imatge: 'pendent' },
    nia: '',
    tutor_mode: 'nova',
    tutor_id: null,
    tutor: {},
    relacio: 'mare',
    mateixa_casa: true,
    grups: [],
    data_alta: new Date().toISOString().slice(0, 10),
  });
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  let titol1 = $state('');
  // Triar una persona que ja és a Compàs (per a la família)
  let cerca = $state('');
  let trobades = $state<{ id: number; nom: string }[]>([]);
  let nomTutor = $state('');

  $effect(() => {
    const p = ruta.params.persona ? Number(ruta.params.persona) : null;
    d.persona_id = p;
    api.esquema('alumnes').then((e) => (titol1 = e.titol1));
    api.preparaAlta(p).then((r) => {
      if (r.ja_alumne) {
        avisa(t('altaal.ja_alumne', r.persona?.nom ?? ''));
        vesA('fila', { e: 'alumnes', id: r.ja_alumne });
        return;
      }
      prep = r;
      if (r.persona && (edat(r.persona_naixement) ?? 0) >= 18) d.tutor_mode = 'cap';
    }).catch((x) => (error = comError(x)));
  });

  function edat(n: string | null | undefined): number | null {
    if (!n || !/^\d{4}-\d{2}-\d{2}$/.test(n)) return null;
    const a = new Date(), b = new Date(n);
    let e = a.getFullYear() - b.getFullYear();
    if (a.getMonth() < b.getMonth() || (a.getMonth() === b.getMonth() && a.getDate() < b.getDate())) e--;
    return e;
  }
  const naixement = $derived(prep?.persona ? prep.persona_naixement : d.alumne.data_naixement);
  const major = $derived((edat(naixement) ?? 0) >= 18);
  $effect(() => {
    if (!major && d.tutor_mode === 'cap') d.tutor_mode = 'nova';
  });

  let temps: ReturnType<typeof setTimeout> | undefined;
  function busca() {
    clearTimeout(temps);
    temps = setTimeout(async () => {
      trobades = cerca.trim() ? (await api.persones({ cerca, filtre: 'tots' })).files.slice(0, 8).map((p) => ({ id: p.id!, nom: p.nom_complet })) : [];
    }, 150);
  }

  const perAssignatura = $derived.by(() => {
    const m = new Map<string, NonNullable<typeof prep>['grups']>();
    for (const g of prep?.grups ?? []) m.set(g.assignatura, [...(m.get(g.assignatura) ?? []), g]);
    return [...m.entries()];
  });

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    try {
      const r = await api.altaAlumne($state.snapshot(d));
      avisa(r.missatge);
      vesA('fila', { e: 'alumnes', id: r.alumne_id });
    } catch (x) {
      error = comError(x);
      const camp = error.camp && !error.camp.startsWith('duplicada') ? document.querySelector<HTMLElement>('[aria-invalid="true"], .error-camp') : null;
      if (camp) camp.scrollIntoView({ block: 'center' });
      else window.scrollTo({ top: 0, behavior: 'smooth' });
    }
  }

  const duplicada = $derived(error?.camp?.startsWith('duplicada:') ? Number(error.camp.split(':')[1]) : null);
  const errA = (c: string) => (error?.camp === 'alumne.' + c ? error.missatge : '');
  const errT = (c: string) => (error?.camp === 'tutor.' + c ? error.missatge : '');
</script>

<div class="cap-pagina">
  <div>
    <p class="tornar"><a href={enllac('llista', { e: 'alumnes' })}>{t('ent.alumnes')}</a></p>
    <h1>{t('altaal.titol', deNom((titol1 || t('ent1.alumnes')).toLowerCase()))}</h1>
  </div>
</div>

{#if error && (!error.camp || duplicada)}
  <div class="avis error" role="alert">
    <p>{error.missatge}</p>
    {#if duplicada}<p><a class="boto secundari" href={enllac('alta-alumne', { persona: duplicada })}>{t('altaal.usa_existent')}</a></p>{/if}
  </div>
{/if}

{#if prep}
  <p class="intro">{t('altaal.intro')}</p>
  <form onsubmit={envia} novalidate>
    <fieldset class="bloc superficie">
      <legend><span class="pas" aria-hidden="true">1</span> {t('altaal.alumne')}</legend>
      {#if prep.persona}
        <p class="triada"><strong>{prep.persona.nom}</strong> {#if prep.persona_naixement}<span class="suau">{dataLlegible(prep.persona_naixement)}</span>{/if}</p>
      {:else}
        <div class="fila-camps">
          <Camp id="a-nom" etiqueta={t('camp.nom')} obligatori error={errA('nom')}><input id="a-nom" bind:value={d.alumne.nom} autocomplete="off" /></Camp>
          <Camp id="a-cognoms" etiqueta={t('camp.cognoms')} obligatori error={errA('cognoms')}><input id="a-cognoms" bind:value={d.alumne.cognoms} autocomplete="off" /></Camp>
          <Camp id="a-naix" etiqueta={t('camp.data_naixement')} obligatori error={errA('data_naixement')}><input id="a-naix" type="date" bind:value={d.alumne.data_naixement} /></Camp>
          <Camp id="a-doc" etiqueta={t('camp.document')} obligatori={major} error={errA('document')}><input id="a-doc" bind:value={d.alumne.document} /></Camp>
          <Camp id="a-tel" etiqueta={t('camp.telefon')} obligatori={major} error={errA('telefon')}><input id="a-tel" type="tel" bind:value={d.alumne.telefon} /></Camp>
          <Camp id="a-email" etiqueta={t('camp.email')} error={errA('email')}><input id="a-email" type="email" bind:value={d.alumne.email} /></Camp>
          <Camp id="a-adreca" etiqueta={t('camp.adreca')}><input id="a-adreca" bind:value={d.alumne.adreca} /></Camp>
          <Camp id="a-cp" etiqueta={t('camp.codi_postal')}><input id="a-cp" inputmode="numeric" bind:value={d.alumne.codi_postal} /></Camp>
          <Camp id="a-pob" etiqueta={t('camp.poblacio')}><input id="a-pob" bind:value={d.alumne.poblacio} /></Camp>
          <Camp id="a-img" etiqueta={t('camp.consentiment_imatge')} ajuda={t('ajuda.consentiment')}>
            <select id="a-img" bind:value={d.alumne.consentiment_imatge}>
              {#each ['pendent', 'autoritza', 'no_autoritza'] as o}<option value={o}>{t('opt.' + o)}</option>{/each}
            </select>
          </Camp>
        </div>
      {/if}
      <div class="fila-camps curt">
        <Camp id="a-nia" etiqueta={t('camp.nia')} ajuda={t('ajuda.nia')} error={error?.camp === 'nia' ? error.missatge : ''}>
          <input id="a-nia" bind:value={d.nia} inputmode="numeric" maxlength="7" />
        </Camp>
      </div>
    </fieldset>

    <fieldset class="bloc superficie">
      <legend><span class="pas" aria-hidden="true">2</span> {t('altaal.tutor')}</legend>
      {#if major}<p class="suau">{t('altaal.major_opcional')}</p>{/if}
      <div class="modes" role="radiogroup" aria-label={t('altaal.tutor')}>
        <label class="check"><input type="radio" bind:group={d.tutor_mode} value="nova" /> {t('altaal.tutor_nou')}</label>
        <label class="check"><input type="radio" bind:group={d.tutor_mode} value="existent" /> {t('altaal.tutor_existent')}</label>
        {#if major}<label class="check"><input type="radio" bind:group={d.tutor_mode} value="cap" /> {t('altaal.tutor_cap')}</label>{/if}
      </div>
      {#if d.tutor_mode !== 'cap'}
        <div class="fila-camps curt">
          <Camp id="t-rel" etiqueta={t('camp.tipus_relacio')}>
            <select id="t-rel" bind:value={d.relacio}>
              {#each ['mare', 'pare', 'tutor_legal', 'altre'] as o}<option value={o}>{t('opt.' + o)}</option>{/each}
            </select>
          </Camp>
        </div>
      {/if}
      {#if d.tutor_mode === 'existent'}
        {#if d.tutor_id}
          <p class="triada"><strong>{nomTutor}</strong> <button type="button" class="enllac" onclick={() => { d.tutor_id = null; nomTutor = ''; }}>{t('app.canvia')}</button></p>
        {:else}
          <Camp id="t-cerca" etiqueta={t('altaal.tria_persona')} obligatori error={error?.camp === 'tutor_id' ? error.missatge : ''}>
            <input id="t-cerca" type="search" bind:value={cerca} oninput={busca} placeholder={t('app.cerca_persona')} autocomplete="off" />
          </Camp>
          {#if trobades.length}
            <ul class="trobades">
              {#each trobades as o}<li><button type="button" class="secundari" onclick={() => { d.tutor_id = o.id; nomTutor = o.nom; trobades = []; cerca = ''; }}>{o.nom}</button></li>{/each}
            </ul>
          {/if}
        {/if}
      {:else if d.tutor_mode === 'nova'}
        <div class="fila-camps">
          <Camp id="t-nom" etiqueta={t('camp.nom')} obligatori error={errT('nom')}><input id="t-nom" bind:value={d.tutor.nom} autocomplete="off" /></Camp>
          <Camp id="t-cognoms" etiqueta={t('camp.cognoms')} obligatori error={errT('cognoms')}><input id="t-cognoms" bind:value={d.tutor.cognoms} autocomplete="off" /></Camp>
          <Camp id="t-naix" etiqueta={t('camp.data_naixement')} obligatori error={errT('data_naixement')}><input id="t-naix" type="date" bind:value={d.tutor.data_naixement} /></Camp>
          <Camp id="t-doc" etiqueta={t('camp.document')} obligatori error={errT('document')}><input id="t-doc" bind:value={d.tutor.document} /></Camp>
          <Camp id="t-tel" etiqueta={t('camp.telefon')} obligatori error={errT('telefon')}><input id="t-tel" type="tel" bind:value={d.tutor.telefon} /></Camp>
          <Camp id="t-email" etiqueta={t('camp.email')} error={errT('email')}><input id="t-email" type="email" bind:value={d.tutor.email} /></Camp>
        </div>
        <label class="check"><input type="checkbox" bind:checked={d.mateixa_casa} /> {t('altaal.mateixa_casa')}</label>
      {/if}
    </fieldset>

    <fieldset class="bloc superficie">
      <legend><span class="pas" aria-hidden="true">3</span> {prep.curs ? t('altaal.grups', prep.curs.nom) : t('altaal.grups_sense_curs')}</legend>
      {#if !prep.curs}
        <p class="suau">{t('inici.sense_curs')}</p>
      {:else if !prep.grups.length}
        <p class="suau">{t('altaal.sense_grups')}</p>
      {:else}
        <p class="suau">{t('altaal.grups_ajuda')}</p>
        <div class="grups">
          {#each perAssignatura as [assig, grups]}
            <div class="assignatura">
              <strong>{assig}</strong>
              {#each grups as g}
                <label class="check">
                  <input type="checkbox" bind:group={d.grups} value={g.id} />
                  <span>{g.nom} <small>{[g.horari.map(([dia, h]) => t('dia_curt.' + dia) + ' ' + h).join(', '), t('altaal.n_alumnes', g.alumnes)].filter(Boolean).join('. ')}</small></span>
                </label>
              {/each}
            </div>
          {/each}
        </div>
      {/if}
      <div class="fila-camps data">
        <Camp id="data-alta" etiqueta={t('camp.data_alta')}><input id="data-alta" type="date" bind:value={d.data_alta} /></Camp>
      </div>
    </fieldset>

    <div class="botons">
      <button>{t('altaal.desa')}</button>
      <a class="boto secundari" href={prep.persona ? enllac('persona', { id: prep.persona.id }) : enllac('llista', { e: 'alumnes' })}>{t('cancel·la')}</a>
    </div>
  </form>
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .intro { color: var(--suau); }
  form { max-width: 900px; display: grid; gap: 18px; }
  .bloc { margin: 0; }
  legend { font-size: 1.1875rem; font-weight: 700; display: flex; align-items: center; gap: 10px; padding: 0; margin-bottom: 14px; float: left; width: 100%; }
  legend + * { clear: both; }
  .pas { display: inline-grid; place-items: center; width: 30px; height: 30px; border-radius: 50%; background: var(--nit); color: #fff; font-size: .9375rem; }
  .triada { display: flex; gap: 12px; align-items: center; font-size: 1.0625rem; }
  .modes { display: flex; flex-wrap: wrap; gap: 10px 24px; margin-bottom: 16px; }
  .trobades { list-style: none; padding: 0; margin: -8px 0 18px; display: flex; flex-wrap: wrap; gap: 8px; }
  .grups { display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 14px; margin-bottom: 14px; }
  .assignatura { display: grid; gap: 8px; align-content: start; padding: 10px 12px; border: 1px solid var(--linia); border-radius: var(--radi-petit); }
  .assignatura small { color: var(--suau); display: block; }
  .data, .curt { max-width: 300px; }
  .botons { display: flex; gap: 12px; flex-wrap: wrap; }
</style>
