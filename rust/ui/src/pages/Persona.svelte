<script lang="ts">
  // La fitxa d'una persona: les dades, el que li falta i les seues altres fitxes (soci, alumne…)
  import { api, comError, type PersonaFitxa } from '../lib/api';
  import { dataLlegible, t } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { confirma } from '../lib/dialeg';
  import { avisa, avisaDesfer, modul, pot } from '../lib/sessio.svelte';
  import NumeroSoci from '../components/NumeroSoci.svelte';
  import FillsPersona from '../components/FillsPersona.svelte';
  import { descarrega } from '../lib/descarrega';

  let { id }: { id: number } = $props();
  let p = $state<PersonaFitxa | null>(null);
  let error = $state('');

  let cessions = $state<[number, string][]>([]);
  // El que es pot fer amb esta persona sense eixir de la fitxa (segons els permisos i els mòduls)
  const accions = $derived(
    [
      { e: 'membres', clau: 'app.accio_membre', cap: 'agrupacions.edit', m: 'agrupacions' },
      { e: 'cessions', clau: 'app.accio_cessio', cap: 'instruments.edit', m: 'instruments' },
      { e: 'uniforme_lliuraments', clau: 'app.accio_uniforme', cap: 'instruments.edit', m: 'uniformes' },
      { e: 'activitat_inscripcions', clau: 'app.accio_activitat', cap: 'societat.edit', m: 'activitats' },
      { e: 'rebuts', clau: 'app.accio_rebut', cap: 'economia.edit', m: 'economia' },
      { e: 'loteria_entregues', clau: 'app.accio_loteria', cap: 'economia.edit', m: 'loteria' },
      { e: 'carrecs', clau: 'app.accio_carrec', cap: 'societat.edit', m: 'junta' },
      { e: 'llicencies', clau: 'app.accio_llicencia', cap: 'socis.edit', m: 'llicencies' },
      { e: 'professors', clau: 'app.accio_professor', cap: 'escola.edit', m: 'escola' },
    ].filter((a) => pot(a.cap) && modul(a.m) && !(a.e === 'professors' && p?.perfils.some((f) => f.tipus === 'professors'))),
  );
  $effect(() => {
    api.persona(id).then((r) => (p = r)).catch((e) => (error = comError(e).missatge));
    api.cessionsActives(id).then((r) => (cessions = r)).catch(() => (cessions = []));
  });

  async function elimina() {
    if (!(await confirma(t('app.confirma_elimina')))) return;
    try {
      await api.eliminaPersona(id);
      avisaDesfer(t('eliminat'));
      vesA('persones');
    } catch (e) {
      error = comError(e).missatge;
    }
  }

  const soci = $derived(p?.perfils.find((f) => f.tipus === 'socis'));
  const valor = (v: string | null | undefined) => v || '—';
</script>

{#if error}<div class="avis error" role="alert">{error}</div>{/if}
{#if p}
  <div class="cap-pagina">
    <div>
      <p class="tornar"><a href={enllac('persones')}>{t('ent.persones')}</a></p>
      <h1>{p.nom ?? ''} {p.cognoms ?? ''}</h1>
      <p class="subtitol">
        {#if soci}<NumeroSoci numero={soci.detall} baixa={soci.estat === 'baixa'} />{/if}
        {#if p.edat !== null}<span>{t('app.edat', p.edat)}</span>{/if}
        {#if p.categoria}<span>{p.categoria}</span>{/if}
        {#if !p.actiu}<span class="inactiva">{t('app.inactives')}</span>{/if}
      </p>
    </div>
    {#if pot('persones.edit')}
      <div class="accions">
        <a class="boto" href={enllac('persona-form', { id })}>{t('edita')}</a>
        <button class="perill" onclick={elimina}>{t('elimina')}</button>
      </div>
    {/if}
  </div>

  {#if p.falten.length}
    <div class="avis pendent"><p>{t('persona.falten', p.falten.join(', '))}</p></div>
  {/if}

  <div class="fitxa">
    <div class="dades superficie">
      <section>
        <h2>{t('app.contacte')}</h2>
        <dl>
          <dt>{t('camp.telefon')}</dt><dd>{#if p.telefon}<a href="tel:{p.telefon}">{p.telefon}</a>{:else}—{/if}</dd>
          <dt>{t('camp.email')}</dt><dd>{#if p.email}<a href="mailto:{p.email}">{p.email}</a>{:else}—{/if}</dd>
          <dt>{t('camp.document')}</dt><dd>{valor(p.document)}</dd>
          <dt>{t('camp.data_naixement')}</dt><dd>{p.data_naixement ? dataLlegible(p.data_naixement) : '—'}</dd>
        </dl>
      </section>
      <section>
        <h2>{t('app.adreca')}</h2>
        <p class="adreca">
          {#if p.adreca || p.poblacio}
            {p.adreca ?? ''}<br />{[p.codi_postal, p.poblacio].filter(Boolean).join(' ')}{#if p.provincia} ({p.provincia}){/if}
          {:else}—{/if}
        </p>
      </section>
      <section>
        <h2>{t('app.imatge')}</h2>
        <p>{t('opt.' + (p.consentiment_imatge ?? 'pendent'))}{#if p.consentiment_data}, {t('app.signat', dataLlegible(p.consentiment_data))}{/if}</p>
      </section>
      {#if p.observacions}
        <section>
          <h2>{t('camp.observacions')}</h2>
          <p class="obs">{p.observacions}</p>
        </section>
      {/if}
    </div>

    <aside class="perfils superficie" aria-labelledby="titol-fitxes">
      <h2 id="titol-fitxes">{t('app.fitxes')}</h2>
      <ul>
        {#each p.perfils as f}
          <li>
            {#if f.tipus === 'socis'}
              <a href={enllac('soci-form', { id: f.id })}>{t('app.soci_num', f.detall ?? '')}</a>
            {:else}
              <a href={enllac('fila', { e: f.tipus, id: f.id })}>{t(f.tipus === 'alumnes' ? 'app.alumne' : 'app.professor')}{#if f.detall} ({f.detall}){/if}</a>
            {/if}
            {#if f.estat === 'baixa'}<small> ({t('app.de_baixa_curt')})</small>{/if}
          </li>
        {/each}
      </ul>
      {#if !soci && pot('socis.edit')}
        <a class="boto secundari" href={enllac('soci-form', { persona: id })}>{t('app.fes_soci')}</a>
      {/if}
      {#if !p.perfils.some((f) => f.tipus === 'alumnes') && pot('escola.edit') && modul('escola')}
        <a class="boto secundari" href={enllac('alta-alumne', { persona: id })}>{t('app.fes_alumne')}</a>
      {/if}
      {#if accions.length}
        <h2 class="docs">{t('app.que_fer')}</h2>
        <ul class="que-fer">
          {#each accions as a}<li><a href={enllac('fila-form', { e: a.e, f_persona_id: id, torna_e: 'persones', torna_id: id })}>+ {t(a.clau)}</a></li>{/each}
        </ul>
      {/if}
      <h2 class="docs">{t('app.documents')}</h2>
      <div class="docs-llista">
        <a href={enllac('imprimeix', { doc: 'consentiment', persona: id })}>{t('consent.full')}</a>
        {#if soci && pot('socis.view')}<a href={enllac('imprimeix', { doc: 'certificat', tipus: 'soci', id: soci.id })}>{t('cert.boto')} ({t('ent1.socis').toLowerCase()})</a>{/if}
        {#each cessions as [cid, text]}<a href={enllac('imprimeix', { doc: 'cessio', id: cid })}>{text}</a>{/each}
        {#if pot('dades.exporta')}<button class="enllac" onclick={() => descarrega((d) => api.exportaPersona(id, d))}>{t('prot.exporta_boto')}</button>{/if}
      </div>
      {#if p.creat}<p class="suau metadades">{t('app.creat')}: {dataLlegible(p.creat)}{#if p.modificat}<br />{t('app.modificat')}: {dataLlegible(p.modificat)}{/if}</p>{/if}
    </aside>
  </div>
  <FillsPersona {id} />
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .subtitol { display: flex; flex-wrap: wrap; gap: 8px 14px; align-items: center; color: var(--suau); margin: 8px 0 0; }
  .inactiva { color: var(--alerta); font-weight: 700; }
  .fitxa { display: grid; grid-template-columns: minmax(0, 1fr) 280px; gap: 20px; align-items: start; }
  .dades { display: grid; gap: 0; padding-top: 6px; padding-bottom: 6px; }
  .dades section { padding: 16px 0; }
  .dades section + section { border-top: 1px solid var(--linia); }
  .dades p { margin: 0; }
  dl { display: grid; grid-template-columns: max-content 1fr; gap: 10px 18px; margin: 0; }
  dt { color: var(--suau); }
  dd { margin: 0; overflow-wrap: anywhere; }
  .adreca, .obs { margin: 0; white-space: pre-line; }
  .perfils .boto + .boto { margin-top: 8px; }
  .perfils ul { list-style: none; padding: 0; margin: 0 0 14px; display: grid; gap: 8px; }
  .perfils ul:empty { display: none; }
  .docs { margin: 20px 0 8px; font-size: 1rem; }
  .que-fer { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; }
  .docs-llista { display: grid; gap: 6px; }
  .metadades { font-size: .8125rem; margin: 18px 0 0; }
  @media (max-width: 860px) { .fitxa { grid-template-columns: 1fr; } .perfils { order: -1; } }
</style>
