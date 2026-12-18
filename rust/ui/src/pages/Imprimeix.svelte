<script lang="ts">
  // Documents per a imprimir o guardar en PDF: rebuts (dos per full), l'ordre de domiciliació i les participacions de loteria (huit per full)
  import { api, comError, type MandatDoc, type Participacions, type RebutsDoc } from '../lib/api';
  import { dataLlarga, dataLlegible, euros, t, tn } from '../lib/i18n.svelte';
  import { ruta } from '../lib/rutes.svelte';

  let rebuts = $state<RebutsDoc | null>(null);
  let mandat = $state<MandatDoc | null>(null);
  let paperets = $state<Participacions | null>(null);
  let logo = $state<string | null>(null);
  let error = $state('');

  const doc = $derived(ruta.params.doc);
  const n = (k: string) => (ruta.params[k] ? Number(ruta.params[k]) : null);
  $effect(() => {
    const d = doc;
    rebuts = mandat = paperets = null;
    api.logo().then((l) => (logo = l)).catch(() => {});
    const p =
      d === 'rebut' ? api.rebutsDoc(n('id'), null).then((r) => (rebuts = r))
      : d === 'rebuts' ? api.rebutsDoc(null, ruta.params.periode ?? null).then((r) => (rebuts = r))
      : d === 'mandat' ? api.mandatDoc(n('id')!).then((r) => (mandat = r))
      : api.participacions(n('loteria'), n('entrega'), n('talonari')).then((r) => (paperets = r));
    p.catch((x) => (error = comError(x).missatge));
  });

  const blocs = <T,>(v: T[], mida: number) => Array.from({ length: Math.ceil(v.length / mida) }, (_, i) => v.slice(i * mida, i * mida + mida));
  const titol = $derived(rebuts ? t('rebut.titol_doc') : mandat ? t('mandat.titol') : paperets ? t('loteria.participacions') : '');
  const resum = $derived(rebuts ? t('rebut.n_rebuts', rebuts.rebuts.length) : paperets ? t('loteria.n_participacions', paperets.paperets.length) : '');
  const consell = $derived(rebuts ? t('rebut.consell') : mandat ? t('mandat.consell') : paperets ? t('loteria.consell') : '');
  const quants = $derived(rebuts ? rebuts.rebuts.length : paperets ? paperets.paperets.length : mandat ? 1 : 0);
</script>

<div class="barra-impressio no-imprimeix">
  <button class="torna" onclick={() => history.back()}>{t('app.torna')}</button>
  <div><strong>{resum || titol}</strong><small>{consell}</small></div>
  <button class="imprimeix" onclick={() => window.print()} disabled={!quants}>{t('app.imprimeix')}</button>
</div>
{#if error}<div class="avis error no-imprimeix" role="alert">{error}</div>{/if}
{#if (rebuts || paperets) && !quants}<p class="buit no-imprimeix">{t('cap_resultat')}</p>{/if}

{#snippet capcalera(c: { entitat: string; dades: string[] })}
  <header class="capcalera">
    {#if logo}<img src={logo} alt="" />{/if}
    <div><h2>{c.entitat}</h2>{#if c.dades.length}<p>{c.dades.join(', ')}</p>{/if}</div>
  </header>
{/snippet}

<div class="impressio">
  {#if rebuts}
    {#each blocs(rebuts.rebuts, 2) as parell}
      <section class="full rebuts">
        {#each parell as r}
          <article class="rebut">
            {@render capcalera(rebuts.capcalera)}
            <div class="rebut-cap"><h3>{t('rebut.titol')}</h3><p><strong>{t('rebut.num', r.numero)}</strong><br />{dataLlarga(r.data_emissio)}</p></div>
            <table class="paper">
              <tbody>
                <tr><th>{t('rebut.pagador')}</th><td><strong>{r.pagador}</strong>{#if r.document}, {r.document}{/if}</td></tr>
                <tr><th>{t('camp.concepte')}</th><td>{r.concepte}</td></tr>
              </tbody>
            </table>
            {#if r.linies.length}
              <table class="linies"><tbody>{#each r.linies as l}<tr><td>{l.concepte}</td><td class="num">{euros(l.import)}</td></tr>{/each}</tbody></table>
            {/if}
            <div class="total"><span>{t('rebut.total')}</span><strong>{euros(r.import)}</strong></div>
            {#if r.estat === 'pagat'}
              <p class="segell">{t('rebut.pagat_el', dataLlegible(r.data_pagament ?? ''), t('opt.' + r.forma_pagament))}</p>
            {:else if r.estat === 'anullat'}
              <p class="segell anullat">{t('opt.anullat')}</p>
            {:else}
              <p class="forma">{t('camp.forma_pagament')}: {t('opt.' + r.forma_pagament)}</p>
              <div class="signa">{t('rebut.segell')}</div>
            {/if}
            {#if rebuts.peu}<p class="legal">{rebuts.peu}</p>{/if}
          </article>
        {/each}
      </section>
    {/each}
  {:else if mandat}
    <section class="full mandat">
      {@render capcalera(mandat.capcalera)}
      <h3 class="centrat">{t('mandat.titol')}<br /><small>SEPA Direct Debit Mandate</small></h3>
      <table class="paper"><tbody><tr><th>{t('mandat.referencia')}</th><td colspan="3"><strong>{mandat.referencia}</strong></td></tr></tbody></table>
      <h4>{t('mandat.creditor')}</h4>
      <table class="paper">
        <tbody>
          <tr><th>{t('camp.nom')}</th><td colspan="3">{mandat.creditor_nom}</td></tr>
          <tr><th>{t('mandat.id_creditor')}</th><td>{mandat.creditor_id ?? ''}</td><th>{t('camp.adreca')}</th><td>{mandat.creditor_adreca}</td></tr>
        </tbody>
      </table>
      <h4>{t('mandat.deutor')}</h4>
      <table class="paper">
        <tbody>
          <tr><th>{t('mandat.titular')}</th><td colspan="3"><strong>{mandat.titular}</strong></td></tr>
          <tr><th>{t('camp.document')}</th><td>{mandat.document ?? ''}</td><th>{t('camp.adreca')}</th><td>{mandat.adreca ?? ''}</td></tr>
          <tr><th>IBAN</th><td><strong>{mandat.iban}</strong></td><th>BIC</th><td>{mandat.bic ?? ''}</td></tr>
          <tr><th>{t('mandat.tipus_pagament')}</th><td colspan="3">☒ {t('mandat.recurrent')} &nbsp; ☐ {t('mandat.unic')}</td></tr>
        </tbody>
      </table>
      <p class="justificat">{t('mandat.text_legal', mandat.creditor_nom || '…')}</p>
      <p class="legal">{t('mandat.text_proteccio', mandat.creditor_nom || '…')}</p>
      <p class="lloc">{mandat.poblacio}{mandat.poblacio ? ', ' : ''}{dataLlarga(mandat.data_signatura)}</p>
      <div class="signatura">{t('mandat.signatura')}</div>
      <p class="legal">{t('mandat.nota_retorn')}</p>
    </section>
  {:else if paperets}
    {#each blocs(paperets.paperets, 8) as full}
      <section class="full participacions">
        {#each full as p}
          <div class="participacio">
            <div class="p-cap">{#if logo}<img src={logo} alt="" />{/if}<strong>{paperets.entitat}</strong></div>
            <div class="p-sorteig">{paperets.sorteig}</div>
            <div class="p-numeros">{paperets.numeros}</div>
            <div class="p-imports">
              <span>{t('loteria.p_juga')} <strong>{euros(paperets.juga)}</strong></span>
              <span>{t('loteria.p_donatiu')} <strong>{euros(paperets.donatiu)}</strong></span>
              <span>{t('loteria.p_preu')} <strong>{euros(paperets.preu)}</strong></span>
            </div>
            <div class="p-num">{t('loteria.p_num', p.numero)} <small>({t('loteria.p_talonari', p.talonari)})</small></div>
            <div class="p-peu">{paperets.peu}</div>
          </div>
        {/each}
      </section>
    {/each}
  {/if}
</div>

<style>
  .barra-impressio { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; margin: 0 0 18px; padding: 14px 16px; border-radius: var(--radi); background: var(--nit); color: #fff; }
  .barra-impressio div { flex: 1; min-width: 200px; }
  .barra-impressio small { display: block; color: #c9d4e4; }
  .barra-impressio .imprimeix { background: var(--focus); border-color: var(--focus); color: #1b1203; }
  .barra-impressio .torna { background: transparent; border-color: #c9d4e4; color: #fff; }

  /* El paper: sempre blanc, també amb el tema fosc */
  .impressio { display: grid; gap: 24px; }
  .full { background: #fff; color: #111; width: min(100%, 210mm); min-height: 287mm; padding: 12mm 13mm; box-shadow: 0 1px 4px #0003; font-size: 10.5pt; box-sizing: border-box; }
  .capcalera { display: flex; gap: 12px; align-items: center; border-bottom: 2px solid #0e2340; padding-bottom: 8px; margin-bottom: 10px; }
  .capcalera img { max-height: 16mm; max-width: 34mm; object-fit: contain; }
  .capcalera h2 { margin: 0; font-size: 13pt; }
  .capcalera p { margin: 2px 0 0; font-size: 8.5pt; color: #444; }
  table { width: 100%; border-collapse: collapse; }
  .paper th, .paper td { border: 1px solid #999; padding: 5px 7px; text-align: left; vertical-align: top; }
  .paper th { background: #eef1f5; width: 30%; font-size: 9pt; font-weight: 700; }
  .num { text-align: right; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .legal { font-size: 8pt; color: #444; margin: 8px 0 0; max-width: none; }

  .rebuts { display: grid; grid-template-rows: 1fr 1fr; gap: 0; }
  .rebut { display: flex; flex-direction: column; padding-bottom: 8mm; }
  .rebut + .rebut { border-top: 1.5px dashed #888; padding-top: 8mm; }
  .rebut-cap { display: flex; justify-content: space-between; align-items: flex-start; margin-bottom: 8px; }
  .rebut-cap h3 { margin: 0; font-size: 16pt; letter-spacing: .02em; }
  .rebut-cap p { margin: 0; text-align: right; }
  .linies { margin-top: 6px; }
  .linies td { padding: 3px 7px; border-bottom: 1px solid #ddd; }
  .total { display: flex; justify-content: flex-end; gap: 18px; align-items: baseline; margin: 10px 0 6px; font-size: 13pt; }
  .segell { align-self: flex-end; border: 2px solid #1d6b3a; color: #1d6b3a; font-weight: 700; padding: 4px 12px; transform: rotate(-3deg); margin: 6px 0; }
  .segell.anullat { border-color: #a1271b; color: #a1271b; }
  .forma { margin: 4px 0; }
  .signa { align-self: flex-end; width: 60mm; border-top: 1px solid #333; padding-top: 3px; margin-top: 16mm; font-size: 8.5pt; text-align: center; }

  .mandat h3 { font-size: 14pt; margin: 12px 0; }
  .mandat h4 { margin: 14px 0 6px; font-size: 11pt; }
  .centrat { text-align: center; }
  .justificat { text-align: justify; font-size: 9.5pt; margin-top: 14px; max-width: none; }
  .lloc { margin-top: 18px; }
  .signatura { width: 80mm; border-top: 1px solid #333; padding-top: 4px; margin: 26mm 0 10mm auto; font-size: 9pt; text-align: center; }

  .participacions { display: grid; grid-template-columns: 1fr 1fr; grid-template-rows: repeat(4, 1fr); gap: 0; padding: 8mm; }
  .participacio { border: 1px dashed #777; padding: 4mm; display: flex; flex-direction: column; gap: 2mm; font-size: 9pt; }
  .p-cap { display: flex; align-items: center; gap: 6px; font-size: 10.5pt; }
  .p-cap img { max-height: 9mm; max-width: 18mm; object-fit: contain; }
  .p-numeros { font-size: 17pt; font-weight: 700; letter-spacing: .06em; text-align: center; border: 1.5px solid #0e2340; padding: 1mm; }
  .p-imports { display: flex; justify-content: space-between; gap: 6px; }
  .p-num { font-weight: 700; }
  .p-peu { font-size: 7pt; color: #444; margin-top: auto; white-space: pre-line; }

  @media print {
    .impressio { display: block; }
    .full { box-shadow: none; width: auto; min-height: 0; height: 100vh; padding: 0; break-after: page; overflow: hidden; }
    .participacions { padding: 0; }
    .full:last-child { break-after: auto; }
  }
</style>
