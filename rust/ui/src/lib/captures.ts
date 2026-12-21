// Captures de pantalla per als manuals i la web (només en desenvolupament, amb COMPAS_CAPTURES):
// l'app recorre una llista de pantalles, fa el que cal en cada una i en guarda una imatge.
// SPDX-License-Identifier: AGPL-3.0-or-later
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow, LogicalSize } from '@tauri-apps/api/window';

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
  } else if (tipus === 'revisa') {
    // Revisió d'accessibilitat (eines/revisa-accessibilitat.py)
    await invoke('revisa_accessibilitat');
    await dorm(2500);
  } else if (tipus === 'clic') q<HTMLElement>(arg)?.click();
  else if (tipus === 'tria') {
    const i = arg.indexOf('=');
    const el = q<HTMLSelectElement>(arg.slice(0, i));
    if (el) {
      el.value = arg.slice(i + 1);
      el.dispatchEvent(new Event('change', { bubbles: true }));
    }
  }
  else if (tipus === 'scroll') window.scrollTo(0, Number(arg));
  else if (tipus === 'baix') window.scrollTo(0, document.body.scrollHeight);
  else if (tipus === 'focus') q<HTMLElement>(arg)?.focus();
  else if (tipus === 'marca') {
    // El botó o camp que cal prémer, ressaltat en taronja (com en els manuals)
    const el = q<HTMLElement>(arg);
    if (el) {
      el.style.outline = '4px solid #f08a24';
      el.style.outlineOffset = '3px';
      el.scrollIntoView({ block: 'center' });
    }
  }
  else if (tipus === 'espera') await dorm(Number(arg));
  else if (tipus === 'mida') {
    // La mida de la finestra (per a vore com queda en un mòbil)
    const [w, h] = arg.split('x').map(Number);
    await getCurrentWindow().setSize(new LogicalSize(w, h));
    await dorm(800);
  }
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

interface Pla {
  /** Sense usuari, no s'entra: les captures de l'entrada o de la configuració inicial */
  usuari?: string;
  contrasenya?: string;
  /** Textos que es canvien en pantalla (les carpetes temporals, per unes de Windows) */
  camins?: [string, string][];
  passos: Pas[];
}

function canviaCamins(camins: [string, string][]) {
  const w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n: Node | null; (n = w.nextNode()); ) {
    for (const [de, a] of camins) if (n.nodeValue?.includes(de)) n.nodeValue = n.nodeValue.split(de).join(a);
  }
  document.querySelectorAll('input').forEach((i) => {
    for (const [de, a] of camins) if (i.value.includes(de)) i.value = i.value.split(de).join(a);
  });
}

/** Comença quan l'app ja està configurada: entra (si cal) i fa les captures */
export async function captures(installat: boolean, entrat: boolean, refresca: () => Promise<void>) {
  const pla = await invoke<Pla | null>('pla_captures');
  if (!pla) return;
  if (installat && !entrat && pla.usuari) {
    await invoke('entra', { usuari: pla.usuari, contrasenya: pla.contrasenya });
    await refresca();
    await dorm(1500);
  }
  for (const p of pla.passos) {
    // Cada pantalla comença neta: sense el que s'haja escrit en la cerca de dalt
    const cerca = document.querySelector<HTMLInputElement>('.barra-dalt input[role="combobox"]');
    if (cerca?.value) escriu(cerca, '');
    if (p.ruta) location.hash = p.ruta;
    await dorm(p.espera ?? 1400);
    window.scrollTo(0, 0);
    document.querySelectorAll<HTMLElement>('[style*="outline"]').forEach((e) => (e.style.outline = ''));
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
    if (pla.camins) canviaCamins(pla.camins);
    // Els avisos de «Desat» i semblants no ixen en les captures
    document.querySelectorAll<HTMLElement>('.avis[role="status"]').forEach((e) => (e.style.visibility = 'hidden'));
    await dorm(300);
    await invoke('captura', { fitxer: p.fitxer });
  }
  await invoke('captura', { fitxer: null });
}
