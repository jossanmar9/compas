// Compàs: Gestió lliure per a associacions — l'app (Tauri): la interfície crida estes ordres i el nucli fa la feina
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later
use compas_core::banc::{FitxerBanc, MarcaDevolucio, NouMovimentBanc};
use compas_core::caixa::LlibreCaixa;
use compas_core::configuracio::{Configuracio, InfoSistema, Modul};
use compas_core::copies::{ConfigCopies, EstatCopies};
use compas_core::documents::{DemandaDocument, Document};
use compas_core::economia::{
    ConfigEconomia, DemandaRebuts, DetallRemesa, EstatRemeses, MandatDoc, OpcionsGeneracio, Previsualitzacio, RebutsDoc, ResumEconomia,
};
use compas_core::entitats::{Esquema, FiltreLlista, Valors};
use compas_core::escola::{
    Butlletins, DadesAlta, DadesPas, DemandaButlleti, FullNotes, Horari, Nota, OpcionsButlleti, PreparaAlta, PreparaPas, ResultatAlta,
    ResultatPas,
};
use compas_core::importacio::{Importacio, ResultatImportacio, Revisio, TipusImportacio};
use compas_core::informes::{EntradaInforme, PaginaInforme, Params, ResumEtiquetes};
use compas_core::loteria::{Participacions, ResumLoteria};
use compas_core::pagines::{Destinataris, FiltreRepertori, Inici, Junta, Repertori, ResumActivitat, ResumSubvencio};
use compas_core::persones::{FiltrePersones, Persona, PersonaFitxa};
use compas_core::pressupost::{Evolucio, ImportPressupost, Pressupost};
use compas_core::rgpd::EstatRgpd;
use compas_core::socis::{FiltreSocis, Soci, SociFitxa, TipusSoci};
use compas_core::usuaris::{DadesUsuari, EstatCodi, Recuperacio, UsuariFila};
use compas_core::{textos, Compas, ConfiguracioInicial, Error, Estat, Pagina, Resum, Usuari};
use serde::Serialize;
use std::collections::BTreeMap;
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

/// Desfà l'última cosa esborrada o donada de baixa (si no s'ha fet res més després)
#[tauri::command]
fn desfes(app: State<App>) -> R<()> {
    bloqueja(&app).desfes()
}

#[tauri::command]
fn desa_mode_basic(app: State<App>, actiu: bool) -> R<()> {
    bloqueja(&app).desa_mode_basic(actiu)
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
    bloqueja(&app).amb_desfer(|c| c.elimina_persona(id))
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
    bloqueja(&app).amb_desfer(|c| c.baixa_soci(id, data))
}

#[tauri::command]
fn elimina_soci(app: State<App>, id: i64) -> R<()> {
    bloqueja(&app).amb_desfer(|c| c.elimina_soci(id))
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
    // Si és la carpeta de dades de la versió anterior, el logotip també ve
    if let (Some(de), Some(a)) = (origen.parent(), app.fitxer.parent()) {
        if de != a && origen.file_name().is_some_and(|n| n == "compas.db") {
            for ext in ["png", "jpg", "jpeg", "gif", "webp", "svg"] {
                let l = de.join(format!("logo.{ext}"));
                if l.is_file() {
                    let _ = std::fs::copy(&l, a.join(format!("logo.{ext}")));
                }
            }
        }
    }
    *c = Compas::obri(&app.fitxer)?;
    c.estat()
}

/// Les dades d'exemple: una entitat gran inventada de cada tipus i idioma (les mateixes de les captures dels manuals),
/// comprimides dins del programa. L'administrador/a és «admin» amb la contrasenya «contrasenya1».
const EXEMPLES: [(&str, &str, &[u8]); 6] = [
    (
        "ca",
        "societat_musical",
        include_bytes!("../../../eines/dades-prova/ca-societat_musical.db.xz"),
    ),
    (
        "ca",
        "club_esportiu",
        include_bytes!("../../../eines/dades-prova/ca-club_esportiu.db.xz"),
    ),
    ("ca", "falla", include_bytes!("../../../eines/dades-prova/ca-falla.db.xz")),
    (
        "es",
        "societat_musical",
        include_bytes!("../../../eines/dades-prova/es-societat_musical.db.xz"),
    ),
    (
        "es",
        "club_esportiu",
        include_bytes!("../../../eines/dades-prova/es-club_esportiu.db.xz"),
    ),
    ("es", "falla", include_bytes!("../../../eines/dades-prova/es-falla.db.xz")),
];
const EXEMPLE_USUARI: (&str, &str) = ("admin", "contrasenya1");

/// Tanca la base de dades i n'esborra els fitxers (també els de WAL)
fn tanca_i_esborra(c: &mut Compas, fitxer: &std::path::Path) -> R<()> {
    *c = Compas::en_memoria()?;
    for s in ["", "-wal", "-shm"] {
        let f = PathBuf::from(format!("{}{s}", fitxer.display()));
        if f.exists() {
            std::fs::remove_file(f)?;
        }
    }
    Ok(())
}

/// «Prova-ho amb dades d'exemple»: només abans de configurar res. Obri l'entitat d'exemple i hi entra.
#[tauri::command]
fn carrega_exemple(app: State<App>, tipus: String) -> R<Estat> {
    let mut c = bloqueja(&app);
    if c.installat()? {
        return Err(Error::validacio(None, c.t("err.ja_installat")));
    }
    let idioma = c.idioma();
    let Some((_, _, xz)) = EXEMPLES.iter().find(|(l, t, _)| *l == idioma && *t == tipus) else {
        return Err(Error::validacio(None, c.t("exemple.no_hi_ha")));
    };
    let mut dades = Vec::new();
    lzma_rs::xz_decompress(&mut std::io::Cursor::new(xz), &mut dades).map_err(|e| Error::Fitxer(e.to_string()))?;
    tanca_i_esborra(&mut c, &app.fitxer)?;
    std::fs::write(&app.fitxer, dades)?;
    *c = Compas::obri(&app.fitxer)?;
    c.tria_idioma(idioma);
    c.marca_exemple()?;
    c.entra(EXEMPLE_USUARI.0, EXEMPLE_USUARI.1)?;
    c.estat()
}

/// Esborra les dades d'exemple (i les seues còpies) per a començar de veritat: torna a la primera pantalla
#[tauri::command]
fn esborra_exemple(app: State<App>) -> R<Estat> {
    let mut c = bloqueja(&app);
    if !c.estat()?.exemple {
        return Err(Error::NoPermes(c.t("err.permis")));
    }
    tanca_i_esborra(&mut c, &app.fitxer)?;
    if let Some(dir) = app.fitxer.parent() {
        let copies = dir.join("copies");
        if copies.is_dir() {
            std::fs::remove_dir_all(copies)?;
        }
        for ext in ["png", "jpg", "jpeg", "gif", "webp", "svg"] {
            let _ = std::fs::remove_file(dir.join(format!("logo.{ext}")));
        }
    }
    *c = Compas::obri(&app.fitxer)?;
    c.estat()
}

/// Captures de pantalla per als manuals (només en la versió de desenvolupament i amb COMPAS_CAPTURES):
/// la llista de pantalles que s'han de mostrar, en JSON
#[tauri::command]
fn pla_captures() -> Option<serde_json::Value> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let f = std::env::var("COMPAS_CAPTURES").ok()?;
    serde_json::from_str(&std::fs::read_to_string(f).ok()?).ok()
}

/// Fa la captura de la pantalla (amb ImageMagick) o, sense fitxer, tanca l'app quan ja s'han fet totes
#[tauri::command]
fn captura(fitxer: Option<String>) -> R<()> {
    if !cfg!(debug_assertions) || std::env::var("COMPAS_CAPTURES").is_err() {
        return Ok(());
    }
    match fitxer {
        Some(f) => {
            std::process::Command::new("import").args(["-window", "root", &f]).status()?;
            Ok(())
        }
        None => std::process::exit(0),
    }
}

/// Revisió d'accessibilitat (només en la versió de desenvolupament, amb COMPAS_AXE=axe.min.js i COMPAS_AXE_EIXIDA=fitxer):
/// passa axe-core per la pantalla d'ara i en guarda el resultat (eines/revisa-accessibilitat.py)
#[tauri::command]
fn revisa_accessibilitat(webview: tauri::Webview) -> R<()> {
    if !cfg!(debug_assertions) {
        return Ok(());
    }
    let (Ok(axe), Ok(_)) = (std::env::var("COMPAS_AXE"), std::env::var("COMPAS_AXE_EIXIDA")) else {
        return Ok(());
    };
    let codi = std::fs::read_to_string(axe)?;
    let revisa = "axe.run(document, { resultTypes: ['violations'] }).then((r) => window.__TAURI_INTERNALS__.invoke('desa_revisio', { ruta: location.hash, json: JSON.stringify(r.violations.map((v) => ({ id: v.id, impacte: v.impact, ajuda: v.help, llocs: v.nodes.slice(0, 8).map((n) => n.target.join(' ') + ' :: ' + (n.failureSummary || '').replace(/\\s+/g, ' ').slice(0, 240)) }))) }));";
    webview
        .eval(format!("{codi}\n;{revisa}"))
        .map_err(|e| Error::Fitxer(e.to_string()))?;
    Ok(())
}

#[tauri::command]
fn desa_revisio(ruta: String, json: String) -> R<()> {
    if !cfg!(debug_assertions) {
        return Ok(());
    }
    let Ok(f) = std::env::var("COMPAS_AXE_EIXIDA") else { return Ok(()) };
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(f)?;
    writeln!(
        f,
        "{}",
        serde_json::json!({ "ruta": ruta, "errors": serde_json::from_str::<serde_json::Value>(&json).unwrap_or_default() })
    )?;
    Ok(())
}

/// On guardava les dades la versió anterior de Compàs (2.x), si n'hi ha
#[tauri::command]
fn dades_anteriors() -> Option<String> {
    let mut llocs: Vec<PathBuf> = vec![];
    if let Some(d) = std::env::var_os("LOCALAPPDATA") {
        llocs.push(PathBuf::from(d).join("Programs").join("Compas").join("data"));
    }
    if let Some(d) = std::env::var_os("XDG_DATA_HOME") {
        llocs.push(PathBuf::from(d).join("compas").join("dades"));
    }
    if let Some(d) = std::env::var_os("HOME") {
        llocs.push(PathBuf::from(d).join(".local").join("share").join("compas").join("dades"));
    }
    llocs
        .into_iter()
        .map(|d| d.join("compas.db"))
        .find(|f| compas_core::es_base_de_dades_compas(f))
        .map(|f| f.display().to_string())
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
    bloqueja(&app).amb_desfer(|c| c.elimina_usuari(id))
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
    bloqueja(&app).amb_desfer(|c| c.elimina_fila(&entitat, id))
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

/* ---------- Economia, loteria i caixa ---------- */

#[tauri::command]
fn resum_economia(app: State<App>) -> R<ResumEconomia> {
    bloqueja(&app).resum_economia()
}

#[tauri::command]
fn opcions_generacio(app: State<App>, any: Option<i32>, curs: Option<i64>) -> R<OpcionsGeneracio> {
    bloqueja(&app).opcions_generacio(any, curs)
}

#[tauri::command]
fn previsualitza_rebuts(app: State<App>, demanda: DemandaRebuts) -> R<Previsualitzacio> {
    bloqueja(&app).previsualitza_rebuts(&demanda)
}

#[tauri::command]
fn genera_rebuts(app: State<App>, demanda: DemandaRebuts, data: String) -> R<(usize, f64, String)> {
    bloqueja(&app).genera_rebuts(&demanda, &data)
}

#[tauri::command]
fn accio_rebut(app: State<App>, id: i64, accio: String, forma: Option<String>, data: Option<String>) -> R<String> {
    bloqueja(&app).amb_desfer(|c| c.accio_rebut(id, &accio, forma.as_deref(), data.as_deref()))
}

#[tauri::command]
fn remeses(app: State<App>) -> R<EstatRemeses> {
    bloqueja(&app).remeses()
}

#[tauri::command]
fn crea_remesa(app: State<App>, rebuts: Vec<i64>, data: String, observacions: Option<String>) -> R<(i64, String)> {
    bloqueja(&app).crea_remesa(&rebuts, &data, observacions.as_deref())
}

#[tauri::command]
fn remesa(app: State<App>, id: i64) -> R<DetallRemesa> {
    bloqueja(&app).remesa(id)
}

#[tauri::command]
fn accio_remesa(app: State<App>, id: i64, accio: String, rebut: Option<i64>) -> R<String> {
    bloqueja(&app).accio_remesa(id, &accio, rebut)
}

/// Torna el nom que ha de tindre el fitxer; si es dona un destí, l'escriu
#[tauri::command]
fn xml_remesa(app: State<App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, xml) = bloqueja(&app).xml_remesa(id)?;
    if let Some(d) = desti {
        escriu(&d, xml.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
fn csv_caixa(app: State<App>, any: Option<i32>, compte: Option<String>, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_caixa(any, compte.as_deref())?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

/* ---------- Documents, informes i pantalles de l'associació ---------- */

#[tauri::command]
fn document(app: State<App>, demanda: DemandaDocument) -> R<Document> {
    bloqueja(&app).document(&demanda)
}

#[tauri::command]
fn informes(app: State<App>) -> Vec<EntradaInforme> {
    bloqueja(&app).informes()
}

#[tauri::command]
fn informe(app: State<App>, clau: String, params: Params) -> R<PaginaInforme> {
    bloqueja(&app).informe(&clau, &params)
}

#[tauri::command]
fn doc_informe(app: State<App>, clau: String, params: Params) -> R<Document> {
    bloqueja(&app).doc_informe(&clau, &params)
}

#[tauri::command]
fn csv_informe(app: State<App>, clau: String, params: Params, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_informe(&clau, &params)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
fn resum_etiquetes(app: State<App>) -> R<Vec<ResumEtiquetes>> {
    bloqueja(&app).resum_etiquetes()
}

#[tauri::command]
fn doc_etiquetes(app: State<App>, qui: String, format: String, salta: usize, nomes_adreca: bool, vores: bool) -> R<Document> {
    bloqueja(&app).doc_etiquetes(&qui, &format, salta, nomes_adreca, vores)
}

/* ---------------- Versió 3: banc, pressupost, protecció de dades i evolució ---------------- */

#[tauri::command]
fn llig_fitxer_banc(app: State<App>, fitxer: String) -> R<FitxerBanc> {
    bloqueja(&app).llig_fitxer_banc(std::path::Path::new(&fitxer))
}

#[tauri::command]
fn marca_devolucions(app: State<App>, llista: Vec<MarcaDevolucio>) -> R<usize> {
    bloqueja(&app).marca_devolucions(&llista)
}

#[tauri::command]
fn afig_moviments_banc(app: State<App>, llista: Vec<NouMovimentBanc>) -> R<usize> {
    bloqueja(&app).afig_moviments_banc(&llista)
}

#[tauri::command]
fn categories_caixa(app: State<App>) -> R<Vec<(String, String)>> {
    bloqueja(&app).categories_caixa_visibles()
}

#[tauri::command]
fn pressupost(app: State<App>, any: Option<i32>) -> R<Pressupost> {
    bloqueja(&app).pressupost(any)
}

#[tauri::command]
fn desa_pressupost(app: State<App>, any: i32, linies: Vec<ImportPressupost>) -> R<()> {
    bloqueja(&app).desa_pressupost(any, &linies)
}

#[tauri::command]
fn proposta_pressupost(app: State<App>, any: i32) -> R<Vec<ImportPressupost>> {
    bloqueja(&app).proposta_pressupost(any)
}

#[tauri::command]
fn evolucio(app: State<App>) -> R<Evolucio> {
    bloqueja(&app).evolucio()
}

#[tauri::command]
fn exporta_persona(app: State<App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, x) = bloqueja(&app).exporta_persona(id)?;
    if let Some(d) = desti {
        escriu(&d, &x)?;
    }
    Ok(nom)
}

#[tauri::command]
fn estat_rgpd(app: State<App>, anys: Option<i64>) -> R<EstatRgpd> {
    bloqueja(&app).estat_rgpd(anys)
}

#[tauri::command]
fn desa_anys_rgpd(app: State<App>, anys: i64) -> R<()> {
    bloqueja(&app).desa_anys_rgpd(anys)
}

#[tauri::command]
fn anonimitza(app: State<App>, ids: Vec<i64>) -> R<usize> {
    bloqueja(&app).anonimitza(&ids)
}

#[tauri::command]
fn assistencia(app: State<App>, agrupacio: Option<i64>, desti: Option<String>) -> R<String> {
    let (nom, x) = bloqueja(&app).assistencia(agrupacio, None)?;
    if let Some(d) = desti {
        escriu(&d, &x)?;
    }
    Ok(nom)
}

#[tauri::command]
fn csv_subvencio(app: State<App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_subvencio(id)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
fn duplica_subvencio(app: State<App>, id: i64) -> R<i64> {
    bloqueja(&app).duplica_subvencio(id)
}

#[tauri::command]
fn resum_subvencio(app: State<App>, id: i64) -> R<ResumSubvencio> {
    bloqueja(&app).resum_subvencio(id)
}

#[tauri::command]
fn marca_requisits(app: State<App>, id: i64, fets: Vec<i64>) -> R<()> {
    bloqueja(&app).marca_requisits(id, &fets)
}

#[tauri::command]
fn resum_activitat(app: State<App>, id: i64) -> R<ResumActivitat> {
    bloqueja(&app).resum_activitat(id)
}

#[tauri::command]
fn junta(app: State<App>) -> R<Junta> {
    bloqueja(&app).junta()
}

#[tauri::command]
fn desa_mandat_junta(app: State<App>, anys: Option<i64>) -> R<()> {
    bloqueja(&app).desa_mandat_junta(anys)
}

#[tauri::command]
fn tanca_junta(app: State<App>, data: String) -> R<String> {
    bloqueja(&app).tanca_junta(&data)
}

#[tauri::command]
fn destinataris(app: State<App>, grup: Option<String>) -> R<Destinataris> {
    bloqueja(&app).destinataris(grup.as_deref())
}

#[tauri::command]
fn registra_comunicat(app: State<App>, grup: String, data: String, assumpte: String, cos: Option<String>) -> R<i64> {
    bloqueja(&app).registra_comunicat(&grup, &data, &assumpte, cos.as_deref())
}

#[tauri::command]
fn repertori(app: State<App>, filtre: FiltreRepertori) -> R<Repertori> {
    bloqueja(&app).repertori(&filtre)
}

#[tauri::command]
fn doc_repertori(app: State<App>, filtre: FiltreRepertori) -> R<Document> {
    bloqueja(&app).doc_repertori(&filtre)
}

#[tauri::command]
fn csv_repertori(app: State<App>, filtre: FiltreRepertori, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_repertori(&filtre)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
fn obres_agrupacio(app: State<App>, id: i64) -> R<i64> {
    bloqueja(&app).obres_agrupacio(id)
}

#[tauri::command]
fn cessions_actives(app: State<App>, persona: i64) -> R<Vec<(i64, String)>> {
    bloqueja(&app).cessions_actives(persona)
}

#[tauri::command]
fn inici(app: State<App>) -> R<Inici> {
    bloqueja(&app).inici()
}

/* ---------- Fitxers en Android ----------
 * En Android, els diàlegs per a triar o desar un fitxer no donen una ruta sinó una adreça «content://».
 * La interfície treballa amb un fitxer temporal de l'app i estes ordres el passen d'una banda a l'altra.
 * En l'ordinador, les rutes són normals i estes ordres no fan res. */

fn err_es(e: impl std::fmt::Display) -> Error {
    Error::validacio(None, e.to_string())
}

/// El sistema: «android», «ios», «windows», «linux» o «macos»
#[tauri::command]
fn plataforma() -> &'static str {
    std::env::consts::OS
}

/// Un fitxer temporal de l'app amb este nom (per a fer-hi un document abans de desar-lo on vulga la persona)
#[tauri::command]
fn temporal(app: tauri::AppHandle, nom: String) -> R<String> {
    let carpeta = app.path().app_cache_dir().map_err(err_es)?.join("fitxers");
    std::fs::create_dir_all(&carpeta).map_err(err_es)?;
    let nom: String = nom.chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '\0')).collect();
    Ok(carpeta
        .join(if nom.is_empty() { "fitxer".to_string() } else { nom })
        .display()
        .to_string())
}

/// Si és una adreça «content://» (Android), copia el fitxer a un temporal i en torna la ruta; si no, la ruta tal qual
#[tauri::command]
fn porta_fitxer(app: tauri::AppHandle, cami: String, nom: String) -> R<String> {
    if !cami.starts_with("content://") {
        return Ok(cami);
    }
    use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};
    let url = tauri::Url::parse(&cami).map_err(err_es)?;
    let mut opcions = OpenOptions::new();
    opcions.read(true);
    let mut origen = app.fs().open(FilePath::Url(url), opcions).map_err(err_es)?;
    let desti = temporal(app, nom)?;
    let mut f = std::fs::File::create(&desti).map_err(err_es)?;
    std::io::copy(&mut origen, &mut f).map_err(err_es)?;
    Ok(desti)
}

/// Passa el temporal al lloc que ha triat la persona (una adreça «content://» en Android) i l'esborra
#[tauri::command]
fn envia_fitxer(app: tauri::AppHandle, temporal: String, desti: String) -> R<()> {
    if !desti.starts_with("content://") {
        if temporal != desti {
            std::fs::copy(&temporal, &desti).map_err(err_es)?;
            let _ = std::fs::remove_file(&temporal);
        }
        return Ok(());
    }
    use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};
    let url = tauri::Url::parse(&desti).map_err(err_es)?;
    let mut opcions = OpenOptions::new();
    opcions.write(true).create(true).truncate(true);
    let mut f = app.fs().open(FilePath::Url(url), opcions).map_err(err_es)?;
    let mut origen = std::fs::File::open(&temporal).map_err(err_es)?;
    std::io::copy(&mut origen, &mut f).map_err(err_es)?;
    let _ = std::fs::remove_file(&temporal);
    Ok(())
}

fn escriu(desti: &str, dades: &[u8]) -> R<()> {
    std::fs::write(desti, dades).map_err(|e| Error::validacio(None, e.to_string()))
}

#[tauri::command]
fn rebuts_doc(app: State<App>, id: Option<i64>, periode: Option<String>) -> R<RebutsDoc> {
    bloqueja(&app).rebuts_doc(id, periode.as_deref())
}

#[tauri::command]
fn mandat_doc(app: State<App>, id: i64) -> R<MandatDoc> {
    bloqueja(&app).mandat_doc(id)
}

#[tauri::command]
fn config_economia(app: State<App>) -> R<ConfigEconomia> {
    bloqueja(&app).config_economia()
}

#[tauri::command]
fn desa_config_economia(app: State<App>, valors: BTreeMap<String, String>) -> R<()> {
    bloqueja(&app).desa_config_economia(&valors)
}

#[tauri::command]
fn resum_loteria(app: State<App>, id: i64) -> R<ResumLoteria> {
    bloqueja(&app).resum_loteria(id)
}

#[tauri::command]
fn entrega_loteria(app: State<App>, id: i64, persona: Option<i64>, quants: i64, des_de: Option<i64>) -> R<(String, i64)> {
    bloqueja(&app).entrega_loteria(id, persona, quants, des_de)
}

#[tauri::command]
fn cerca_global(app: State<App>, text: String) -> R<Vec<compas_core::cerca::ResultatCerca>> {
    bloqueja(&app).cerca_global(&text)
}

#[tauri::command]
fn primers_passos(app: State<App>) -> R<compas_core::cerca::PrimersPassos> {
    bloqueja(&app).primers_passos()
}

#[tauri::command]
fn amaga_primers_passos(app: State<App>, amaga: bool) -> R<()> {
    bloqueja(&app).amaga_primers_passos(amaga)
}

#[tauri::command]
fn desfes_entrega(app: State<App>, id: i64) -> R<()> {
    bloqueja(&app).desfes_entrega(id)
}

#[tauri::command]
fn participacions(app: State<App>, loteria: Option<i64>, entrega: Option<i64>, talonari: Option<i64>) -> R<Participacions> {
    bloqueja(&app).participacions(loteria, entrega, talonari)
}

#[tauri::command]
fn llibre_caixa(app: State<App>, any: Option<i32>, compte: Option<String>) -> R<LlibreCaixa> {
    bloqueja(&app).llibre_caixa(any, compte.as_deref())
}

#[tauri::command]
fn desa_saldos_caixa(app: State<App>, any: i32, banc: Option<String>, caixa: Option<String>) -> R<()> {
    bloqueja(&app).desa_saldos_caixa(any, banc.as_deref(), caixa.as_deref())
}

/* ---------- Documents ---------- */

#[tauri::command]
fn desa_fitxer_document(app: State<App>, id: i64, cami: String) -> R<()> {
    bloqueja(&app).desa_fitxer_document(id, std::path::Path::new(&cami))
}

/// Copia el fitxer d'un document on es tria
#[tauri::command]
fn baixa_document(app: State<App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, bytes) = bloqueja(&app).fitxer_document(id)?;
    if let Some(d) = desti {
        escriu(&d, &bytes)?;
    }
    Ok(nom)
}

/// L'obri amb el programa de l'equip (una còpia temporal)
#[tauri::command]
fn obri_document(app: State<App>, id: i64) -> R<()> {
    let (nom, bytes) = bloqueja(&app).fitxer_document(id)?;
    let carpeta = std::env::temp_dir().join("compas-documents");
    std::fs::create_dir_all(&carpeta).map_err(|e| Error::validacio(None, e.to_string()))?;
    let cami = carpeta.join(format!("{id}-{nom}"));
    std::fs::write(&cami, bytes).map_err(|e| Error::validacio(None, e.to_string()))?;
    open::that_detached(&cami).map_err(|e| Error::validacio(None, e.to_string()))
}

/* ---------- Importació ---------- */

#[tauri::command]
fn tipus_importacio(app: State<App>) -> Vec<TipusImportacio> {
    bloqueja(&app).tipus_importacio()
}

#[tauri::command]
fn camps_importacio(app: State<App>, tipus: String) -> Vec<(String, String)> {
    bloqueja(&app).camps_importacio(&tipus)
}

#[tauri::command]
fn llegeix_importacio(app: State<App>, cami: String, tipus: String, capcalera: bool) -> R<Importacio> {
    bloqueja(&app).llegeix_importacio(std::path::Path::new(&cami), &tipus, capcalera)
}

#[tauri::command]
fn revisa_importacio(app: State<App>, imp: Importacio) -> R<Revisio> {
    bloqueja(&app).revisa_importacio(&imp)
}

#[tauri::command]
fn executa_importacio(app: State<App>, imp: Importacio, mateixa: Vec<usize>) -> R<ResultatImportacio> {
    bloqueja(&app).executa_importacio(&imp, &mateixa)
}

#[tauri::command]
fn plantilla_importacio(app: State<App>, tipus: String, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).plantilla_importacio(&tipus)?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

/// Obri el programa de correu amb les adreces en còpia oculta (Compàs no envia res)
#[tauri::command]
fn obri_correu(app: tauri::AppHandle, adreces: Vec<String>) -> R<()> {
    let bcc: Vec<String> = adreces
        .iter()
        .filter(|a| a.contains('@') && !a.contains([',', '?', '&', '\n', '\r']))
        .map(|a| a.trim().replace(' ', "%20"))
        .collect();
    use tauri_plugin_opener::OpenerExt;
    app.opener()
        .open_url(format!("mailto:?bcc={}", bcc.join(",")), None::<&str>)
        .map_err(err_es)
}

#[tauri::command]
fn extensions_documents() -> Vec<&'static str> {
    compas_core::Compas::extensions_documents()
}

#[tauri::command]
fn existencies(app: State<App>, uniforme: i64) -> R<Vec<(String, i64, i64, i64)>> {
    bloqueja(&app).existencies_ordenades(uniforme)
}

/// La carpeta de les dades: «Compas» dins de la carpeta de dades de l'usuari
/// (%APPDATA%\\Compas a Windows, ~/.local/share/compas a Linux, ~/Library/Application Support/Compas a macOS).
/// Fins a la 3.1.1 eren en una carpeta amb el nom intern de l'app (io.github.jossanmar9.compas):
/// si les dades encara són allí, es mouen a la carpeta nova la primera vegada.
/// En Android es queden dins de l'app, com sempre.
fn carpeta_de_dades(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let antiga = app.path().app_data_dir()?;
    if cfg!(mobile) {
        return Ok(antiga);
    }
    let nom = if cfg!(target_os = "linux") { "compas" } else { "Compas" };
    let nova = app.path().data_dir()?.join(nom);
    if !nova.join("compas.db").exists() && antiga.join("compas.db").exists() {
        mou_dades(&antiga, &nova)?;
    }
    Ok(nova)
}

/// Mou tot el contingut d'una carpeta a una altra (la base de dades, les còpies, els documents…)
fn mou_dades(de: &std::path::Path, a: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(a)?;
    for entrada in std::fs::read_dir(de)? {
        let entrada = entrada?;
        let desti = a.join(entrada.file_name());
        if desti.exists() {
            continue;
        }
        if std::fs::rename(entrada.path(), &desti).is_err() {
            // Si no es pot moure d'una vegada (un altre disc…), es copia i després s'esborra
            copia_recursiva(&entrada.path(), &desti)?;
            if entrada.path().is_dir() {
                std::fs::remove_dir_all(entrada.path())?;
            } else {
                std::fs::remove_file(entrada.path())?;
            }
        }
    }
    let _ = std::fs::remove_dir(de);
    Ok(())
}

fn copia_recursiva(de: &std::path::Path, a: &std::path::Path) -> std::io::Result<()> {
    if de.is_dir() {
        std::fs::create_dir_all(a)?;
        for e in std::fs::read_dir(de)? {
            let e = e?;
            copia_recursiva(&e.path(), &a.join(e.file_name()))?;
        }
        Ok(())
    } else {
        std::fs::copy(de, a).map(|_| ())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Les dades, a la seua carpeta (COMPAS_DADES la pot canviar, com a la versió PHP)
            let dir = match std::env::var("COMPAS_DADES") {
                Ok(d) => PathBuf::from(d),
                Err(_) => carpeta_de_dades(app.handle())?,
            };
            let fitxer = dir.join("compas.db");
            let compas = Compas::obri(&fitxer).map_err(|e| e.to_string())?;
            app.manage(App {
                compas: Mutex::new(compas),
                fitxer,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            dades_anteriors,
            plataforma,
            temporal,
            porta_fitxer,
            envia_fitxer,
            pla_captures,
            captura,
            llig_fitxer_banc,
            marca_devolucions,
            afig_moviments_banc,
            pressupost,
            categories_caixa,
            desa_pressupost,
            proposta_pressupost,
            evolucio,
            exporta_persona,
            estat_rgpd,
            desa_anys_rgpd,
            anonimitza,
            document,
            informes,
            informe,
            doc_informe,
            csv_informe,
            resum_etiquetes,
            doc_etiquetes,
            assistencia,
            csv_subvencio,
            duplica_subvencio,
            resum_subvencio,
            marca_requisits,
            resum_activitat,
            junta,
            desa_mandat_junta,
            tanca_junta,
            destinataris,
            registra_comunicat,
            repertori,
            doc_repertori,
            csv_repertori,
            obres_agrupacio,
            cessions_actives,
            inici,
            obri_correu,
            desfes_entrega,
            cerca_global,
            primers_passos,
            amaga_primers_passos,
            tipus_importacio,
            camps_importacio,
            llegeix_importacio,
            revisa_importacio,
            executa_importacio,
            plantilla_importacio,
            estat,
            desa_mode_basic,
            carrega_exemple,
            desfes,
            revisa_accessibilitat,
            desa_revisio,
            esborra_exemple,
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
            passa_curs,
            resum_economia,
            opcions_generacio,
            previsualitza_rebuts,
            genera_rebuts,
            accio_rebut,
            remeses,
            crea_remesa,
            remesa,
            accio_remesa,
            xml_remesa,
            csv_caixa,
            rebuts_doc,
            mandat_doc,
            config_economia,
            desa_config_economia,
            resum_loteria,
            entrega_loteria,
            participacions,
            llibre_caixa,
            desa_saldos_caixa,
            desa_fitxer_document,
            baixa_document,
            obri_document,
            extensions_documents,
            existencies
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
