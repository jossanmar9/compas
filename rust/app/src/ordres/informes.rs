// Documents i informes
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------- Documents, informes i pantalles de l'associació ---------- */

#[tauri::command]
pub(crate) async fn document(app: State<'_, App>, demanda: DemandaDocument) -> R<Document> {
    bloqueja(&app).document(&demanda)
}

#[tauri::command]
pub(crate) fn informes(app: State<App>) -> Vec<EntradaInforme> {
    bloqueja(&app).informes()
}

#[tauri::command]
pub(crate) async fn informe(app: State<'_, App>, clau: String, params: Params) -> R<PaginaInforme> {
    bloqueja(&app).informe(&clau, &params)
}

#[tauri::command]
pub(crate) async fn doc_informe(app: State<'_, App>, clau: String, params: Params) -> R<Document> {
    bloqueja(&app).doc_informe(&clau, &params)
}

#[tauri::command]
pub(crate) async fn csv_informe(app: State<'_, App>, clau: String, params: Params, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_informe(&clau, &params)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
pub(crate) async fn resum_etiquetes(app: State<'_, App>) -> R<Vec<ResumEtiquetes>> {
    bloqueja(&app).resum_etiquetes()
}

#[tauri::command]
pub(crate) async fn doc_etiquetes(
    app: State<'_, App>,
    qui: String,
    format: String,
    salta: usize,
    nomes_adreca: bool,
    vores: bool,
) -> R<Document> {
    bloqueja(&app).doc_etiquetes(&qui, &format, salta, nomes_adreca, vores)
}
