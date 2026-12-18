<script lang="ts">
  // Ajuda curta de la pantalla: què és i com s'usa. Es pot obrir amb el botó «Ajuda» o amb F1
  import { t, textos } from '../lib/i18n.svelte';

  let { clau }: { clau: string } = $props();
  let oberta = $state(false);
  const text = $derived(textos.t['ajuda_pant.' + clau] ?? null);
  const general = $derived(t('ajuda_pant.general'));

  $effect(() => {
    clau;
    oberta = false;
  });
  $effect(() => {
    const f1 = (e: KeyboardEvent) => {
      if (e.key === 'F1') {
        e.preventDefault();
        oberta = !oberta;
      }
    };
    window.addEventListener('keydown', f1);
    return () => window.removeEventListener('keydown', f1);
  });
</script>

<button class="secundari boto-ajuda" aria-expanded={oberta} aria-controls="ajuda-pantalla" onclick={() => (oberta = !oberta)}>
  <span aria-hidden="true">?</span> {t('app.ajuda')}
</button>
{#if oberta}
  <section id="ajuda-pantalla" class="ajuda" aria-label={t('app.ajuda')}>
    {#each (text ?? general).split('\n').filter(Boolean) as p}<p>{p}</p>{/each}
    <p class="trucs">{t('ajuda_pant.trucs')}</p>
    <button class="enllac" onclick={() => (oberta = false)}>{t('app.tanca')}</button>
  </section>
{/if}

<style>
  .boto-ajuda { min-height: 40px; padding: 6px 14px; }
  .boto-ajuda span {
    display: inline-grid; place-items: center; width: 20px; height: 20px; border-radius: 50%;
    border: 1.5px solid currentColor; font-size: .8125rem; font-weight: 700; margin-right: 4px;
  }
  .ajuda {
    flex-basis: 100%; order: 10; background: var(--superficie); border: 1px solid var(--linia-forta); border-left: 4px solid var(--focus);
    border-radius: var(--radi); padding: 14px 18px; margin-top: 4px;
  }
  .ajuda p { margin: 0 0 8px; max-width: 80ch; }
  .trucs { color: var(--suau); font-size: .875rem; }
</style>
