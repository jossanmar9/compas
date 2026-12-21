// Entitats genèriques: llistes, fitxes i formularis
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------- Entitats genèriques (escola i les que vindran) ---------- */

#[tauri::command]
pub(crate) fn esquema(app: State<App>, entitat: String) -> R<Esquema> {
    bloqueja(&app).esquema(&entitat)
}

#[tauri::command]
pub(crate) fn llista(app: State<App>, entitat: String, filtre: FiltreLlista) -> R<Pagina<Valors>> {
    bloqueja(&app).llista(&entitat, &filtre)
}

#[tauri::command]
pub(crate) fn fila(app: State<App>, entitat: String, id: i64) -> R<Valors> {
    bloqueja(&app).fila(&entitat, id)
}

#[tauri::command]
pub(crate) fn desa_fila(app: State<App>, entitat: String, id: Option<i64>, dades: Valors) -> R<i64> {
    bloqueja(&app).desa_fila(&entitat, id, &dades)
}

#[tauri::command]
pub(crate) fn elimina_fila(app: State<App>, entitat: String, id: i64) -> R<()> {
    bloqueja(&app).amb_desfer(|c| c.elimina_fila(&entitat, id))
}

#[tauri::command]
pub(crate) fn opcions_ref(app: State<App>, entitat: String) -> R<Vec<(i64, String)>> {
    let c = bloqueja(&app);
    if c.usuari().is_none() {
        return Err(Error::SenseSessio(c.t("err.sessio")));
    }
    c.opcions_ref(&entitat)
}

#[tauri::command]
pub(crate) fn curs_actual(app: State<App>) -> R<Option<i64>> {
    bloqueja(&app).curs_actual()
}
