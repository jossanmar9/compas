// Captures de pantalla per als manuals i la web (només en desenvolupament, amb COMPAS_CAPTURES):
// l'app recorre una llista de pantalles, fa el que cal en cada una i en guarda una imatge.
// SPDX-License-Identifier: AGPL-3.0-or-later
import { invoke } from '@tauri-apps/api/core';

interface Pas {
  ruta: string;
  fitxer: string;
  espera?: number;
  /** «ajuda», «cerca:text», «escriu:selector=text», «clic:selector», «scroll:px», «baix» */
  accions?: string[];
}

const dorm = (ms: number) => new Promise((r) => setTimeout(r, ms));

function escriu(el: HTMLInputElement | null, text: string) {
  if (!el) return;
  el.focus();
  el.value = text;
  el.dispatchEvent(new Event('input', { bubbles: true }));
}

async function fes(a: string) {
  const [tipus, ...resta] = a.split(':');
  const arg = resta.join(':');
  const q = <T extends Element>(s: string) => document.querySelector<T>(s);
  if (tipus === 'ajuda') q<HTMLButtonElement>('.barra-dalt .ajuda-boto, .barra-dalt button[aria-expanded]')?.click();
  else if (tipus === 'cerca') escriu(q<HTMLInputElement>('.barra-dalt input[role="combobox"], .cerca input'), arg);
  else if (tipus === 'escriu') {
    const i = arg.indexOf('=');
    escriu(q<HTMLInputElement>(arg.slice(0, i)), arg.slice(i + 1));
  } else if (tipus === 'clic') q<HTMLElement>(arg)?.click();
  else if (tipus === 'scroll') window.scrollTo(0, Number(arg));
  else if (tipus === 'baix') window.scrollTo(0, document.body.scrollHeight);
  else if (tipus === 'focus') q<HTMLElement>(arg)?.focus();
  else if (tipus === 'espera') await dorm(Number(arg));
  else if (tipus === 'validacio') {
    // Per a provar els avisos: el missatge que donaria el navegador, escrit davall del camp
    const el = q<HTMLInputElement>(arg);
    if (!el) return;
    el.reportValidity();
    const d = document.createElement('p');
    d.className = 'avis error';
    d.textContent = el.validationMessage || '(vàlid)';
    el.insertAdjacentElement('afterend', d);
  }
}

export async function captures() {
  const pla = await invoke<Pas[] | null>('pla_captures');
  if (!pla) return;
  for (const p of pla) {
    location.hash = p.ruta;
    await dorm(p.espera ?? 1400);
    window.scrollTo(0, 0);
    for (const a of p.accions ?? []) {
      await fes(a);
      await dorm(500);
    }
    (document.activeElement as HTMLElement | null)?.blur?.();
    if (p.accions?.some((a) => a.startsWith('cerca') || a.startsWith('focus'))) {
      // la cerca necessita el focus per a mostrar els resultats
      await fes(p.accions.find((a) => a.startsWith('cerca') || a.startsWith('focus'))!);
      await dorm(700);
    }
    await dorm(300);
    await invoke('captura', { fitxer: p.fitxer });
  }
  await invoke('captura', { fitxer: null });
}
