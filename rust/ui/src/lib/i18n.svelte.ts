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

/** «de soci», «d'alumne» (en castellà, sempre «de») */
export function deNom(nom: string): string {
  return textos.idioma !== 'es' && /^h?[aeiouàèéíïòóúü]/iu.test(nom) ? "d'" + nom : 'de ' + nom;
}

/** Com es mostra un valor d'una fila (dates llegibles, sí/no, el nom de les referències) */
/** «1.234,50 €» */
export function euros(x: number | null | undefined): string {
  if (x === null || x === undefined || Number.isNaN(x)) return '';
  const neg = x < 0;
  const [e, c] = Math.abs(x).toFixed(2).split('.');
  return (neg ? '-' : '') + e.replace(/\B(?=(\d{3})+(?!\d))/g, '.') + ',' + c + ' €';
}

export function valorLlegible(fila: Record<string, unknown>, camp: { nom: string; tipus: { tipus: string }; euros?: boolean }): string {
  const nom = fila[camp.nom + '_nom'];
  if (nom !== undefined && nom !== null) return String(nom);
  const v = fila[camp.nom];
  if (v === null || v === undefined || v === '') return '';
  if (camp.tipus.tipus === 'bool') return v === 1 || v === true ? t('app.si') : '';
  if (camp.tipus.tipus === 'date') return dataLlegible(String(v));
  if (camp.euros) return euros(Number(v));
  if (camp.tipus.tipus === 'decimal') return String(v).replace('.', ',');
  return String(v);
}

/** «7 de març de 2026», «3 d'abril de 2026» */
export function dataLlarga(ymd: string | null | undefined): string {
  const d = ymd && /^\d{4}-\d{2}-\d{2}/.test(ymd) ? ymd : new Date().toISOString().slice(0, 10);
  const [a, m, dia] = d.slice(0, 10).split('-').map(Number);
  const nom = t('mes.' + m);
  return `${dia} ${deNom(nom)} de ${a}`;
}
