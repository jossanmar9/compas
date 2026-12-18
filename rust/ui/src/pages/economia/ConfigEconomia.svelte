<script lang="ts">
  // Configuració d'Economia: dades bancàries per a les remeses, descomptes de l'escola i peu dels rebuts
  import { api, comError, type ConfigEconomia } from '../../lib/api';
  import { t } from '../../lib/i18n.svelte';
  import { enllac } from '../../lib/rutes.svelte';
  import { avisa } from '../../lib/sessio.svelte';
  import Camp from '../../components/Camp.svelte';

  let c = $state<ConfigEconomia | null>(null);
  let v = $state<Record<string, string>>({});
  let error = $state<{ camp: string | null; missatge: string } | null>(null);
  const carrega = () => api.configEconomia().then((r) => { c = r; v = { ...r.valors }; });
  carrega();

  async function desa(e: SubmitEvent) {
    e.preventDefault();
    error = null;
    try {
      await api.desaConfigEconomia($state.snapshot(v));
      avisa(t('desat'));
      carrega();
    } catch (x) {
      error = comError(x);
      if (error.camp) document.getElementById(error.camp)?.focus();
    }
  }
  const err = (k: string) => (error?.camp === k ? error.missatge : '');
</script>

<div class="cap-pagina">
  <div>
    <p class="tornar"><a href={enllac('economia')}>{t('menu.economia')}</a></p>
    <h1>{t('economia.config')}</h1>
  </div>
</div>
{#if error && !error.camp}<div class="avis error" role="alert">{error.missatge}</div>{/if}

{#if c}
  <form onsubmit={desa} novalidate>
    <fieldset class="superficie">
      <legend>{t('economia.config_banc')}</legend>
      <p class="suau">{t('economia.config_banc_ajuda')}</p>
      {#if c.creditor}<p class="ok">{t('economia.creditor_ok')}</p>{/if}
      <div class="fila-camps">
        <Camp id="sepa_nom" etiqueta={t('camp.sepa_nom')} ajuda={t('ajuda.sepa_nom', c.societat_nom || '—')}><input id="sepa_nom" bind:value={v.sepa_nom} /></Camp>
        <Camp id="sepa_nif" etiqueta={t('camp.sepa_nif')} ajuda={t('ajuda.sepa_nif', c.societat_cif || '—')}><input id="sepa_nif" bind:value={v.sepa_nif} /></Camp>
        <Camp id="sepa_iban" etiqueta={t('camp.sepa_iban')} error={err('sepa_iban')}><input id="sepa_iban" class="iban" bind:value={v.sepa_iban} autocomplete="off" /></Camp>
        <Camp id="sepa_bic" etiqueta={t('camp.sepa_bic')} ajuda={t('ajuda.bic')} error={err('sepa_bic')}><input id="sepa_bic" bind:value={v.sepa_bic} autocomplete="off" /></Camp>
        <Camp id="sepa_sufix" etiqueta={t('camp.sepa_sufix')} ajuda={t('ajuda.sepa_sufix')}><input id="sepa_sufix" bind:value={v.sepa_sufix} maxlength="3" /></Camp>
        <Camp id="sepa_format" etiqueta={t('camp.sepa_format')} ajuda={t('ajuda.sepa_format')}>
          <select id="sepa_format" bind:value={v.sepa_format}>
            <option value="">pain.008.001.02</option>
            <option value="pain.008.001.08">pain.008.001.08</option>
          </select>
        </Camp>
      </div>
      {#if c.id_creditor}<p>{t('mandat.id_creditor')}: <strong class="iban">{c.id_creditor}</strong></p>{/if}
    </fieldset>

    <fieldset class="superficie">
      <legend>{t('economia.config_descomptes')}</legend>
      <p class="suau">{t('economia.config_descomptes_ajuda')}</p>
      <div class="fila-camps curt">
        <Camp id="descompte_soci" etiqueta={t('camp.descompte_soci')} error={err('descompte_soci')}><input id="descompte_soci" inputmode="decimal" bind:value={v.descompte_soci} /></Camp>
        <Camp id="descompte_germans" etiqueta={t('camp.descompte_germans')} error={err('descompte_germans')}><input id="descompte_germans" inputmode="decimal" bind:value={v.descompte_germans} /></Camp>
      </div>
    </fieldset>

    <fieldset class="superficie">
      <legend>{t('economia.config_rebuts')}</legend>
      <Camp id="rebut_peu" etiqueta={t('camp.rebut_peu')} ajuda={t('ajuda.rebut_peu')}><textarea id="rebut_peu" rows="3" bind:value={v.rebut_peu}></textarea></Camp>
    </fieldset>
    <button>{t('desa')}</button>
  </form>
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  form { max-width: 880px; display: grid; gap: 18px; justify-items: start; }
  fieldset { width: 100%; margin: 0; }
  legend { font-size: 1.1875rem; font-weight: 700; padding: 0; margin-bottom: 6px; }
  .curt { max-width: 560px; }
  .iban { font-variant-numeric: tabular-nums; letter-spacing: .03em; }
  .ok { color: var(--ok, #1d6b3a); font-weight: 700; }
</style>
