// Textos: els mateixos de la versió PHP (més els propis de l'app), ja amb el vocabulari del tipus d'entitat
// SPDX-License-Identifier: AGPL-3.0-or-later
import { api } from './api';

export const textos = $state<{ t: Record<string, string>; idioma: string }>({ t: {}, idioma: 'ca' });

export async function carregaTextos(idioma: string) {
  textos.t = await api.textos();
  textos.idioma = idioma;
  document.documentElement.lang = idioma;
}

/** Com t() de PHP: %s, %d i %1$s */
export function t(clau: string, ...args: (string | number)[]): string {
  const s = textos.t[clau] ?? clau;
  if (!args.length) return s;
  let i = 0;
  return s.replace(/%%|%(\d+)\$[sd]|%[sdu]/g, (m, pos) => {
    if (m === '%%') return '%';
    const v = pos ? args[Number(pos) - 1] : args[i++];
    return v === undefined ? '' : String(v);
  });
}

/** Amb el número: si és 1 i hi ha la forma en singular (clau_1), la fa servir */
export function tn(clau: string, n: number): string {
  return t(n === 1 && textos.t[clau + '_1'] ? clau + '_1' : clau, n);
}

export function dataLlegible(d: string | null | undefined): string {
  if (!d) return '';
  const [a, m, dia] = d.slice(0, 10).split('-');
  return a && m && dia ? `${Number(dia)}/${Number(m)}/${a}` : d;
}
