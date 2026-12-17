// Estat de l'app (entitat, qui ha entrat) i avisos breus
// SPDX-License-Identifier: AGPL-3.0-or-later
import { api, type Estat } from './api';

export const app = $state<{ estat: Estat | null; avis: { text: string; tipus: 'ok' | 'error' } | null; moduls: string[] }>({
  estat: null,
  avis: null,
  moduls: [],
});

let temps: ReturnType<typeof setTimeout> | undefined;
export function avisa(text: string, tipus: 'ok' | 'error' = 'ok') {
  app.avis = { text, tipus };
  clearTimeout(temps);
  temps = setTimeout(() => (app.avis = null), 5000);
}

export function pot(capacitat: string): boolean {
  return !!app.estat?.usuari?.capacitats.includes(capacitat);
}

/** Els mòduls actius (escola, economia…): el menú només mostra els que es fan servir */
export async function carregaModuls() {
  try {
    app.moduls = (await api.moduls()).filter((m) => m.actiu).map((m) => m.clau);
  } catch {
    app.moduls = [];
  }
}

export function modul(clau: string): boolean {
  return app.moduls.includes(clau);
}
