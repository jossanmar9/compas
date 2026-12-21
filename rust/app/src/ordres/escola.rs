// Escola: notes, horari, butlletins, altes i pas de curs
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------- Escola ---------- */

#[tauri::command]
pub(crate) fn full_notes(app: State<App>, grup: Option<i64>, periode: Option<i64>) -> R<FullNotes> {
    bloqueja(&app).full_notes(grup, periode)
}

#[tauri::command]
pub(crate) fn desa_notes(app: State<App>, grup: i64, periode: i64, notes: Vec<Nota>) -> R<()> {
    bloqueja(&app).desa_notes(grup, periode, &notes)
}

#[tauri::command]
pub(crate) fn horari(app: State<App>, curs: Option<i64>, professor: Option<i64>, aula: Option<i64>) -> R<Horari> {
    bloqueja(&app).horari(curs, professor, aula)
}

#[tauri::command]
pub(crate) fn opcions_butlleti(app: State<App>, curs: i64) -> R<OpcionsButlleti> {
    bloqueja(&app).opcions_butlleti(curs)
}

#[tauri::command]
pub(crate) fn butlletins(app: State<App>, demanda: DemandaButlleti) -> R<Butlletins> {
    bloqueja(&app).butlletins(&demanda)
}

#[tauri::command]
pub(crate) fn prepara_alta(app: State<App>, persona: Option<i64>) -> R<PreparaAlta> {
    bloqueja(&app).prepara_alta(persona)
}

#[tauri::command]
pub(crate) fn alta_alumne(app: State<App>, dades: DadesAlta) -> R<ResultatAlta> {
    bloqueja(&app).alta_alumne(&dades)
}

#[tauri::command]
pub(crate) fn prepara_pas_curs(app: State<App>, curs: i64) -> R<PreparaPas> {
    bloqueja(&app).prepara_pas_curs(curs)
}

#[tauri::command]
pub(crate) fn passa_curs(app: State<App>, curs: i64, dades: DadesPas) -> R<ResultatPas> {
    bloqueja(&app).passa_curs(curs, &dades)
}
