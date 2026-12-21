// Protecció de dades, subvencions, activitats, junta, comunicats i repertori
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

#[tauri::command]
pub(crate) fn estat_rgpd(app: State<App>, anys: Option<i64>) -> R<EstatRgpd> {
    bloqueja(&app).estat_rgpd(anys)
}

#[tauri::command]
pub(crate) fn desa_anys_rgpd(app: State<App>, anys: i64) -> R<()> {
    bloqueja(&app).desa_anys_rgpd(anys)
}

#[tauri::command]
pub(crate) fn anonimitza(app: State<App>, ids: Vec<i64>) -> R<usize> {
    bloqueja(&app).anonimitza(&ids)
}

#[tauri::command]
pub(crate) fn assistencia(app: State<App>, agrupacio: Option<i64>, desti: Option<String>) -> R<String> {
    let (nom, x) = bloqueja(&app).assistencia(agrupacio, None)?;
    if let Some(d) = desti {
        escriu(&d, &x)?;
    }
    Ok(nom)
}

#[tauri::command]
pub(crate) fn csv_subvencio(app: State<App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_subvencio(id)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
pub(crate) fn duplica_subvencio(app: State<App>, id: i64) -> R<i64> {
    bloqueja(&app).duplica_subvencio(id)
}

#[tauri::command]
pub(crate) fn resum_subvencio(app: State<App>, id: i64) -> R<ResumSubvencio> {
    bloqueja(&app).resum_subvencio(id)
}

#[tauri::command]
pub(crate) fn marca_requisits(app: State<App>, id: i64, fets: Vec<i64>) -> R<()> {
    bloqueja(&app).marca_requisits(id, &fets)
}

#[tauri::command]
pub(crate) fn resum_activitat(app: State<App>, id: i64) -> R<ResumActivitat> {
    bloqueja(&app).resum_activitat(id)
}

#[tauri::command]
pub(crate) fn junta(app: State<App>) -> R<Junta> {
    bloqueja(&app).junta()
}

#[tauri::command]
pub(crate) fn desa_mandat_junta(app: State<App>, anys: Option<i64>) -> R<()> {
    bloqueja(&app).desa_mandat_junta(anys)
}

#[tauri::command]
pub(crate) fn tanca_junta(app: State<App>, data: String) -> R<String> {
    bloqueja(&app).tanca_junta(&data)
}

#[tauri::command]
pub(crate) fn destinataris(app: State<App>, grup: Option<String>) -> R<Destinataris> {
    bloqueja(&app).destinataris(grup.as_deref())
}

#[tauri::command]
pub(crate) fn registra_comunicat(app: State<App>, grup: String, data: String, assumpte: String, cos: Option<String>) -> R<i64> {
    bloqueja(&app).registra_comunicat(&grup, &data, &assumpte, cos.as_deref())
}

#[tauri::command]
pub(crate) fn repertori(app: State<App>, filtre: FiltreRepertori) -> R<Repertori> {
    bloqueja(&app).repertori(&filtre)
}

#[tauri::command]
pub(crate) fn doc_repertori(app: State<App>, filtre: FiltreRepertori) -> R<Document> {
    bloqueja(&app).doc_repertori(&filtre)
}

#[tauri::command]
pub(crate) fn csv_repertori(app: State<App>, filtre: FiltreRepertori, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_repertori(&filtre)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
pub(crate) fn obres_agrupacio(app: State<App>, id: i64) -> R<i64> {
    bloqueja(&app).obres_agrupacio(id)
}
