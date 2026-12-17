// Navegació mínima amb #ruta?param=valor (funciona igual a l'escriptori i al mòbil)
// SPDX-License-Identifier: AGPL-3.0-or-later

export const ruta = $state<{ nom: string; params: Record<string, string> }>({ nom: 'inici', params: {} });

function llig() {
  const h = decodeURIComponent(location.hash.replace(/^#\/?/, ''));
  const [nom, q] = h.split('?');
  ruta.nom = nom || 'inici';
  ruta.params = Object.fromEntries(new URLSearchParams(q ?? ''));
}

llig();
window.addEventListener('hashchange', llig);

export function vesA(nom: string, params: Record<string, string | number | undefined> = {}) {
  const q = new URLSearchParams(
    Object.entries(params).filter(([, v]) => v !== undefined && v !== '').map(([k, v]) => [k, String(v)]),
  ).toString();
  location.hash = '#/' + nom + (q ? '?' + q : '');
}

export function enllac(nom: string, params: Record<string, string | number | undefined> = {}) {
  const q = new URLSearchParams(
    Object.entries(params).filter(([, v]) => v !== undefined && v !== '').map(([k, v]) => [k, String(v)]),
  ).toString();
  return '#/' + nom + (q ? '?' + q : '');
}
