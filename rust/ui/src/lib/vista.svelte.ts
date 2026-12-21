// Com es veu Compàs: la mida de la lletra i el contrast alt.
// Es guarda en este equip per a cada usuari (abans d'entrar, la de l'últim que ha entrat).
// Si el sistema demana més contrast i l'usuari no ha triat res, s'activa sol.
// SPDX-License-Identifier: AGPL-3.0-or-later

/** Les mides de la lletra: normal, gran, molt gran i màxima */
export const MIDES = [1, 1.15, 1.3, 1.5] as const;

export const vista = $state({ mida: 1 as number, contrast: false });

let clau = 'vista';

function llig(k: string): { mida?: number; contrast?: boolean } | null {
  try {
    return JSON.parse(localStorage.getItem(k) ?? 'null');
  } catch {
    return null;
  }
}

function desa() {
  try {
    const v = JSON.stringify({ mida: vista.mida, contrast: vista.contrast });
    localStorage.setItem(clau, v);
    localStorage.setItem('vista', v);
  } catch {
    /* sense memòria: només dura la sessió */
  }
}

/** Posa la mida i el contrast en la pàgina */
function aplica() {
  const html = document.documentElement;
  html.style.setProperty('--escala', String(vista.mida));
  if (vista.contrast) html.setAttribute('data-contrast', 'alt');
  else html.removeAttribute('data-contrast');
}

/** Carrega les preferències de l'usuari que ha entrat (o les generals, si no ha entrat ningú) */
export function carregaVista(usuari?: string | null) {
  clau = usuari ? 'vista:' + usuari : 'vista';
  const v = llig(clau) ?? llig('vista');
  const sistema = typeof matchMedia === 'function' && matchMedia('(prefers-contrast: more)').matches;
  vista.mida = MIDES.includes(v?.mida as (typeof MIDES)[number]) ? (v!.mida as number) : 1;
  vista.contrast = v?.contrast ?? sistema;
  aplica();
}

export function triaMida(m: number) {
  vista.mida = m;
  aplica();
  desa();
}

export function triaContrast(alt: boolean) {
  vista.contrast = alt;
  aplica();
  desa();
}

/** Ctrl + / Ctrl − / Ctrl 0, com en el navegador: un pas amunt o avall, o la mida normal */
export function dreceraMida(e: KeyboardEvent): boolean {
  if (!(e.ctrlKey || e.metaKey) || e.altKey) return false;
  const i = MIDES.indexOf(vista.mida as (typeof MIDES)[number]);
  if (e.key === '+' || e.key === '=') triaMida(MIDES[Math.min(i + 1, MIDES.length - 1)]);
  else if (e.key === '-') triaMida(MIDES[Math.max(i - 1, 0)]);
  else if (e.key === '0') triaMida(1);
  else return false;
  e.preventDefault();
  return true;
}
