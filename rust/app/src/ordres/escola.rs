// Escola: notes, horari, butlletins, altes i pas de curs
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------- Escola ---------- */

#[tauri::command]
pub(crate) async fn full_notes(app: State<'_, App>, grup: Option<i64>, periode: Option<i64>) -> R<FullNotes> {
    bloqueja(&app).full_notes(grup, periode)
}

#[tauri::command]
pub(crate) async fn desa_notes(app: State<'_, App>, grup: i64, periode: i64, notes: Vec<Nota>) -> R<()> {
    bloqueja(&app).desa_notes(grup, periode, &notes)
}

#[tauri::command]
pub(crate) async fn horari(app: State<'_, App>, curs: Option<i64>, professor: Option<i64>, aula: Option<i64>) -> R<Horari> {
    bloqueja(&app).horari(curs, professor, aula)
}

#[tauri::command]
pub(crate) async fn opcions_butlleti(app: State<'_, App>, curs: i64) -> R<OpcionsButlleti> {
    bloqueja(&app).opcions_butlleti(curs)
}

#[tauri::command]
pub(crate) async fn butlletins(app: State<'_, App>, demanda: DemandaButlleti) -> R<Butlletins> {
    bloqueja(&app).butlletins(&demanda)
}

#[tauri::command]
pub(crate) async fn prepara_alta(app: State<'_, App>, persona: Option<i64>) -> R<PreparaAlta> {
    bloqueja(&app).prepara_alta(persona)
}

#[tauri::command]
pub(crate) async fn alta_alumne(app: State<'_, App>, dades: DadesAlta) -> R<ResultatAlta> {
    bloqueja(&app).alta_alumne(&dades)
}

#[tauri::command]
pub(crate) async fn prepara_pas_curs(app: State<'_, App>, curs: i64) -> R<PreparaPas> {
    bloqueja(&app).prepara_pas_curs(curs)
}

#[tauri::command]
pub(crate) async fn passa_curs(app: State<'_, App>, curs: i64, dades: DadesPas) -> R<ResultatPas> {
    bloqueja(&app).passa_curs(curs, &dades)
}
