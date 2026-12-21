// Usuaris i recuperació de l'accés
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------------- Usuaris i recuperació ---------------- */

#[tauri::command]
pub(crate) async fn usuaris(app: State<'_, App>) -> R<Vec<UsuariFila>> {
    bloqueja(&app).usuaris()
}

#[tauri::command]
pub(crate) async fn desa_usuari(app: State<'_, App>, usuari: DadesUsuari) -> R<i64> {
    bloqueja(&app).desa_usuari(&usuari)
}

#[tauri::command]
pub(crate) async fn elimina_usuari(app: State<'_, App>, id: i64) -> R<()> {
    bloqueja(&app).amb_desfer(|c| c.elimina_usuari(id))
}

#[tauri::command]
pub(crate) async fn estat_codi(app: State<'_, App>) -> R<EstatCodi> {
    bloqueja(&app).estat_codi()
}

#[tauri::command]
pub(crate) async fn genera_codi(app: State<'_, App>) -> R<String> {
    bloqueja(&app).genera_codi()
}

#[tauri::command]
pub(crate) fn fitxer_recuperacio(app: State<App>) -> bool {
    bloqueja(&app).fitxer_recuperacio().is_some()
}

#[tauri::command]
pub(crate) async fn recupera_acces(app: State<'_, App>, dades: Recuperacio) -> R<String> {
    bloqueja(&app).recupera_acces(&dades)
}
