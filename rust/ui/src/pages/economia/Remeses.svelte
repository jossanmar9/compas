<script lang="ts">
  // Remeses bancàries: es trien els rebuts domiciliats, la data de cobrament, i es prepara el fitxer per al banc
  import { api, comError, type EstatRemeses } from '../../lib/api';
  import { dataLlegible, euros, t } from '../../lib/i18n.svelte';
  import { enllac, vesA } from '../../lib/rutes.svelte';
  import { avisa, pot } from '../../lib/sessio.svelte';

  let e = $state<EstatRemeses | null>(null);
  let triats = $state<number[]>([]);
  const prop = new Date(Date.now() + 7 * 86400000).toISOString().slice(0, 10);
  let data = $state(prop);
  let observacions = $state('');
  let error = $state<{ camp: string | null; missatge: string } | null>(null);

  api.remeses().then((r) => {
    e = r;
    triats = r.pendents.map((p) => p.id);
  }).catch((x) => (error = comError(x)));

  const total = $derived(e ? e.pendents.filter((p) => triats.includes(p.id)).reduce((s, p) => s + p.import, 0) : 0);

  async function crea(ev: SubmitEvent) {
    ev.preventDefault();
    error = null;
    try {
      const [id, m] = await api.creaRemesa(triats, data, observacions || null);
      avisa(m);
      vesA('remesa', { id });
    } catch (x) {
      error = comError(x);
    }
  }
</script>

<div class="cap-pagina">
  <div>
    <p class="tornar"><a href={enllac('economia')}>{t('menu.economia')}</a></p>
    <h1>{t('menu.remeses')}</h1>
  </div>
  <div class="accions"><a class="boto secundari" href={enllac('banc')}>{t('banc.devolucions_boto')}</a></div>
</div>
{#if error && error.camp !== 'data_cobrament'}<div class="avis error" role="alert">{error.missatge}</div>{/if}

{#if e}
  {#if !e.creditor}
    <div class="avis pendent"><p>{t('remesa.falta_creditor')} {#if pot('config.manage')}<a href={enllac('config-economia')}>{t('economia.config')}</a>{/if}</p></div>
  {/if}

  <section class="superficie">
    <h2>{t('remesa.nova')}</h2>
    {#if !e.pendents.length}
      <p class="suau">{t('remesa.cap_pendent')}</p>
    {:else}
      <form onsubmit={crea}>
        <table class="taula">
          <thead>
            <tr>
              <th class="curt"><input type="checkbox" aria-label={t('app.tots')} checked={triats.length === e.pendents.length} onchange={(x) => (triats = x.currentTarget.checked ? e!.pendents.map((p) => p.id) : [])} /></th>
              <th>{t('camp.numero_rebut')}</th><th>{t('camp.pagador')}</th><th class="amaga-mobil">{t('camp.concepte')}</th><th class="amaga-mobil">IBAN</th><th class="num">{t('camp.import')}</th>
            </tr>
          </thead>
          <tbody>
            {#each e.pendents as p}
              <tr>
                <td class="curt"><input type="checkbox" bind:group={triats} value={p.id} aria-label="{p.numero} {p.pagador}" /></td>
                <td><a href={enllac('fila', { e: 'rebuts', id: p.id })}>{p.numero}</a></td>
                <td>{p.pagador}{#if p.estat === 'retornat'}<span class="etiqueta alerta">{t('rebut.avis_retornat')}</span>{/if}{#if p.primer}<span class="etiqueta">{t('remesa.primer')}</span>{/if}</td>
                <td class="amaga-mobil">{p.concepte}</td>
                <td class="amaga-mobil iban">{p.iban}</td>
                <td class="num">{euros(p.import)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <p class="total">{t('rebut.total')}: <strong>{euros(total)}</strong> ({triats.length})</p>
        <div class="fila-camps">
          <div class="camp">
            <label for="data">{t('camp.data_cobrament')}</label>
            <input id="data" type="date" bind:value={data} min={new Date(Date.now() + 86400000).toISOString().slice(0, 10)} aria-invalid={error?.camp === 'data_cobrament'} />
            <span class="ajuda">{t('remesa.data_ajuda')}</span>
            {#if error?.camp === 'data_cobrament'}<span class="error-camp">{error.missatge}</span>{/if}
          </div>
          <div class="camp">
            <label for="obs">{t('camp.observacions')}</label>
            <input id="obs" bind:value={observacions} />
          </div>
        </div>
        <button disabled={!e.creditor || !triats.length || !pot('economia.edit')}>{t('remesa.crea')}</button>
      </form>
    {/if}
    {#if e.sense_mandat.length}
      <div class="avis pendent sense">
        <p>{t('remesa.sense_mandat', e.sense_mandat.length)}</p>
        <ul>
          {#each e.sense_mandat as s}
            <li>
              <a href={enllac('fila', { e: 'rebuts', id: s.id })}>{s.numero}</a> {s.pagador} ({euros(s.import)})
              {#if pot('economia.edit')}<a href={enllac('fila-form', { e: 'mandats', f_persona_id: s.persona_id })}>{t('remesa.crea_mandat')}</a>{/if}
            </li>
          {/each}
        </ul>
      </div>
    {/if}
    <p class="suau nota">{t('remesa.nota')}</p>
  </section>

  {#if e.fetes.length}
    <section class="superficie fetes">
      <h2>{t('remesa.fetes')}</h2>
      <table class="taula">
        <thead><tr><th>{t('camp.referencia')}</th><th>{t('camp.data_cobrament')}</th><th>{t('camp.estat')}</th><th class="num">{t('ent.rebuts')}</th><th class="num">{t('camp.import')}</th></tr></thead>
        <tbody>
          {#each e.fetes as f}
            <tr onclick={() => vesA('remesa', { id: f.id })}>
              <td><a href={enllac('remesa', { id: f.id })}>{f.referencia}</a></td>
              <td>{dataLlegible(f.data_cobrament)}</td>
              <td>{t('opt.' + f.estat)}</td>
              <td class="num">{f.rebuts}</td>
              <td class="num">{euros(f.total)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/if}
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  section { max-width: 1000px; }
  section h2 { margin: 0 0 12px; }
  .fetes { margin-top: 20px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .curt { width: 44px; }
  .iban { font-variant-numeric: tabular-nums; white-space: nowrap; }
  .taula tbody tr { cursor: default; }
  .fetes .taula tbody tr { cursor: pointer; }
  .etiqueta { display: inline-block; white-space: nowrap; margin-left: 8px; font-size: .8125rem; font-weight: 700; border: 1px solid var(--linia-forta); border-radius: 999px; padding: 0 8px; }
  .etiqueta.alerta { color: var(--alerta); border-color: currentColor; }
  .total { text-align: right; margin: 10px 0 16px; }
  .sense { margin-top: 16px; }
  .sense ul { margin: 6px 0 0; padding-left: 20px; }
  .nota { font-size: .9375rem; margin: 16px 0 0; }
</style>
