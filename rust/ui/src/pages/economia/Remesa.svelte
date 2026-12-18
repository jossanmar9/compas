<script lang="ts">
  // Una remesa: els seus rebuts, el fitxer XML per al banc i marcar-la com a cobrada
  import { save } from '@tauri-apps/plugin-dialog';
  import { api, comError, type DetallRemesa } from '../../lib/api';
  import { dataLlegible, euros, t } from '../../lib/i18n.svelte';
  import { enllac, vesA } from '../../lib/rutes.svelte';
  import { confirma } from '../../lib/dialeg';
  import { avisa, pot } from '../../lib/sessio.svelte';

  let { id }: { id: number } = $props();
  let r = $state<DetallRemesa | null>(null);
  let error = $state('');

  const carrega = () => api.remesa(id).then((x) => (r = x)).catch((x) => (error = comError(x).missatge));
  $effect(() => {
    id;
    carrega();
  });

  async function descarrega() {
    try {
      const nom = await api.xmlRemesa(id, null);
      const desti = await save({ defaultPath: nom, filters: [{ name: 'XML', extensions: ['xml'] }] });
      if (!desti) return;
      await api.xmlRemesa(id, desti);
      avisa(t('desat'));
    } catch (x) {
      error = comError(x).missatge;
    }
  }

  async function accio(a: string, pregunta: string | null, rebut: number | null = null) {
    if (pregunta && !(await confirma(pregunta))) return;
    try {
      avisa(await api.accioRemesa(id, a, rebut));
      if (a === 'desfes') vesA('remeses');
      else carrega();
    } catch (x) {
      error = comError(x).missatge;
    }
  }
  const edita = $derived(pot('economia.edit') && r?.remesa.estat === 'preparada');
</script>

{#if error}<div class="avis error" role="alert">{error}</div>{/if}
{#if r}
  <div class="cap-pagina">
    <div>
      <p class="tornar"><a href={enllac('remeses')}>{t('menu.remeses')}</a></p>
      <h1>{r.remesa.referencia}</h1>
      <p class="suau subt">{t('camp.data_cobrament')}: {dataLlegible(r.remesa.data_cobrament)}. {t('opt.' + r.remesa.estat)}.</p>
    </div>
    <div class="accions">
      <button onclick={descarrega}>{t('remesa.descarrega')}</button>
      {#if edita}
        <button class="secundari" onclick={() => accio('cobrada', t('remesa.confirma_cobrada'))}>{t('remesa.marca_cobrada')}</button>
        <button class="perill" onclick={() => accio('desfes', t('remesa.confirma_desfes'))}>{t('remesa.desfes')}</button>
      {/if}
    </div>
  </div>
  <p class="nota" class:avis={r.remesa.estat === 'preparada'} class:pendent={r.remesa.estat === 'preparada'}>{r.remesa.estat === 'preparada' ? t('remesa.nota_preparada') : t('remesa.nota_cobrada')}</p>
  {#if r.observacions}<p>{r.observacions}</p>{/if}
  <table class="taula">
    <thead><tr><th>{t('camp.numero_rebut')}</th><th>{t('camp.pagador')}</th><th class="amaga-mobil">{t('camp.concepte')}</th><th class="amaga-mobil">{t('camp.referencia')}</th><th class="num">{t('camp.import')}</th>{#if edita}<th></th>{/if}</tr></thead>
    <tbody>
      {#each r.rebuts as b}
        <tr onclick={() => vesA('fila', { e: 'rebuts', id: b.id })}>
          <td><a href={enllac('fila', { e: 'rebuts', id: b.id })}>{b.numero}</a></td>
          <td>{b.pagador}{#if b.estat === 'retornat'}{' '}<span class="alerta">{t('rebut.avis_retornat')}</span>{/if}</td>
          <td class="amaga-mobil">{b.concepte}</td>
          <td class="amaga-mobil">{b.referencia_mandat} <small class="suau">{b.iban}</small></td>
          <td class="num">{euros(b.import)}</td>
          {#if edita}<td class="curt"><button class="enllac" onclick={(e) => { e.stopPropagation(); accio('treu', null, b.id); }}>{t('remesa.treu')}</button></td>{/if}
        </tr>
      {/each}
    </tbody>
    <tfoot><tr><td colspan="4"><strong>{t('rebut.total')}</strong> ({r.remesa.rebuts})</td><td class="num"><strong>{euros(r.remesa.total)}</strong></td>{#if edita}<td></td>{/if}</tr></tfoot>
  </table>
{/if}

<style>
  .tornar { margin: 0 0 6px; font-size: .9375rem; }
  .subt { margin: 6px 0 0; }
  .nota { max-width: 820px; }
  .num { text-align: right; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .alerta { color: var(--alerta); font-weight: 700; }
  tfoot td { padding: 12px 14px; border-top: 2px solid var(--linia-forta); }
  @media (max-width: 760px) { tfoot td[colspan] { display: table-cell; } }
</style>
