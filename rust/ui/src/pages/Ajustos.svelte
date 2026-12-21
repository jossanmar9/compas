<script lang="ts">
  // Llistes i opcions: el que es prepara una vegada (quotes, tipus de soci, cursos, aules, tipus d'obra…) i després quasi no es toca.
  // Així el menú només té el que es fa cada dia.
  import { t } from '../lib/i18n.svelte';
  import { enllac } from '../lib/rutes.svelte';
  import { basic, modul, pot } from '../lib/sessio.svelte';
  import Icona from '../components/Icona.svelte';

  type Entrada = { href: string; clau: string; cap: string; modul?: string; avancat?: boolean };
  const llista = (e: string, cap: string, m?: string): Entrada => ({ href: enllac('llista', { e }), clau: 'ent.' + e, cap, modul: m });
  // peca: el color de la secció, com en el menú (la peça del logotip); icona: per als que no en tenen
  const grups: { titol: string; peca?: number; icona?: string; entrades: Entrada[] }[] = [
    {
      titol: 'app.perfil', icona: 'compte',
      entrades: [{ href: enllac('compte'), clau: 'ajustos.vista', cap: '' }],
    },
    {
      titol: 'ajustos.entitat', peca: 4,
      entrades: [
        { href: enllac('configuracio'), clau: 'menu.configuracio', cap: 'config.manage' },
        llista('tipus_socis', 'socis.view'),
        llista('categories', 'socis.view'),
      ],
    },
    {
      titol: 'ajustos.diners', peca: 3,
      entrades: [
        { href: enllac('config-economia'), clau: 'ajustos.config_economia', cap: 'economia.edit', modul: 'economia', avancat: true },
        llista('tarifes', 'economia.view', 'economia'),
        llista('formes_pagament', 'economia.view', 'loteria'),
        llista('categories_caixa', 'economia.view', 'caixa'),
        llista('moviments', 'economia.view', 'caixa'),
        { ...llista('organismes', 'economia.view', 'subvencions'), avancat: true },
        { ...llista('requisits_justificacio', 'economia.view', 'subvencions'), avancat: true },
      ],
    },
    {
      titol: 'menu.escola', peca: 1,
      entrades: [
        llista('cursos', 'escola.view', 'escola'),
        llista('assignatures', 'escola.view', 'escola'),
        llista('aules', 'escola.view', 'escola'),
        llista('periodes', 'escola.view', 'escola'),
      ],
    },
    {
      titol: 'ajustos.musica', peca: 2,
      entrades: [llista('tipus_obres', 'agrupacions.view', 'repertori')],
    },
    {
      titol: 'app.administracio', icona: 'ajustos',
      entrades: [
        { href: enllac('usuaris'), clau: 'menu.usuaris', cap: 'usuaris.manage' },
        { href: enllac('copies'), clau: 'menu.copia', cap: 'copia.manage' },
        { href: enllac('proteccio-dades'), clau: 'menu.proteccio', cap: 'config.manage', avancat: true },
      ],
    },
  ];
  const visible = (e: Entrada) => (!e.cap || pot(e.cap)) && (!e.modul || modul(e.modul)) && !(e.avancat && basic());
</script>

<div class="cap-pagina"><h1>{t('menu.ajustos')}</h1></div>
<p class="intro">{t('ajustos.intro')}</p>

<div class="grups">
  {#each grups as g}
    {@const es = g.entrades.filter(visible)}
    {#if es.length}
      <section class="superficie">
        <h2>{#if g.peca !== undefined}<Icona peca={g.peca} />{:else}<Icona nom={g.icona} />{/if}{t(g.titol)}</h2>
        <ul>
          {#each es as e}<li><a href={e.href}>{t(e.clau)}</a><small>{t('ajustos.desc.' + e.clau.replace(/^(ent|menu|ajustos)\./, ''))}</small></li>{/each}
        </ul>
      </section>
    {/if}
  {/each}
</div>

<style>
  .intro { max-width: 70ch; }
  .grups { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 16px; margin-top: 18px; align-items: start; }
  h2 { margin: 0 0 10px; font-size: 1.125rem; display: flex; align-items: center; gap: 9px; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 10px; }
  li { display: grid; gap: 1px; }
  li a { font-weight: 700; }
  small { color: var(--suau); }
</style>
