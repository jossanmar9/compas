// Molles de pa: d'una fitxa filla (una entrega de loteria, una línia de rebut, un membre…) a la fitxa de la qual penja
// SPDX-License-Identifier: AGPL-3.0-or-later
import type { Esquema, Fila } from './api';
import { t } from './i18n.svelte';
import { enllac } from './rutes.svelte';

/** On porta la fitxa d'una entitat (algunes tenen una pantalla pròpia) */
export function enllacFitxa(e: string, id: number): string {
  if (e === 'loteries') return enllac('loteria', { id });
  if (e === 'remeses') return enllac('remesa', { id });
  if (e === 'persones') return enllac('persona', { id });
  if (e === 'socis') return enllac('soci-form', { id });
  return enllac('fila', { e, id });
}

/** La fitxa de la qual penja esta fila, si en té */
export function pareDe(esquema: Esquema, fila: Fila): { href: string; text: string } | null {
  for (const [e, camp] of esquema.pares) {
    const id = Number(fila[camp]);
    if (!id) continue;
    const nom = fila[camp + '_nom'];
    return { href: enllacFitxa(e, id), text: typeof nom === 'string' && nom ? nom : t('ent1.' + e) };
  }
  return null;
}
