// Persones, socis i la pantalla d'inici
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

#[tauri::command]
pub(crate) async fn resum(app: State<'_, App>) -> R<Resum> {
    bloqueja(&app).resum()
}

#[tauri::command]
pub(crate) async fn persones(app: State<'_, App>, filtre: FiltrePersones) -> R<Pagina<PersonaFitxa>> {
    bloqueja(&app).persones(&filtre)
}

#[tauri::command]
pub(crate) async fn persona(app: State<'_, App>, id: i64) -> R<PersonaFitxa> {
    bloqueja(&app).persona(id)
}

#[tauri::command]
pub(crate) async fn desa_persona(app: State<'_, App>, persona: Persona) -> R<i64> {
    bloqueja(&app).desa_persona(&persona)
}

#[tauri::command]
pub(crate) async fn elimina_persona(app: State<'_, App>, id: i64) -> R<()> {
    bloqueja(&app).amb_desfer(|c| c.elimina_persona(id))
}

#[tauri::command]
pub(crate) async fn persones_semblants(app: State<'_, App>, persona: Persona) -> R<Vec<PersonaFitxa>> {
    bloqueja(&app).persones_semblants(&persona)
}

#[tauri::command]
pub(crate) async fn socis(app: State<'_, App>, filtre: FiltreSocis) -> R<Pagina<SociFitxa>> {
    bloqueja(&app).socis(&filtre)
}

#[tauri::command]
pub(crate) async fn soci(app: State<'_, App>, id: i64) -> R<SociFitxa> {
    bloqueja(&app).soci(id)
}

#[tauri::command]
pub(crate) async fn soci_de(app: State<'_, App>, persona_id: i64) -> R<Option<SociFitxa>> {
    bloqueja(&app).soci_de(persona_id)
}

#[tauri::command]
pub(crate) async fn desa_soci(app: State<'_, App>, soci: Soci) -> R<i64> {
    bloqueja(&app).desa_soci(&soci)
}

#[tauri::command]
pub(crate) async fn baixa_soci(app: State<'_, App>, id: i64, data: Option<String>) -> R<()> {
    bloqueja(&app).amb_desfer(|c| c.baixa_soci(id, data))
}

#[tauri::command]
pub(crate) async fn elimina_soci(app: State<'_, App>, id: i64) -> R<()> {
    bloqueja(&app).amb_desfer(|c| c.elimina_soci(id))
}

#[tauri::command]
pub(crate) async fn tipus_socis(app: State<'_, App>) -> R<Vec<TipusSoci>> {
    bloqueja(&app).tipus_socis()
}

#[tauri::command]
pub(crate) async fn seguent_numero_soci(app: State<'_, App>) -> R<String> {
    bloqueja(&app).seguent_numero_soci()
}

#[tauri::command]
pub(crate) async fn exporta_persona(app: State<'_, App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, x) = bloqueja(&app).exporta_persona(id)?;
    if let Some(d) = desti {
        escriu(&d, &x)?;
    }
    Ok(nom)
}

#[tauri::command]
pub(crate) async fn cessions_actives(app: State<'_, App>, persona: i64) -> R<Vec<(i64, String)>> {
    bloqueja(&app).cessions_actives(persona)
}

#[tauri::command]
pub(crate) async fn inici(app: State<'_, App>) -> R<Inici> {
    bloqueja(&app).inici()
}

#[tauri::command]
pub(crate) async fn cerca_global(app: State<'_, App>, text: String) -> R<Vec<compas_core::cerca::ResultatCerca>> {
    bloqueja(&app).cerca_global(&text)
}

#[tauri::command]
pub(crate) async fn primers_passos(app: State<'_, App>) -> R<compas_core::cerca::PrimersPassos> {
    bloqueja(&app).primers_passos()
}

#[tauri::command]
pub(crate) async fn amaga_primers_passos(app: State<'_, App>, amaga: bool) -> R<()> {
    bloqueja(&app).amaga_primers_passos(amaga)
}
