// La carpeta de dades, portar dades d'una altra versió i les dades d'exemple
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/// Obri les dades de Compàs (PHP): una còpia de seguretat (.db) o el compas.db de la carpeta de dades.
/// Només abans de configurar res, o per a l'administrador/a. Les dades d'ara es guarden abans en una còpia.
#[tauri::command]
pub(crate) async fn importa_dades(app: State<'_, App>, fitxer: String) -> R<Estat> {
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
pub(crate) const EXEMPLES: [(&str, &str, &[u8]); 6] = [
    (
        "ca",
        "societat_musical",
        include_bytes!("../../../../eines/dades-prova/ca-societat_musical.db.xz"),
    ),
    (
        "ca",
        "club_esportiu",
        include_bytes!("../../../../eines/dades-prova/ca-club_esportiu.db.xz"),
    ),
    ("ca", "falla", include_bytes!("../../../../eines/dades-prova/ca-falla.db.xz")),
    (
        "es",
        "societat_musical",
        include_bytes!("../../../../eines/dades-prova/es-societat_musical.db.xz"),
    ),
    (
        "es",
        "club_esportiu",
        include_bytes!("../../../../eines/dades-prova/es-club_esportiu.db.xz"),
    ),
    ("es", "falla", include_bytes!("../../../../eines/dades-prova/es-falla.db.xz")),
];
pub(crate) const EXEMPLE_USUARI: (&str, &str) = ("admin", "contrasenya1");

/// Tanca la base de dades i n'esborra els fitxers (també els de WAL)
pub(crate) fn tanca_i_esborra(c: &mut Compas, fitxer: &std::path::Path) -> R<()> {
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
pub(crate) async fn carrega_exemple(app: State<'_, App>, tipus: String) -> R<Estat> {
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
pub(crate) async fn esborra_exemple(app: State<'_, App>) -> R<Estat> {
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

/// On guardava les dades la versió anterior de Compàs (2.x), si n'hi ha
#[tauri::command]
pub(crate) fn dades_anteriors() -> Option<String> {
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
pub(crate) fn carpeta_dades(app: State<App>) -> String {
    app.fitxer.parent().map(|p| p.display().to_string()).unwrap_or_default()
}

/// La carpeta de les dades: «Compas» dins de la carpeta de dades de l'usuari
/// (%APPDATA%\\Compas a Windows, ~/.local/share/compas a Linux, ~/Library/Application Support/Compas a macOS).
/// Fins a la 3.1.1 eren en una carpeta amb el nom intern de l'app (io.github.jossanmar9.compas):
/// si les dades encara són allí, es mouen a la carpeta nova la primera vegada.
/// En Android es queden dins de l'app, com sempre.
pub(crate) fn carpeta_de_dades(app: &tauri::AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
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
pub(crate) fn mou_dades(de: &std::path::Path, a: &std::path::Path) -> std::io::Result<()> {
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

pub(crate) fn copia_recursiva(de: &std::path::Path, a: &std::path::Path) -> std::io::Result<()> {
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
