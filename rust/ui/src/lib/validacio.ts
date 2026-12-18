// Els avisos dels formularis («Cal omplir este camp») en l'idioma de Compàs, no en el del sistema.
// El navegador de l'app (WebView) els trau en l'idioma de Windows o de macOS; ací es canvien pels nostres.
// SPDX-License-Identifier: AGPL-3.0-or-later
import { t } from './i18n.svelte';

type Camp = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement;

/** El text de l'avís per a un camp que no és vàlid (o '' si el navegador no en diu res) */
export function missatgeValidacio(c: Camp): string {
  const v = c.validity;
  const input = c instanceof HTMLInputElement ? c : null;
  const tipus = input?.type ?? '';
  if (v.valueMissing) {
    if (c instanceof HTMLSelectElement || tipus === 'radio') return t('valida.tria');
    if (tipus === 'checkbox') return t('valida.marca');
    if (tipus === 'file') return t('valida.fitxer');
    return t('valida.buit');
  }
  if (v.badInput) return tipus === 'number' ? t('valida.numero') : t('valida.data');
  if (v.typeMismatch) {
    if (tipus === 'email') return t('valida.email');
    if (tipus === 'url') return t('valida.url');
    return t('valida.format');
  }
  if (v.tooShort && input) return t('valida.curt', input.minLength, input.value.length);
  if (v.tooLong && input) return t('valida.llarg', input.maxLength, input.value.length);
  if (v.rangeUnderflow && input) return t('valida.minim', mostra(input, input.min));
  if (v.rangeOverflow && input) return t('valida.maxim', mostra(input, input.max));
  if (v.stepMismatch && input) return input.step === '0.01' ? t('valida.decimals') : t('valida.pas', input.step.replace('.', ','));
  if (v.patternMismatch) return c.title ? t('valida.patro_titol', c.title) : t('valida.format');
  if (v.customError) return c.validationMessage;
  return '';
}

/** 2026-03-07 → 7/3/2026; 0.5 → 0,5 */
function mostra(c: HTMLInputElement, x: string): string {
  if (c.type === 'date' && /^\d{4}-\d{2}-\d{2}$/.test(x)) {
    const [a, m, d] = x.split('-').map(Number);
    return `${d}/${m}/${a}`;
  }
  return x.replace('.', ',');
}

/** Una vegada per a tota l'app: cada avís del navegador es canvia pel nostre */
export function avisosEnElNostreIdioma() {
  document.addEventListener(
    'invalid',
    (e) => {
      const c = e.target as Camp;
      if (!('validity' in c)) return;
      // Primer es buida, perquè el missatge d'abans no compte com a error propi
      c.setCustomValidity('');
      if (c.validity.valid) return;
      const m = missatgeValidacio(c);
      if (m) c.setCustomValidity(m);
    },
    true,
  );
  // En escriure, l'avís es lleva: el navegador tornarà a mirar el camp en enviar
  const neteja = (e: Event) => {
    const c = e.target as Camp;
    if (c && 'setCustomValidity' in c) c.setCustomValidity('');
  };
  document.addEventListener('input', neteja, true);
  document.addEventListener('change', neteja, true);
}
