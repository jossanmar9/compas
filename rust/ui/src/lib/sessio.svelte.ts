// Estat de l'app (entitat, qui ha entrat) i avisos breus
// SPDX-License-Identifier: AGPL-3.0-or-later
import { api, type Estat } from './api';

// avis.desfer: la pàgina on es tornarà si es desfà (l'avís porta el botó «Desfés»)
// versio: puja quan les dades canvien de colp (en desfer), perquè la pàgina es torne a carregar
export const app = $state<{ estat: Estat | null; avis: { text: string; tipus: 'ok' | 'error'; desfer?: string } | null; moduls: string[]; versio: number }>({
  estat: null,
  avis: null,
  moduls: [],
  versio: 0,
});

let temps: ReturnType<typeof setTimeout> | undefined;
export function avisa(text: string, tipus: 'ok' | 'error' = 'ok') {
  app.avis = { text, tipus };
  clearTimeout(temps);
  temps = setTimeout(() => (app.avis = null), 5000);
}

/** Avís després d'esborrar o donar de baixa: porta el botó «Desfés» uns segons */
export function avisaDesfer(text: string) {
  app.avis = { text, tipus: 'ok', desfer: location.hash };
  clearTimeout(temps);
  temps = setTimeout(() => (app.avis = null), 12000);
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

/** Mode bàsic: s'amaga el que és avançat (remeses, mandats, pressupost, banc…) */
export function basic(): boolean {
  return !!app.estat?.basic;
}

export function modul(clau: string): boolean {
  return app.moduls.includes(clau);
}
