<script lang="ts">
  // Alta o edició d'una persona. En una alta, abans de desar es mira si ja hi ha algú semblant.
  import { api, comError, type Persona, type PersonaFitxa } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { avisa, modul, pot } from '../lib/sessio.svelte';
  import Camp from '../components/Camp.svelte';

  let { id }: { id: number | null } = $props();

  let p = $state<Persona>({ consentiment_imatge: 'pendent', actiu: true });
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  let semblants = $state<PersonaFitxa[]>([]);
  let enviant = $state(false);

  $effect(() => {
    if (id) api.persona(id).then((r) => (p = r));
  });

  async function desa(ignoraSemblants = false) {
    error = null;
    enviant = true;
    try {
      const dades = $state.snapshot(p);
      if (!id && !ignoraSemblants) {
        semblants = await api.semblants(dades);
        if (semblants.length) {
          enviant = false;
          return;
        }
      }
      const nou = await api.desaPersona(dades);
      avisa(id ? t('desat') : t('app.creada'));
      vesA('persona', { id: nou });
    } catch (e) {
      error = comError(e);
      semblants = [];
      // Al camp amb l'error
      if (error.camp) setTimeout(() => document.getElementById(error!.camp!)?.focus(), 0);
    }
    enviant = false;
  }

  function envia(e: SubmitEvent) {
    e.preventDefault();
    desa();
  }

  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

<div class="cap-pagina">
  <div>
    <p class="tornar"><a href={id ? enllac('persona', { id }) : enllac('persones')}>{id ? (p.nom ?? '') + ' ' + (p.cognoms ?? '') : t('ent.persones')}</a></p>
    <h1>{id ? t('app.edita_persona') : t('app.nova_persona')}</h1>
  </div>
</div>

{#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}

{#if semblants.length}
  <div class="avis pendent" role="alert">
    <p>{t('app.semblants')}</p>
    <ul>
      {#each semblants as s}<li><a href={enllac('persona', { id: s.id! })}>{s.nom_complet}</a>{#if s.data_naixement}, {s.data_naixement}{/if}</li>{/each}
    </ul>
    <p class="accions-avis">
      <button type="button" onclick={() => desa(true)}>{t('app.continua')}</button>
      <button type="button" class="secundari" onclick={() => (semblants = [])}>{t('app.torna')}</button>
    </p>
  </div>
{/if}

<form onsubmit={envia} novalidate class="superficie">
  <div class="fila-camps">
    <Camp id="nom" etiqueta={t('camp.nom')} error={err('nom')} obligatori>
      <input id="nom" bind:value={p.nom} autocomplete="given-name" aria-invalid={!!err('nom')} />
    </Camp>
    <Camp id="cognoms" etiqueta={t('camp.cognoms')} error={err('cognoms')} obligatori>
      <input id="cognoms" bind:value={p.cognoms} autocomplete="family-name" aria-invalid={!!err('cognoms')} />
    </Camp>
    <Camp id="data_naixement" etiqueta={t('camp.data_naixement')} error={err('data_naixement')} obligatori>
      <input id="data_naixement" type="date" bind:value={p.data_naixement} aria-invalid={!!err('data_naixement')} />
    </Camp>
  </div>
  <div class="fila-camps">
    <Camp id="document" etiqueta={t('camp.document')} error={err('document')} ajuda={t('ajuda.major_edat')}>
      <input id="document" bind:value={p.document} autocapitalize="characters" spellcheck="false" />
    </Camp>
    <Camp id="telefon" etiqueta={t('camp.telefon')} error={err('telefon')}>
      <input id="telefon" type="tel" bind:value={p.telefon} autocomplete="tel" />
    </Camp>
    <Camp id="email" etiqueta={t('camp.email')} error={err('email')}>
      <input id="email" type="email" bind:value={p.email} autocomplete="email" aria-invalid={!!err('email')} />
    </Camp>
  </div>
  <Camp id="adreca" etiqueta={t('camp.adreca')}>
    <input id="adreca" bind:value={p.adreca} autocomplete="street-address" />
  </Camp>
  <div class="fila-camps">
    <Camp id="codi_postal" etiqueta={t('camp.codi_postal')}>
      <input id="codi_postal" bind:value={p.codi_postal} inputmode="numeric" autocomplete="postal-code" />
    </Camp>
    <Camp id="poblacio" etiqueta={t('camp.poblacio')}>
      <input id="poblacio" bind:value={p.poblacio} autocomplete="address-level2" />
    </Camp>
    <Camp id="provincia" etiqueta={t('camp.provincia')}>
      <input id="provincia" bind:value={p.provincia} autocomplete="address-level1" />
    </Camp>
  </div>
  <div class="fila-camps">
    <Camp id="consentiment_imatge" etiqueta={t('camp.consentiment_imatge')} ajuda={t('ajuda.consentiment')}>
      <select id="consentiment_imatge" bind:value={p.consentiment_imatge}>
        {#each ['pendent', 'autoritza', 'no_autoritza'] as o}<option value={o}>{t('opt.' + o)}</option>{/each}
      </select>
    </Camp>
    <Camp id="consentiment_data" etiqueta={t('camp.consentiment_data')} error={err('consentiment_data')}>
      <input id="consentiment_data" type="date" bind:value={p.consentiment_data} />
    </Camp>
  </div>
  {#if pot('economia.edit') && modul('economia')}
    <Camp id="iban" etiqueta={t('camp.iban')} ajuda={t('ajuda.iban_persona')} error={err('iban')}>
      <input id="iban" bind:value={p.iban} autocomplete="off" spellcheck="false" />
    </Camp>
  {/if}
  <Camp id="observacions" etiqueta={t('camp.observacions')}>
    <textarea id="observacions" bind:value={p.observacions}></textarea>
  </Camp>
  <label class="check"><input type="checkbox" bind:checked={p.actiu} /> {t('camp.actiu')}</label>

  <div class="botons">
    <button disabled={enviant}>{t('desa')}</button>
    <a class="boto secundari" href={id ? enllac('persona', { id }) : enllac('persones')}>{t('cancel·la')}</a>
  </div>
</form>

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  form { max-width: 980px; }
  .botons { display: flex; gap: 12px; margin-top: 24px; flex-wrap: wrap; }
  .accions-avis { display: flex; gap: 10px; flex-wrap: wrap; }
</style>
