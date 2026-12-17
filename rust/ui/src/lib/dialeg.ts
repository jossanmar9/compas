// Confirmacions amb el diàleg del sistema (window.confirm no funciona igual a tots els sistemes)
// SPDX-License-Identifier: AGPL-3.0-or-later
import { ask } from '@tauri-apps/plugin-dialog';

export function confirma(text: string): Promise<boolean> {
  return ask(text, { title: 'Compàs', kind: 'warning' });
}

export function midaLlegible(bytes: number): string {
  return bytes >= 1048576 ? (bytes / 1048576).toFixed(1).replace('.', ',') + ' MB' : Math.round(bytes / 1024) + ' KB';
}
