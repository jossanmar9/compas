// Fitxers: triar-ne i desar-ne (també en Android), documents de l'entitat i correu
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------- Fitxers en Android ----------
 * En Android, els diàlegs per a triar o desar un fitxer no donen una ruta sinó una adreça «content://».
 * La interfície treballa amb un fitxer temporal de l'app i estes ordres el passen d'una banda a l'altra.
 * En l'ordinador, les rutes són normals i estes ordres no fan res. */

pub(crate) fn err_es(e: impl std::fmt::Display) -> Error {
    Error::validacio(None, e.to_string())
}

/// El sistema: «android», «ios», «windows», «linux» o «macos»
#[tauri::command]
pub(crate) fn plataforma() -> &'static str {
    std::env::consts::OS
}

/// Un fitxer temporal de l'app amb este nom (per a fer-hi un document abans de desar-lo on vulga la persona)
#[tauri::command]
pub(crate) async fn temporal(app: tauri::AppHandle, nom: String) -> R<String> {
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
pub(crate) async fn porta_fitxer(app: tauri::AppHandle, cami: String, nom: String) -> R<String> {
    if !cami.starts_with("content://") {
        return Ok(cami);
    }
    use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};
    let url = tauri::Url::parse(&cami).map_err(err_es)?;
    let mut opcions = OpenOptions::new();
    opcions.read(true);
    let mut origen = app.fs().open(FilePath::Url(url), opcions).map_err(err_es)?;
    let desti = temporal(app, nom).await?;
    let mut f = std::fs::File::create(&desti).map_err(err_es)?;
    std::io::copy(&mut origen, &mut f).map_err(err_es)?;
    Ok(desti)
}

/// Passa el temporal al lloc que ha triat la persona (una adreça «content://» en Android) i l'esborra
#[tauri::command]
pub(crate) async fn envia_fitxer(app: tauri::AppHandle, temporal: String, desti: String) -> R<()> {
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

pub(crate) fn escriu(desti: &str, dades: &[u8]) -> R<()> {
    std::fs::write(desti, dades).map_err(|e| Error::validacio(None, e.to_string()))
}

/* ---------- Documents ---------- */

#[tauri::command]
pub(crate) async fn desa_fitxer_document(app: State<'_, App>, id: i64, cami: String) -> R<()> {
    bloqueja(&app).desa_fitxer_document(id, std::path::Path::new(&cami))
}

/// Copia el fitxer d'un document on es tria
#[tauri::command]
pub(crate) async fn baixa_document(app: State<'_, App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, bytes) = bloqueja(&app).fitxer_document(id)?;
    if let Some(d) = desti {
        escriu(&d, &bytes)?;
    }
    Ok(nom)
}

/// L'obri amb el programa de l'equip (una còpia temporal)
#[tauri::command]
pub(crate) async fn obri_document(app: State<'_, App>, id: i64) -> R<()> {
    let (nom, bytes) = bloqueja(&app).fitxer_document(id)?;
    let carpeta = std::env::temp_dir().join("compas-documents");
    std::fs::create_dir_all(&carpeta).map_err(|e| Error::validacio(None, e.to_string()))?;
    let cami = carpeta.join(format!("{id}-{nom}"));
    std::fs::write(&cami, bytes).map_err(|e| Error::validacio(None, e.to_string()))?;
    open::that_detached(&cami).map_err(|e| Error::validacio(None, e.to_string()))
}

/// Obri el programa de correu amb les adreces en còpia oculta (Compàs no envia res)
#[tauri::command]
pub(crate) async fn obri_correu(app: tauri::AppHandle, adreces: Vec<String>) -> R<()> {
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
pub(crate) fn extensions_documents() -> Vec<&'static str> {
    compas_core::Compas::extensions_documents()
}

#[tauri::command]
pub(crate) async fn existencies(app: State<'_, App>, uniforme: i64) -> R<Vec<(String, i64, i64, i64)>> {
    bloqueja(&app).existencies_ordenades(uniforme)
}
