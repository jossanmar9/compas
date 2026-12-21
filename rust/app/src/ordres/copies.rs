// Còpies de seguretat
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------------- Còpies de seguretat ---------------- */

#[tauri::command]
pub(crate) fn estat_copies(app: State<App>) -> R<EstatCopies> {
    bloqueja(&app).estat_copies()
}

#[tauri::command]
pub(crate) fn fes_copia(app: State<App>) -> R<(String, Option<String>)> {
    bloqueja(&app).fes_copia_manual()
}

#[tauri::command]
pub(crate) fn desa_copia_a(app: State<App>, desti: String) -> R<()> {
    bloqueja(&app).desa_copia_a(&PathBuf::from(desti))
}

#[tauri::command]
pub(crate) fn elimina_copia(app: State<App>, nom: String) -> R<()> {
    bloqueja(&app).elimina_copia(&nom)
}

#[tauri::command]
pub(crate) fn configura_copies(app: State<App>, config: ConfigCopies) -> R<()> {
    bloqueja(&app).configura_copies(&config)
}

#[tauri::command]
pub(crate) fn restaura_fitxer(app: State<App>, fitxer: String, contrasenya: Option<String>) -> R<()> {
    bloqueja(&app).restaura(&PathBuf::from(fitxer), contrasenya.as_deref())
}

#[tauri::command]
pub(crate) fn restaura_copia(app: State<App>, nom: String) -> R<()> {
    bloqueja(&app).restaura_de_la_llista(&nom)
}

#[tauri::command]
pub(crate) fn es_xifrat(fitxer: String) -> bool {
    compas_core::xifrat::es_xifrat(&PathBuf::from(fitxer))
}
