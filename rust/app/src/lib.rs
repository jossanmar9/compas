// Compàs: Gestió lliure per a associacions — l'app (Tauri): la interfície crida estes ordres i el nucli fa la feina
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::persones::{FiltrePersones, Persona, PersonaFitxa};
use compas_core::socis::{FiltreSocis, Soci, SociFitxa, TipusSoci};
use compas_core::{textos, Compas, ConfiguracioInicial, Error, Estat, Pagina, Resum, Usuari};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, State};

/// L'estat de l'app: la base de dades oberta i on és
struct App {
    compas: Mutex<Compas>,
    fitxer: PathBuf,
}

type R<T> = Result<T, Error>;

fn bloqueja<'a>(app: &'a State<App>) -> std::sync::MutexGuard<'a, Compas> {
    // Si una ordre ha petat abans, les dades continuen bé: es continua amb el mateix Compas
    app.compas.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Serialize)]
struct OpcioTipus {
    clau: String,
    nom: String,
    descripcio: String,
}

#[tauri::command]
fn estat(app: State<App>) -> R<Estat> {
    bloqueja(&app).estat()
}

/// Tots els textos de l'idioma actual, amb els noms del tipus d'entitat (socis → fallers…)
#[tauri::command]
fn textos(app: State<App>) -> HashMap<String, String> {
    let c = bloqueja(&app);
    textos::tots(c.idioma(), &c.tipus_entitat())
}

#[tauri::command]
fn tria_idioma(app: State<App>, idioma: String) -> R<Estat> {
    let mut c = bloqueja(&app);
    c.tria_idioma(&idioma);
    c.estat()
}

#[tauri::command]
fn tipus_entitat(app: State<App>) -> Vec<OpcioTipus> {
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
fn configura(app: State<App>, dades: ConfiguracioInicial) -> R<String> {
    bloqueja(&app).configura(&dades)
}

#[tauri::command]
fn entra(app: State<App>, usuari: String, contrasenya: String) -> R<Usuari> {
    bloqueja(&app).entra(&usuari, &contrasenya)
}

#[tauri::command]
fn surt(app: State<App>) -> R<()> {
    bloqueja(&app).surt()
}

#[tauri::command]
fn canvia_contrasenya(app: State<App>, actual: String, nova: String, nova2: String) -> R<()> {
    bloqueja(&app).canvia_contrasenya(&actual, &nova, &nova2)
}

#[tauri::command]
fn resum(app: State<App>) -> R<Resum> {
    bloqueja(&app).resum()
}

#[tauri::command]
fn persones(app: State<App>, filtre: FiltrePersones) -> R<Pagina<PersonaFitxa>> {
    bloqueja(&app).persones(&filtre)
}

#[tauri::command]
fn persona(app: State<App>, id: i64) -> R<PersonaFitxa> {
    bloqueja(&app).persona(id)
}

#[tauri::command]
fn desa_persona(app: State<App>, persona: Persona) -> R<i64> {
    bloqueja(&app).desa_persona(&persona)
}

#[tauri::command]
fn elimina_persona(app: State<App>, id: i64) -> R<()> {
    bloqueja(&app).elimina_persona(id)
}

#[tauri::command]
fn persones_semblants(app: State<App>, persona: Persona) -> R<Vec<PersonaFitxa>> {
    bloqueja(&app).persones_semblants(&persona)
}

#[tauri::command]
fn socis(app: State<App>, filtre: FiltreSocis) -> R<Pagina<SociFitxa>> {
    bloqueja(&app).socis(&filtre)
}

#[tauri::command]
fn soci(app: State<App>, id: i64) -> R<SociFitxa> {
    bloqueja(&app).soci(id)
}

#[tauri::command]
fn soci_de(app: State<App>, persona_id: i64) -> R<Option<SociFitxa>> {
    bloqueja(&app).soci_de(persona_id)
}

#[tauri::command]
fn desa_soci(app: State<App>, soci: Soci) -> R<i64> {
    bloqueja(&app).desa_soci(&soci)
}

#[tauri::command]
fn baixa_soci(app: State<App>, id: i64, data: Option<String>) -> R<()> {
    bloqueja(&app).baixa_soci(id, data)
}

#[tauri::command]
fn elimina_soci(app: State<App>, id: i64) -> R<()> {
    bloqueja(&app).elimina_soci(id)
}

#[tauri::command]
fn tipus_socis(app: State<App>) -> R<Vec<TipusSoci>> {
    bloqueja(&app).tipus_socis()
}

#[tauri::command]
fn seguent_numero_soci(app: State<App>) -> R<String> {
    bloqueja(&app).seguent_numero_soci()
}

/// Obri les dades de Compàs (PHP): una còpia de seguretat (.db) o el compas.db de la carpeta de dades.
/// Només abans de configurar res, o per a l'administrador/a. Les dades d'ara es guarden abans en una còpia.
#[tauri::command]
fn importa_dades(app: State<App>, fitxer: String) -> R<Estat> {
    let mut c = bloqueja(&app);
    if c.installat()? && !c.pot("copia.restaura") {
        return Err(Error::NoPermes(c.t("err.permis")));
    }
    let origen = PathBuf::from(&fitxer);
    if !compas_core::es_base_de_dades_compas(&origen) {
        return Err(Error::validacio(None, c.t("app.err_no_es_compas")));
    }
    // Es tanca la base de dades actual (una de buida en memòria mentrestant) i se'n fa una còpia
    *c = Compas::en_memoria()?;
    if app.fitxer.exists() {
        let copies = app.fitxer.with_file_name("copies");
        std::fs::create_dir_all(&copies)?;
        let nom = format!("compas-{}-abans-importar.db", chrono::Local::now().format("%Y%m%d-%H%M%S"));
        std::fs::copy(&app.fitxer, copies.join(nom))?;
    }
    for s in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(PathBuf::from(format!("{}{s}", app.fitxer.display())));
    }
    std::fs::copy(&origen, &app.fitxer)?;
    *c = Compas::obri(&app.fitxer)?;
    c.estat()
}

#[tauri::command]
fn carpeta_dades(app: State<App>) -> String {
    app.fitxer.parent().map(|p| p.display().to_string()).unwrap_or_default()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Les dades, a la carpeta de l'app (COMPAS_DADES la pot canviar, com a la versió PHP)
            let dir = std::env::var("COMPAS_DADES")
                .map(PathBuf::from)
                .unwrap_or(app.path().app_data_dir()?);
            let fitxer = dir.join("compas.db");
            let compas = Compas::obri(&fitxer).map_err(|e| e.to_string())?;
            app.manage(App {
                compas: Mutex::new(compas),
                fitxer,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            estat,
            textos,
            tria_idioma,
            tipus_entitat,
            configura,
            entra,
            surt,
            canvia_contrasenya,
            resum,
            persones,
            persona,
            desa_persona,
            elimina_persona,
            persones_semblants,
            socis,
            soci,
            soci_de,
            desa_soci,
            baixa_soci,
            elimina_soci,
            tipus_socis,
            seguent_numero_soci,
            importa_dades,
            carpeta_dades
        ])
        .run(tauri::generate_context!())
        .expect("no s'ha pogut obrir Compàs");
}
