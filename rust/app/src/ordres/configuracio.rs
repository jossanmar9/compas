// Configuració de l'entitat, mòduls i logotip
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------------- Configuració ---------------- */

#[tauri::command]
pub(crate) fn configuracio(app: State<App>) -> R<Configuracio> {
    bloqueja(&app).configuracio()
}

#[tauri::command]
pub(crate) fn desa_configuracio(app: State<App>, config: Configuracio) -> R<Estat> {
    let mut c = bloqueja(&app);
    c.desa_configuracio(&config)?;
    c.estat()
}

#[tauri::command]
pub(crate) fn moduls(app: State<App>) -> R<Vec<Modul>> {
    bloqueja(&app).moduls()
}

#[tauri::command]
pub(crate) fn desa_moduls(app: State<App>, actius: Vec<String>) -> R<()> {
    bloqueja(&app).desa_moduls(&actius)
}

#[tauri::command]
pub(crate) fn logo(app: State<App>) -> R<Option<String>> {
    bloqueja(&app).logo()
}

#[tauri::command]
pub(crate) fn desa_logo(app: State<App>, fitxer: String) -> R<()> {
    bloqueja(&app).desa_logo(&PathBuf::from(fitxer))
}

#[tauri::command]
pub(crate) fn esborra_logo(app: State<App>) -> R<()> {
    bloqueja(&app).esborra_logo()
}

#[tauri::command]
pub(crate) fn info_sistema(app: State<App>) -> R<InfoSistema> {
    bloqueja(&app).info_sistema()
}
