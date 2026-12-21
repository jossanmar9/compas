// Importació des d'Excel o CSV
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------- Importació ---------- */

#[tauri::command]
pub(crate) fn tipus_importacio(app: State<App>) -> Vec<TipusImportacio> {
    bloqueja(&app).tipus_importacio()
}

#[tauri::command]
pub(crate) fn camps_importacio(app: State<App>, tipus: String) -> Vec<(String, String)> {
    bloqueja(&app).camps_importacio(&tipus)
}

#[tauri::command]
pub(crate) async fn llegeix_importacio(app: State<'_, App>, cami: String, tipus: String, capcalera: bool) -> R<Importacio> {
    bloqueja(&app).llegeix_importacio(std::path::Path::new(&cami), &tipus, capcalera)
}

#[tauri::command]
pub(crate) async fn revisa_importacio(app: State<'_, App>, imp: Importacio) -> R<Revisio> {
    bloqueja(&app).revisa_importacio(&imp)
}

#[tauri::command]
pub(crate) async fn executa_importacio(app: State<'_, App>, imp: Importacio, mateixa: Vec<usize>) -> R<ResultatImportacio> {
    bloqueja(&app).executa_importacio(&imp, &mateixa)
}

#[tauri::command]
pub(crate) async fn plantilla_importacio(app: State<'_, App>, tipus: String, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).plantilla_importacio(&tipus)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}
