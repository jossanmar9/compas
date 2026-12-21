// Configuració de l'entitat, mòduls i logotip
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------------- Configuració ---------------- */

#[tauri::command]
pub(crate) async fn configuracio(app: State<'_, App>) -> R<Configuracio> {
    bloqueja(&app).configuracio()
}

#[tauri::command]
pub(crate) async fn desa_configuracio(app: State<'_, App>, config: Configuracio) -> R<Estat> {
    let mut c = bloqueja(&app);
    c.desa_configuracio(&config)?;
    c.estat()
}

#[tauri::command]
pub(crate) async fn moduls(app: State<'_, App>) -> R<Vec<Modul>> {
    bloqueja(&app).moduls()
}

#[tauri::command]
pub(crate) async fn desa_moduls(app: State<'_, App>, actius: Vec<String>) -> R<()> {
    bloqueja(&app).desa_moduls(&actius)
}

#[tauri::command]
pub(crate) async fn logo(app: State<'_, App>) -> R<Option<String>> {
    bloqueja(&app).logo()
}

#[tauri::command]
pub(crate) async fn desa_logo(app: State<'_, App>, fitxer: String) -> R<()> {
    bloqueja(&app).desa_logo(&PathBuf::from(fitxer))
}

#[tauri::command]
pub(crate) async fn esborra_logo(app: State<'_, App>) -> R<()> {
    bloqueja(&app).esborra_logo()
}

#[tauri::command]
pub(crate) async fn info_sistema(app: State<'_, App>) -> R<InfoSistema> {
    bloqueja(&app).info_sistema()
}
