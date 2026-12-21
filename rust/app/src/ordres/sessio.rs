// Entrar i eixir, l'estat general, l'idioma, la configuració inicial, el mode bàsic i desfer
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

#[derive(Serialize)]
pub(crate) struct OpcioTipus {
    clau: String,
    nom: String,
    descripcio: String,
}

/// Desfà l'última cosa esborrada o donada de baixa (si no s'ha fet res més després)
#[tauri::command]
pub(crate) async fn desfes(app: State<'_, App>) -> R<()> {
    bloqueja(&app).desfes()
}

#[tauri::command]
pub(crate) async fn desa_mode_basic(app: State<'_, App>, actiu: bool) -> R<()> {
    bloqueja(&app).desa_mode_basic(actiu)
}

#[tauri::command]
pub(crate) async fn estat(app: State<'_, App>) -> R<Estat> {
    bloqueja(&app).estat()
}

/// Tots els textos de l'idioma actual, amb els noms del tipus d'entitat (socis → fallers…)
#[tauri::command]
pub(crate) fn textos(app: State<App>) -> HashMap<String, String> {
    let c = bloqueja(&app);
    textos::tots(c.idioma(), &c.tipus_entitat())
}

#[tauri::command]
pub(crate) async fn tria_idioma(app: State<'_, App>, idioma: String) -> R<Estat> {
    let mut c = bloqueja(&app);
    c.tria_idioma(&idioma);
    c.estat()
}

#[tauri::command]
pub(crate) fn tipus_entitat(app: State<App>) -> Vec<OpcioTipus> {
    let c = bloqueja(&app);
    let p = textos::paquet(c.idioma());
    p.ordre_tipus
        .iter()
        .filter_map(|k| {
            p.tipus.get(k).map(|t| OpcioTipus {
                clau: k.clone(),
                nom: t.nom.clone(),
                descripcio: t.descripcio.clone(),
            })
        })
        .collect()
}

#[tauri::command]
pub(crate) async fn configura(app: State<'_, App>, dades: ConfiguracioInicial) -> R<String> {
    bloqueja(&app).configura(&dades)
}

#[tauri::command]
pub(crate) async fn entra(app: State<'_, App>, usuari: String, contrasenya: String) -> R<Usuari> {
    let mut c = bloqueja(&app);
    let u = c.entra(&usuari, &contrasenya)?;
    // La còpia del dia, la primera vegada que s'entra (si falla, ja es veurà a Còpies de seguretat)
    let _ = c.copia_automatica();
    Ok(u)
}

#[tauri::command]
pub(crate) async fn surt(app: State<'_, App>) -> R<()> {
    bloqueja(&app).surt()
}

#[tauri::command]
pub(crate) async fn canvia_contrasenya(app: State<'_, App>, actual: String, nova: String, nova2: String) -> R<()> {
    bloqueja(&app).canvia_contrasenya(&actual, &nova, &nova2)
}
