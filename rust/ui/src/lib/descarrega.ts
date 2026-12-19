// Guarda un fitxer que fa el nucli: primer en demana el nom, després pregunta on guardar-lo i el guarda
// SPDX-License-Identifier: AGPL-3.0-or-later
import { desaFitxer } from './fitxers';
import { comError } from './api';
import { t } from './i18n.svelte';
import { avisa } from './sessio.svelte';

export async function descarrega(fes: (desti: string | null) => Promise<string>) {
  try {
    const nom = await fes(null);
    if (await desaFitxer(nom, (d) => fes(d))) avisa(t('desat'));
  } catch (x) {
    avisa(comError(x).missatge, 'error');
  }
}
