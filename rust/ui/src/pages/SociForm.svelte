<script lang="ts">
  // Alta o edició d'un soci. El número, si es deixa buit, és el següent; els números no es tornen a donar mai.
  import { api, comError, type PersonaFitxa, type Soci, type TipusSoci } from '../lib/api';
  import { t } from '../lib/i18n.svelte';
  import { enllac, vesA } from '../lib/rutes.svelte';
  import { confirma } from '../lib/dialeg';
  import { avisa, avisaDesfer } from '../lib/sessio.svelte';
  import Camp from '../components/Camp.svelte';

  let { id, persona }: { id: number | null; persona: number | null } = $props();

  let s = $state<Soci>({ estat: 'actiu', data_alta: new Date().toISOString().slice(0, 10) });
  let nom = $state('');
  let tipusSocis = $state<TipusSoci[]>([]);
  let seguent = $state('');
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  // Triar la persona (si no ve donada)
  let cerca = $state('');
  let opcions = $state<PersonaFitxa[]>([]);

  api.tipusSocis().then((r) => (tipusSocis = r));
  api.seguentNumero().then((r) => (seguent = r));

  $effect(() => {
    if (id) {
      api.soci(id).then((r) => { s = r; nom = r.persona; });
    } else if (persona) {
      s.persona_id = persona;
      api.persona(persona).then((p) => (nom = p.nom_complet));
    }
  });

  let temps: ReturnType<typeof setTimeout> | undefined;
  function buscaPersona() {
    clearTimeout(temps);
    temps = setTimeout(async () => {
      opcions = cerca.trim() ? (await api.persones({ cerca })).files.slice(0, 8) : [];
    }, 150);
  }

  async function envia(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    try {
      await api.desaSoci($state.snapshot(s));
      avisa(id ? t('desat') : t('app.creada'));
      vesA('persona', { id: s.persona_id! });
    } catch (err) {
      error = comError(err);
    }
  }

  async function baixa() {
    if (!id || !(await confirma(t('app.confirma_baixa')))) return;
    try {
      await api.baixaSoci(id);
      avisaDesfer(t('desfer.baixa'));
      vesA('persona', { id: s.persona_id! });
    } catch (err) {
      error = comError(err);
    }
  }

  const err = (camp: string) => (error?.camp === camp ? error.missatge : '');
</script>

<div class="cap-pagina">
  <div>
    <p class="tornar">
      {#if s.persona_id}<a href={enllac('persona', { id: s.persona_id })}>{nom}</a>{:else}<a href={enllac('socis')}>{t('ent.socis')}</a>{/if}
    </p>
    <h1>{id ? t('app.edita_soci') : t('app.nou_soci')}</h1>
  </div>
  {#if id && s.estat !== 'baixa'}
    <div class="accions"><button class="perill" onclick={baixa}>{t('app.dona_baixa')}</button></div>
  {/if}
</div>

{#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}

<form onsubmit={envia} novalidate class="superficie">
  {#if !s.persona_id}
    <Camp id="persona" etiqueta={t('camp.persona_id')} error={err('persona_id')} obligatori>
      <input id="persona" type="search" bind:value={cerca} oninput={buscaPersona} placeholder={t('app.cerca_persona')} autocomplete="off" aria-invalid={!!err('persona_id')} />
    </Camp>
    {#if opcions.length}
      <ul class="opcions">
        {#each opcions as o}
          <li><button type="button" class="secundari" onclick={() => { s.persona_id = o.id; nom = o.nom_complet; }}>{o.nom_complet}{#if o.data_naixement} ({o.data_naixement.slice(0, 4)}){/if}</button></li>
        {/each}
      </ul>
    {/if}
  {:else}
    <p class="persona"><strong>{nom}</strong>{#if !id && !persona} <button type="button" class="enllac" onclick={() => { s.persona_id = null; nom = ''; }}>{t('edita')}</button>{/if}</p>
    {#if err('persona_id')}<p class="error-camp" role="alert">{err('persona_id')}</p>{/if}
  {/if}

  <div class="fila-camps">
    <Camp id="numero" etiqueta={t('camp.numero')} error={err('numero')} ajuda={!id ? t('app.numero_auto', seguent) : t('ajuda.numero_soci')}>
      <input id="numero" bind:value={s.numero} inputmode="numeric" placeholder={!id ? seguent : ''} aria-invalid={!!err('numero')} />
    </Camp>
    <Camp id="tipus" etiqueta={t('camp.tipus')} error={err('tipus')}>
      <select id="tipus" bind:value={s.tipus}>
        <option value={null}>{t('app.sense_tipus')}</option>
        {#each tipusSocis as tp}<option value={String(tp.id)}>{tp.nom}</option>{/each}
      </select>
    </Camp>
  </div>
  <div class="fila-camps">
    <Camp id="data_alta" etiqueta={t('camp.data_alta')} error={err('data_alta')}>
      <input id="data_alta" type="date" bind:value={s.data_alta} />
    </Camp>
    <Camp id="estat" etiqueta={t('camp.estat')}>
      <select id="estat" bind:value={s.estat}>
        <option value="actiu">{t('opt.actiu')}</option>
        <option value="baixa">{t('opt.baixa')}</option>
      </select>
    </Camp>
    {#if s.estat === 'baixa'}
      <Camp id="data_baixa" etiqueta={t('camp.data_baixa')} error={err('data_baixa')}>
        <input id="data_baixa" type="date" bind:value={s.data_baixa} />
      </Camp>
    {/if}
  </div>
  <Camp id="observacions" etiqueta={t('camp.observacions')}>
    <textarea id="observacions" bind:value={s.observacions}></textarea>
  </Camp>

  <div class="botons">
    <button>{t('desa')}</button>
    <a class="boto secundari" href={s.persona_id ? enllac('persona', { id: s.persona_id }) : enllac('socis')}>{t('cancel·la')}</a>
  </div>
</form>

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  form { max-width: 820px; }
  .persona { font-size: 1.125rem; margin-bottom: 18px; }
  .opcions { list-style: none; padding: 0; margin: -8px 0 18px; display: flex; flex-wrap: wrap; gap: 8px; }
  .error-camp { color: var(--alerta); font-weight: 700; }
  .botons { display: flex; gap: 12px; margin-top: 24px; flex-wrap: wrap; }
</style>
