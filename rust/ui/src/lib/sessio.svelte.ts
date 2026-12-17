// Estat de l'app (entitat, qui ha entrat) i avisos breus
// SPDX-License-Identifier: AGPL-3.0-or-later
import type { Estat } from './api';

export const app = $state<{ estat: Estat | null; avis: { text: string; tipus: 'ok' | 'error' } | null }>({ estat: null, avis: null });

let temps: ReturnType<typeof setTimeout> | undefined;
export function avisa(text: string, tipus: 'ok' | 'error' = 'ok') {
  app.avis = { text, tipus };
  clearTimeout(temps);
  temps = setTimeout(() => (app.avis = null), 5000);
}

export function pot(capacitat: string): boolean {
  return !!app.estat?.usuari?.capacitats.includes(capacitat);
}
