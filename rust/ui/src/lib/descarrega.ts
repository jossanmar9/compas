// Guarda un fitxer que fa el nucli: primer en demana el nom, després pregunta on guardar-lo i el guarda
// SPDX-License-Identifier: AGPL-3.0-or-later
import { save } from '@tauri-apps/plugin-dialog';
import { comError } from './api';
import { t } from './i18n.svelte';
import { avisa } from './sessio.svelte';

export async function descarrega(fes: (desti: string | null) => Promise<string>) {
  try {
    const nom = await fes(null);
    const desti = await save({ defaultPath: nom });
    if (!desti) return;
    await fes(desti);
    avisa(t('desat'));
  } catch (x) {
    avisa(comError(x).missatge, 'error');
  }
}
