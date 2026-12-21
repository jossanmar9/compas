<script lang="ts">
  // Una icona de Compàs: peces planes com les del logotip, i una peça del color de la secció.
  // Són decoratives: el text del costat ja diu què és. Es fan amb eines/logo/fes-icones.py.
  // SPDX-License-Identifier: AGPL-3.0-or-later
  import { ICONES, PECES } from '../lib/icones';

  // nom: la icona; color: blau, verd, groc, taronja, roig o lila (si no se'n dona, la peça va del color del text)
  // peca: en lloc d'una icona, el logotip amb només eixa peça encesa (0–5), per als grups del menú; 'totes' = el logotip sencer
  let { nom = '', color = '', peca = undefined, mida = 20 }: { nom?: string; color?: string; peca?: number | 'totes'; mida?: number } = $props();
  const COLORS = ['blau', 'verd', 'groc', 'taronja', 'roig', 'lila'];
  const i = $derived(ICONES[nom]);
</script>

{#if peca !== undefined}
  <svg class="icona" viewBox="0 0 24 24" width={mida} height={mida} aria-hidden="true" focusable="false">
    {#each PECES as d, k}
      <path {d} fill={peca === 'totes' || peca === k ? `var(--c-${COLORS[k]})` : 'currentColor'} opacity={peca === 'totes' || peca === k ? 1 : 0.22} />
    {/each}
  </svg>
{:else if i}
  <svg class="icona" viewBox="0 0 24 24" width={mida} height={mida} aria-hidden="true" focusable="false">
    <path d={i.m} fill="currentColor" fill-rule="evenodd" />
    {#if i.a}<path d={i.a} fill={color ? `var(--c-${color})` : 'currentColor'} fill-rule="evenodd" />{/if}
  </svg>
{/if}

<style>
  .icona { flex: none; display: block; }
</style>
