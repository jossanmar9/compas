<script lang="ts">
  // El codi de recuperació acabat de crear: només es mostra esta vegada
  import { t } from '../lib/i18n.svelte';
  let { codi, onfet }: { codi: string; onfet: () => void } = $props();
</script>

<section class="codi-nou" aria-labelledby="titol-codi">
  <h1 id="titol-codi">{t('recup.titol')}</h1>
  <p>{t('recup.guarda')}</p>
  <p class="codi" aria-label={codi.split('').join(' ')}>{codi}</p>
  <p class="suau">{t('recup.on_guardar')}</p>
  <button onclick={onfet}>{t('recup.guardat')}</button>
</section>

<style>
  .codi-nou { max-width: 640px; }
  .codi { font-size: 2rem; font-weight: 700; letter-spacing: .08em; font-variant-numeric: tabular-nums; padding: 18px 22px; border: 2px dashed var(--llauto); border-radius: var(--radi); display: inline-block; background: var(--superficie); }
</style>
