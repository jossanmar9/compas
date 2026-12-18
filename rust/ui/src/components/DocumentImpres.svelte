<script lang="ts">
  // Pinta un document per a imprimir (certificats, actes, contractes, llistats, etiquetes…) a partir dels seus blocs
  import type { Bloc, DocImpres } from '../lib/api';

  let { doc, logo }: { doc: DocImpres; logo: string | null } = $props();

  const esNum = (b: Extract<Bloc, { t: 'taula' }>, i: number) => b.num.includes(i);
  // Les 6 caixetes de 4 xifres de l'IBAN
  const grups = Array.from({ length: 6 });
  const caixetes = Array.from({ length: 4 });
</script>

{#snippet capcalera()}
  <header class="capcalera">
    {#if logo}<img src={logo} alt="" />{/if}
    <div><h2>{doc.capcalera.entitat}</h2>{#if doc.capcalera.dades.length}<p>{doc.capcalera.dades.join(' · ')}</p>{/if}</div>
  </header>
{/snippet}

{#each doc.fulls as full}
  {#if full.classe === 'etiquetes'}
    {#each full.blocs as b}
      {#if b.t === 'etiquetes'}
        <section
          class="full-etiquetes"
          class:vores={b.vores}
          style="grid-template-columns: repeat({b.cols}, {b.amplada}mm); grid-auto-rows: {b.alcada}mm; padding: {b.dalt}mm 0 0 {b.esquerra}mm;"
        >
          {#each b.caselles as c}
            <div class="etiqueta">
              {#if c}<strong>{c[0]}</strong>{#each c.slice(1) as l}<span>{l}</span>{/each}{/if}
            </div>
          {/each}
        </section>
      {/if}
    {/each}
  {:else}
    <section class="full doc {full.classe}">
      {#if full.capcalera}{@render capcalera()}{/if}
      {#each full.blocs as b}
        {#if b.t === 'titol'}
          <h3 class="titol">{b.text}</h3>
        {:else if b.t === 'apartat'}
          <h4>{b.text}</h4>
        {:else if b.t === 'subtitol'}
          <p class="subtitol">{b.text}</p>
        {:else if b.t === 'p'}
          <p class={b.estil}>
            {#each b.trossos as tr}{#if tr.text === null}<span class="linia llarga"></span>{:else if tr.negreta}<strong>{tr.text}</strong>{:else}{tr.text}{/if}{/each}
          </p>
        {:else if b.t === 'llista'}
          {#if b.ordenada}
            <ol>{#each b.items as i}<li>{i}</li>{/each}</ol>
          {:else}
            <ul>{#each b.items as i}<li>{i}</li>{/each}</ul>
          {/if}
        {:else if b.t === 'cita'}
          <blockquote>{b.text}</blockquote>
        {:else if b.t === 'taula'}
          <table class={b.forma}>
            {#if b.cap.length}
              <thead><tr>{#each b.cap as c, i}<th class:num={esNum(b, i)}>{c}</th>{/each}</tr></thead>
            {/if}
            <tbody>
              {#each b.files as f, j}
                <tr class:destacat={b.destacats.includes(j)}>
                  {#each f as c, i}
                    {#if c.th}
                      <th colspan={c.colspan ?? 1}>{c.text}</th>
                    {:else}
                      <td colspan={c.colspan ?? 1} class:num={esNum(b, i)} class:negreta={c.negreta}>{#if c.text === null}<span class="linia"></span>{:else}{c.text}{/if}</td>
                    {/if}
                  {/each}
                </tr>
              {:else}
                {#if b.buit}<tr><td colspan={b.cap.length || 1}>{b.buit}</td></tr>{/if}
              {/each}
            </tbody>
            {#if b.peu.length}
              <tfoot><tr>{#each b.peu as c, i}<td class:num={esNum(b, i)}>{c}</td>{/each}</tr></tfoot>
            {/if}
          </table>
        {:else if b.t === 'caselles'}
          <div class="caselles">
            {#each b.items as c}
              <span><span class="casella"></span>{c.text}{#if c.detall} <small>{c.detall}</small>{/if}{#if c.descripcio} <small class="desc">{c.descripcio}</small>{/if}</span>
            {/each}
          </div>
        {:else if b.t === 'iban'}
          <div class="bloc-iban">
            <strong>{b.titol}</strong> <small>{b.detall}</small>
            <table class="paper">
              <tbody>
                <tr><th>{b.titular}</th><td colspan="3"></td></tr>
                <tr><th>IBAN</th><td colspan="3" class="caixetes">{#each grups as _}<span class="grup">{#each caixetes as _}<span class="caixeta"></span>{/each}</span>{/each}</td></tr>
              </tbody>
            </table>
            <p class="legal">{b.legal}</p>
          </div>
        {:else if b.t === 'signatures'}
          <footer class="signes">
            {#if b.lloc}<p class="lloc">{b.lloc}</p>{/if}
            <div class="signatures" class:una={b.signes.length === 1}>
              {#each b.signes as s}
                <div>{#if s.rol}<span class="rol">{s.rol}</span>{/if}{s.nom}{#if s.carrec}<br /><small>{s.carrec}</small>{/if}</div>
              {/each}
            </div>
          </footer>
        {:else if b.t === 'requadre'}
          <div class="requadre"><strong>{b.titol}</strong>{#each b.linies as l}<span>{l} <span class="linia"></span></span>{/each}</div>
        {/if}
      {/each}
    </section>
  {/if}
{/each}

<style>
  /* El paper: sempre blanc, també amb el tema fosc */
  .full { background: #fff; color: #111; width: min(100%, 210mm); min-height: 287mm; padding: 14mm 15mm; box-shadow: 0 1px 4px #0003; font-size: 10.5pt; line-height: 1.5; box-sizing: border-box; }
  .full.llistat { min-height: 0; }
  .capcalera { display: flex; gap: 12px; align-items: center; border-bottom: 2px solid #0e2340; padding-bottom: 8px; margin-bottom: 10px; }
  .capcalera img { max-height: 16mm; max-width: 34mm; object-fit: contain; }
  .capcalera h2 { margin: 0; font-size: 13pt; }
  .capcalera p { margin: 2px 0 0; font-size: 8.5pt; color: #444; max-width: none; }
  p { max-width: none; margin: 8px 0; }
  .titol { text-align: center; font-size: 14pt; margin: 22px 0 16px; }
  h4 { margin: 16px 0 6px; font-size: 11.5pt; }
  .subtitol { color: #555; margin: 0 0 10px; }
  .justificat { text-align: justify; }
  .certifica { font-weight: 700; letter-spacing: .08em; margin: 18px 0; }
  .legal { font-size: 8pt; color: #555; text-align: justify; margin-top: 12px; }
  .peu { color: #555; font-size: 8.5pt; margin-top: 10px; }
  ol, ul { margin: 4px 0 10px 8mm; padding-left: 3mm; }
  li { margin: 2px 0; }
  blockquote { margin: 4mm 8mm; padding: 3mm 5mm; border-left: 3px solid #1f5aa6; background: #f1f5fb; font-style: italic; }
  .linia { display: inline-block; min-width: 40mm; border-bottom: 1px dotted #777; height: 1em; vertical-align: bottom; }
  .linia.llarga { min-width: 70mm; }

  table { width: 100%; border-collapse: collapse; margin-bottom: 8px; }
  .paper th, .paper td { border: 1px solid #b5bfcd; padding: 5px 8px; text-align: left; vertical-align: bottom; height: 8.5mm; }
  .paper th { width: 1%; white-space: nowrap; background: #f1f5fb; font-size: 9pt; font-weight: 600; color: #333; }
  .llistat th, .llistat td { border: 1px solid #b5bfcd; padding: 4px 6px; text-align: left; vertical-align: top; white-space: pre-line; }
  table.llistat { font-size: 9.5pt; }
  .llistat th { background: #e8f0fa; font-size: 8.5pt; }
  .num { text-align: right !important; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .negreta { font-weight: 700; }
  tr.destacat td { background: #fff4c2; }
  tfoot td { font-weight: 700; background: #f1f5fb; }

  .caselles { display: flex; flex-wrap: wrap; gap: 4mm 14mm; margin: 8px 0 10px 4mm; }
  .casella { display: inline-block; width: 4.5mm; height: 4.5mm; border: 1.5px solid #222; vertical-align: -0.6mm; margin-right: 2mm; }
  .desc { color: #555; }
  .bloc-iban { margin-top: 8px; padding: 3mm 4mm; border: 1px solid #b5bfcd; border-radius: 2mm; }
  .bloc-iban table { margin: 2mm 0; }
  .caixetes { white-space: nowrap; }
  .caixetes .grup { margin-right: 2mm; }
  .caixeta { display: inline-block; width: 5mm; height: 6.5mm; border: 1px solid #888; margin-right: -1px; vertical-align: middle; }

  .signes { margin-top: 10mm; }
  .lloc { margin: 0 0 22mm; }
  .signatures { display: flex; justify-content: flex-end; gap: 20mm; }
  .signatures div { flex: 0 0 72mm; border-top: 1px solid #222; padding-top: 6px; font-size: 10pt; line-height: 1.4; }
  .contracte .signatures, .certificat .signatures:not(.una) { justify-content: space-between; }
  .rol { display: block; font-size: 8.5pt; color: #555; margin-bottom: 2px; }
  .certificat { font-size: 11.5pt; line-height: 1.75; }
  .certificat .signes { margin-top: 26mm; }
  .contracte { font-size: 10pt; line-height: 1.45; }
  .contracte .titol { margin: 12px 0 10px; }
  .contracte .paper th, .contracte .paper td { height: 7mm; padding: 3px 7px; }
  .contracte .lloc { margin: 8px 0 16mm; }
  .requadre { margin-top: 8mm; border: 1px solid #b5bfcd; padding: 6px 9px; display: flex; flex-wrap: wrap; gap: 5px 14px; font-size: 9pt; align-items: baseline; }
  .requadre strong { flex: 0 0 100%; }
  .rgpd .paper th { width: 32%; white-space: normal; }

  .full-etiquetes { width: 210mm; height: 297mm; background: #fff; color: #111; box-shadow: 0 1px 4px #0003; display: grid; overflow: hidden; box-sizing: border-box; }
  .etiqueta { overflow: hidden; padding: 4mm 5mm; font-size: 10pt; line-height: 1.3; display: flex; flex-direction: column; justify-content: center; }
  .etiqueta strong { font-weight: 600; }
  .vores .etiqueta { outline: 1px dashed #c9d2df; outline-offset: -1px; }

  @media print {
    .full { box-shadow: none; width: auto; min-height: 0; padding: 0; break-after: page; }
    .full:last-child { break-after: auto; }
    .full-etiquetes { box-shadow: none; break-after: page; }
    .full-etiquetes:last-child { break-after: auto; }
    .vores .etiqueta { outline: none; }
    .llistat tr { break-inside: avoid; }
    .llistat thead { display: table-header-group; }
    .paper th, .llistat th, tr.destacat td, tfoot td, blockquote { -webkit-print-color-adjust: exact; print-color-adjust: exact; }
  }
</style>
