// Compàs: Gestió lliure per a associacions — l'app (Tauri): la interfície crida estes ordres i el nucli fa la feina
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::configuracio::{Configuracio, InfoSistema, Modul};
use compas_core::copies::{ConfigCopies, EstatCopies};
use compas_core::entitats::{Esquema, FiltreLlista, Valors};
use compas_core::escola::{
    Butlletins, DadesAlta, DadesPas, DemandaButlleti, FullNotes, Horari, Nota, OpcionsButlleti, PreparaAlta, PreparaPas, ResultatAlta,
    ResultatPas,
};
use compas_core::persones::{FiltrePersones, Persona, PersonaFitxa};
use compas_core::socis::{FiltreSocis, Soci, SociFitxa, TipusSoci};
use compas_core::usuaris::{DadesUsuari, EstatCodi, Recuperacio, UsuariFila};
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
    let mut c = bloqueja(&app);
    let u = c.entra(&usuari, &contrasenya)?;
    // La còpia del dia, la primera vegada que s'entra (si falla, ja es veurà a Còpies de seguretat)
    let _ = c.copia_automatica();
    Ok(u)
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

/* ---------------- Usuaris i recuperació ---------------- */

#[tauri::command]
fn usuaris(app: State<App>) -> R<Vec<UsuariFila>> {
    bloqueja(&app).usuaris()
}

#[tauri::command]
fn desa_usuari(app: State<App>, usuari: DadesUsuari) -> R<i64> {
    bloqueja(&app).desa_usuari(&usuari)
}

#[tauri::command]
fn elimina_usuari(app: State<App>, id: i64) -> R<()> {
    bloqueja(&app).elimina_usuari(id)
}

#[tauri::command]
fn estat_codi(app: State<App>) -> R<EstatCodi> {
    bloqueja(&app).estat_codi()
}

#[tauri::command]
fn genera_codi(app: State<App>) -> R<String> {
    bloqueja(&app).genera_codi()
}

#[tauri::command]
fn fitxer_recuperacio(app: State<App>) -> bool {
    bloqueja(&app).fitxer_recuperacio().is_some()
}

#[tauri::command]
fn recupera_acces(app: State<App>, dades: Recuperacio) -> R<String> {
    bloqueja(&app).recupera_acces(&dades)
}

/* ---------------- Còpies de seguretat ---------------- */

#[tauri::command]
fn estat_copies(app: State<App>) -> R<EstatCopies> {
    bloqueja(&app).estat_copies()
}

#[tauri::command]
fn fes_copia(app: State<App>) -> R<(String, Option<String>)> {
    bloqueja(&app).fes_copia_manual()
}

#[tauri::command]
fn desa_copia_a(app: State<App>, desti: String) -> R<()> {
    bloqueja(&app).desa_copia_a(&PathBuf::from(desti))
}

#[tauri::command]
fn elimina_copia(app: State<App>, nom: String) -> R<()> {
    bloqueja(&app).elimina_copia(&nom)
}

#[tauri::command]
fn configura_copies(app: State<App>, config: ConfigCopies) -> R<()> {
    bloqueja(&app).configura_copies(&config)
}

#[tauri::command]
fn restaura_fitxer(app: State<App>, fitxer: String, contrasenya: Option<String>) -> R<()> {
    bloqueja(&app).restaura(&PathBuf::from(fitxer), contrasenya.as_deref())
}

#[tauri::command]
fn restaura_copia(app: State<App>, nom: String) -> R<()> {
    bloqueja(&app).restaura_de_la_llista(&nom)
}

#[tauri::command]
fn es_xifrat(fitxer: String) -> bool {
    compas_core::xifrat::es_xifrat(&PathBuf::from(fitxer))
}

/* ---------------- Configuració ---------------- */

#[tauri::command]
fn configuracio(app: State<App>) -> R<Configuracio> {
    bloqueja(&app).configuracio()
}

#[tauri::command]
fn desa_configuracio(app: State<App>, config: Configuracio) -> R<Estat> {
    let mut c = bloqueja(&app);
    c.desa_configuracio(&config)?;
    c.estat()
}

#[tauri::command]
fn moduls(app: State<App>) -> R<Vec<Modul>> {
    bloqueja(&app).moduls()
}

#[tauri::command]
fn desa_moduls(app: State<App>, actius: Vec<String>) -> R<()> {
    bloqueja(&app).desa_moduls(&actius)
}

#[tauri::command]
fn logo(app: State<App>) -> R<Option<String>> {
    bloqueja(&app).logo()
}

#[tauri::command]
fn desa_logo(app: State<App>, fitxer: String) -> R<()> {
    bloqueja(&app).desa_logo(&PathBuf::from(fitxer))
}

#[tauri::command]
fn esborra_logo(app: State<App>) -> R<()> {
    bloqueja(&app).esborra_logo()
}

#[tauri::command]
fn info_sistema(app: State<App>) -> R<InfoSistema> {
    bloqueja(&app).info_sistema()
}

/* ---------- Entitats genèriques (escola i les que vindran) ---------- */

#[tauri::command]
fn esquema(app: State<App>, entitat: String) -> R<Esquema> {
    bloqueja(&app).esquema(&entitat)
}

#[tauri::command]
fn llista(app: State<App>, entitat: String, filtre: FiltreLlista) -> R<Pagina<Valors>> {
    bloqueja(&app).llista(&entitat, &filtre)
}

#[tauri::command]
fn fila(app: State<App>, entitat: String, id: i64) -> R<Valors> {
    bloqueja(&app).fila(&entitat, id)
}

#[tauri::command]
fn desa_fila(app: State<App>, entitat: String, id: Option<i64>, dades: Valors) -> R<i64> {
    bloqueja(&app).desa_fila(&entitat, id, &dades)
}

#[tauri::command]
fn elimina_fila(app: State<App>, entitat: String, id: i64) -> R<()> {
    bloqueja(&app).elimina_fila(&entitat, id)
}

#[tauri::command]
fn opcions_ref(app: State<App>, entitat: String) -> R<Vec<(i64, String)>> {
    let c = bloqueja(&app);
    if c.usuari().is_none() {
        return Err(Error::SenseSessio(c.t("err.sessio")));
    }
    c.opcions_ref(&entitat)
}

#[tauri::command]
fn curs_actual(app: State<App>) -> R<Option<i64>> {
    bloqueja(&app).curs_actual()
}

/* ---------- Escola ---------- */

#[tauri::command]
fn full_notes(app: State<App>, grup: Option<i64>, periode: Option<i64>) -> R<FullNotes> {
    bloqueja(&app).full_notes(grup, periode)
}

#[tauri::command]
fn desa_notes(app: State<App>, grup: i64, periode: i64, notes: Vec<Nota>) -> R<()> {
    bloqueja(&app).desa_notes(grup, periode, &notes)
}

#[tauri::command]
fn horari(app: State<App>, curs: Option<i64>, professor: Option<i64>, aula: Option<i64>) -> R<Horari> {
    bloqueja(&app).horari(curs, professor, aula)
}

#[tauri::command]
fn opcions_butlleti(app: State<App>, curs: i64) -> R<OpcionsButlleti> {
    bloqueja(&app).opcions_butlleti(curs)
}

#[tauri::command]
fn butlletins(app: State<App>, demanda: DemandaButlleti) -> R<Butlletins> {
    bloqueja(&app).butlletins(&demanda)
}

#[tauri::command]
fn prepara_alta(app: State<App>, persona: Option<i64>) -> R<PreparaAlta> {
    bloqueja(&app).prepara_alta(persona)
}

#[tauri::command]
fn alta_alumne(app: State<App>, dades: DadesAlta) -> R<ResultatAlta> {
    bloqueja(&app).alta_alumne(&dades)
}

#[tauri::command]
fn prepara_pas_curs(app: State<App>, curs: i64) -> R<PreparaPas> {
    bloqueja(&app).prepara_pas_curs(curs)
}

#[tauri::command]
fn passa_curs(app: State<App>, curs: i64, dades: DadesPas) -> R<ResultatPas> {
    bloqueja(&app).passa_curs(curs, &dades)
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
            carpeta_dades,
            usuaris,
            desa_usuari,
            elimina_usuari,
            estat_codi,
            genera_codi,
            fitxer_recuperacio,
            recupera_acces,
            estat_copies,
            fes_copia,
            desa_copia_a,
            elimina_copia,
            configura_copies,
            restaura_fitxer,
            restaura_copia,
            es_xifrat,
            configuracio,
            desa_configuracio,
            moduls,
            desa_moduls,
            logo,
            desa_logo,
            esborra_logo,
            info_sistema,
            esquema,
            llista,
            fila,
            desa_fila,
            elimina_fila,
            opcions_ref,
            curs_actual,
            full_notes,
            desa_notes,
            horari,
            opcions_butlleti,
            butlletins,
            prepara_alta,
            alta_alumne,
            prepara_pas_curs,
            passa_curs
        ])
        // En tancar la finestra, una còpia si hi ha hagut canvis (com la versió d'ordinador)
        .on_window_event(|finestra, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if let Some(app) = finestra.try_state::<App>() {
                    let _ = bloqueja(&app).copia_en_tancar();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("no s'ha pogut obrir Compàs");
}
