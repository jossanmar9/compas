<script lang="ts">
  // Gràfica senzilla per anys: línies (persones) o barres agrupades (diners).
  // Una sola escala, colors en ordre fix, nom de cada sèrie al costat, informació en passar per damunt
  // i, davall, les xifres en una taula per a qui no veu bé la gràfica.
  import { t } from '../lib/i18n.svelte';

  interface Serie { nom: string; valors: number[] }
  let {
    titol,
    etiquetes,
    series,
    tipus = 'linia',
    format = (x: number) => String(x),
  }: { titol: string; etiquetes: string[]; series: Serie[]; tipus?: 'linia' | 'barres'; format?: (x: number) => string } = $props();

  // L'amplada real de la gràfica: així els textos tenen sempre la mateixa mida, també en el mòbil
  let ampleReal = $state(640);
  const W = $derived(Math.max(300, Math.round(ampleReal)));
  const H = 260;

  const maxim = $derived(Math.max(1, ...series.flatMap((s) => s.valors)));
  // Un màxim «rodó» per a les línies de referència
  const escala = $derived.by(() => {
    const p = Math.pow(10, Math.floor(Math.log10(maxim)));
    const pas = [1, 2, 2.5, 5, 10].map((m) => m * p).find((x) => maxim / x <= 5) ?? p * 10;
    const top = Math.ceil(maxim / pas) * pas;
    const marques: number[] = [];
    for (let v = 0; v <= top + pas / 2; v += pas) marques.push(v);
    return { top, marques };
  });
  // El marge esquerre, segons com d'ample és el número més llarg de l'eix
  const marge = $derived({ e: 14 + 7.5 * Math.max(...escala.marques.map((m) => format(m).length)), d: tipus === 'linia' ? 110 : 16, s: 16, i: 32 });
  const ample = $derived(W - marge.e - marge.d);
  const alt = $derived(H - marge.s - marge.i);
  const y = (v: number) => marge.s + alt - (v / escala.top) * alt;
  const banda = $derived(ample / Math.max(1, etiquetes.length));
  const xc = (i: number) => marge.e + banda * i + banda / 2;

  let sobre = $state<number | null>(null);
  function mou(e: PointerEvent) {
    const svg = e.currentTarget as SVGSVGElement;
    const r = svg.getBoundingClientRect();
    const x = ((e.clientX - r.left) / r.width) * W - marge.e;
    const i = Math.floor(x / banda);
    sobre = i >= 0 && i < etiquetes.length ? i : null;
  }

  // Les etiquetes del final de cada línia, separades perquè no es xafen
  const finals = $derived.by(() => {
    if (tipus !== 'linia' || !etiquetes.length) return [];
    const n = etiquetes.length - 1;
    const v = series.map((s, i) => ({ i, y: y(s.valors[n] ?? 0) })).sort((a, b) => a.y - b.y);
    for (let k = 1; k < v.length; k++) if (v[k].y - v[k - 1].y < 16) v[k].y = v[k - 1].y + 16;
    return v;
  });
</script>

<figure class="grafica">
  <figcaption>{titol}</figcaption>
  {#if tipus === 'barres' && series.length > 1}
    <ul class="llegenda">
      {#each series as s, i}<li><span class="mostra s{i + 1}"></span>{s.nom}</li>{/each}
    </ul>
  {/if}
  <div class="lloc" bind:clientWidth={ampleReal}>
    <svg viewBox="0 0 {W} {H}" role="img" aria-label={titol} onpointermove={mou} onpointerleave={() => (sobre = null)}>
      {#each escala.marques as m}
        <line class="reixa" x1={marge.e} x2={W - marge.d} y1={y(m)} y2={y(m)} />
        <text class="eix" x={marge.e - 8} y={y(m) + 4} text-anchor="end">{format(m)}</text>
      {/each}
      {#each etiquetes as e, i}
        <text class="eix" x={xc(i)} y={H - 10} text-anchor="middle">{e}</text>
      {/each}
      {#if sobre !== null}
        <rect class="focus" x={marge.e + banda * sobre} y={marge.s} width={banda} height={alt} />
      {/if}
      {#if tipus === 'barres'}
        {const n = $derived(series.length)}
        {const gruix = $derived(Math.min(28, (banda * 0.7) / n))}
        {#each series as s, k}
          {#each s.valors as v, i}
            {const x = $derived(xc(i) - (gruix * n + 2 * (n - 1)) / 2 + k * (gruix + 2))}
            {const h = $derived(Math.max(0, y(0) - y(v)))}
            {#if h > 0}<path class="s{k + 1}" d="M{x},{y(0)} v{-Math.max(0, h - 4)} q0,-4 4,-4 h{gruix - 8} q4,0 4,4 v{Math.max(0, h - 4)} z" />{/if}
          {/each}
        {/each}
      {:else}
        {#each series as s, k}
          <polyline class="l{k + 1}" points={s.valors.map((v, i) => `${xc(i)},${y(v)}`).join(' ')} />
          {#each s.valors as v, i}<circle class="p{k + 1}" cx={xc(i)} cy={y(v)} r={sobre === i ? 5 : 4} />{/each}
        {/each}
        {#each finals as f}
          <text class="nom" x={xc(etiquetes.length - 1) + 10} y={f.y + 4}>{series[f.i].nom}</text>
        {/each}
      {/if}
      <line class="base" x1={marge.e} x2={W - marge.d} y1={y(0)} y2={y(0)} />
    </svg>
    {#if sobre !== null}
      <div class="info" style="left: {(xc(sobre) / W) * 100}%">
        <strong>{etiquetes[sobre]}</strong>
        {#each series as s, k}<span><i class="mostra s{k + 1}"></i>{s.nom}: <b>{format(s.valors[sobre] ?? 0)}</b></span>{/each}
      </div>
    {/if}
  </div>
  <details>
    <summary>{t('graf.xifres')}</summary>
    <table class="taula">
      <thead><tr><th></th>{#each etiquetes as e}<th class="num">{e}</th>{/each}</tr></thead>
      <tbody>
        {#each series as s}
          <tr><th scope="row">{s.nom}</th>{#each s.valors as v}<td class="num">{format(v)}</td>{/each}</tr>
        {/each}
      </tbody>
    </table>
  </details>
</figure>

<style>
  .grafica {
    margin: 0;
    --s1: #257de0;
    --s2: #f47230;
    --s3: #00b894;
  }
  @media (prefers-color-scheme: dark) {
    .grafica { --s1: #338ced; --s2: #e76624; --s3: #00a888; }
  }
  figcaption { font-weight: 700; margin-bottom: 6px; }
  .lloc { position: relative; }
  svg { width: 100%; height: auto; display: block; touch-action: pan-y; font-family: var(--lletra); }
  .reixa { stroke: var(--linia); stroke-width: 1; }
  .base { stroke: var(--linia-forta); stroke-width: 1; }
  .eix { fill: var(--suau); font-size: 12px; font-variant-numeric: tabular-nums; }
  .nom { fill: var(--tinta); font-size: 13px; }
  .focus { fill: var(--tinta); opacity: .05; }
  .s1 { fill: var(--s1); } .s2 { fill: var(--s2); } .s3 { fill: var(--s3); }
  polyline { fill: none; stroke-width: 2; stroke-linejoin: round; }
  .l1 { stroke: var(--s1); } .l2 { stroke: var(--s2); } .l3 { stroke: var(--s3); }
  circle { stroke: var(--superficie); stroke-width: 2; }
  .p1 { fill: var(--s1); } .p2 { fill: var(--s2); } .p3 { fill: var(--s3); }
  .llegenda { display: flex; gap: 16px; list-style: none; padding: 0; margin: 0 0 4px; color: var(--tinta); font-size: .9375rem; }
  .llegenda li { display: flex; align-items: center; gap: 6px; }
  .mostra { display: inline-block; width: 12px; height: 12px; border-radius: 3px; }
  .mostra.s1 { background: var(--s1); } .mostra.s2 { background: var(--s2); } .mostra.s3 { background: var(--s3); }
  .info {
    position: absolute; top: 4px; transform: translateX(-50%); pointer-events: none;
    background: var(--superficie); border: 1px solid var(--linia-forta); border-radius: var(--radi-petit);
    padding: 6px 10px; font-size: .875rem; display: flex; flex-direction: column; gap: 2px; white-space: nowrap;
    box-shadow: 0 2px 8px rgb(0 0 0 / .08);
  }
  .info .mostra { width: 10px; height: 10px; margin-right: 6px; }
  .info b { font-variant-numeric: tabular-nums; }
  details { margin-top: 6px; }
  summary { cursor: pointer; color: var(--suau); font-size: .9375rem; }
  .num { text-align: right; font-variant-numeric: tabular-nums; }
  @media (forced-colors: active) {
    polyline, .base { stroke: CanvasText; }
    path, circle { fill: CanvasText; }
  }
</style>
