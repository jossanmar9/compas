// Triar i desar fitxers igual en l'ordinador i en Android.
// En l'ordinador, els diàlegs donen rutes i el nucli llig o escriu directament.
// En Android donen adreces «content://»: es treballa amb un fitxer temporal de l'app i el nucli no ho nota.
// SPDX-License-Identifier: AGPL-3.0-or-later
import { invoke } from '@tauri-apps/api/core';
import { open, save, type DialogFilter } from '@tauri-apps/plugin-dialog';

let so = '';
/** Es crida una vegada en obrir l'app */
export async function detectaPlataforma() {
  try {
    so = await invoke<string>('plataforma');
  } catch {
    so = '';
  }
  if (mobil()) document.documentElement.classList.add('mobil');
}

/** Android o iOS: sense carpetes, sense obrir fitxers amb altres programes */
export const mobil = () => so === 'android' || so === 'ios';

/** Tria un fitxer per a llegir-lo. Torna una ruta que el nucli pot obrir (o null si es cancel·la) */
export async function triaFitxer(filtres: DialogFilter[] = []): Promise<string | null> {
  // En Android els filtres per extensió no sempre funcionen: es deixa triar qualsevol fitxer i el nucli ja diu si no el sap llegir
  const f = await open({ multiple: false, directory: false, filters: mobil() ? [] : filtres });
  if (typeof f !== 'string') return null;
  const nom = decodeURIComponent(f.split(/[\\/]/).pop() ?? 'fitxer').replace(/^.*:/, '');
  return invoke<string>('porta_fitxer', { cami: f, nom });
}

/**
 * Desa un fitxer que fa el nucli: `fes(desti)` l'escriu en la ruta que se li passa.
 * Torna false si la persona ha cancel·lat.
 */
export async function desaFitxer(nom: string, fes: (desti: string) => Promise<unknown>, filtres: DialogFilter[] = []): Promise<boolean> {
  const desti = await save({ defaultPath: nom, filters: mobil() ? [] : filtres });
  if (!desti) return false;
  if (!desti.startsWith('content://')) {
    await fes(desti);
    return true;
  }
  const temporal = await invoke<string>('temporal', { nom });
  await fes(temporal);
  await invoke('envia_fitxer', { temporal, desti });
  return true;
}

/** Tria una carpeta (només en l'ordinador) */
export async function triaCarpeta(): Promise<string | null> {
  if (mobil()) return null;
  const d = await open({ directory: true, multiple: false });
  return typeof d === 'string' ? d : null;
}

/** Imprimir o guardar en PDF: en Android, amb el servei d'impressió del sistema (el pont de l'app) */
export function imprimeix() {
  const w = window as unknown as { CompasAndroid?: { imprimeix: (titol: string) => void } };
  if (w.CompasAndroid) w.CompasAndroid.imprimeix(document.title || 'Compàs');
  else window.print();
}
