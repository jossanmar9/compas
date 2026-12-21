// Còpies de seguretat
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------------- Còpies de seguretat ---------------- */

#[tauri::command]
pub(crate) async fn estat_copies(app: State<'_, App>) -> R<EstatCopies> {
    bloqueja(&app).estat_copies()
}

#[tauri::command]
pub(crate) async fn fes_copia(app: State<'_, App>) -> R<(String, Option<String>)> {
    bloqueja(&app).fes_copia_manual()
}

#[tauri::command]
pub(crate) async fn desa_copia_a(app: State<'_, App>, desti: String) -> R<()> {
    bloqueja(&app).desa_copia_a(&PathBuf::from(desti))
}

#[tauri::command]
pub(crate) async fn elimina_copia(app: State<'_, App>, nom: String) -> R<()> {
    bloqueja(&app).elimina_copia(&nom)
}

#[tauri::command]
pub(crate) async fn configura_copies(app: State<'_, App>, config: ConfigCopies) -> R<()> {
    bloqueja(&app).configura_copies(&config)
}

#[tauri::command]
pub(crate) async fn restaura_fitxer(app: State<'_, App>, fitxer: String, contrasenya: Option<String>) -> R<()> {
    bloqueja(&app).restaura(&PathBuf::from(fitxer), contrasenya.as_deref())
}

#[tauri::command]
pub(crate) async fn restaura_copia(app: State<'_, App>, nom: String) -> R<()> {
    bloqueja(&app).restaura_de_la_llista(&nom)
}

#[tauri::command]
pub(crate) fn es_xifrat(fitxer: String) -> bool {
    compas_core::xifrat::es_xifrat(&PathBuf::from(fitxer))
}
