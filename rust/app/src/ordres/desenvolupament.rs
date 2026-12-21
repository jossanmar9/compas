// Només per a desenvolupar: captures per als manuals i revisió d'accessibilitat
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/// Captures de pantalla per als manuals (només en la versió de desenvolupament i amb COMPAS_CAPTURES):
/// la llista de pantalles que s'han de mostrar, en JSON
#[tauri::command]
pub(crate) fn pla_captures() -> Option<serde_json::Value> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let f = std::env::var("COMPAS_CAPTURES").ok()?;
    serde_json::from_str(&std::fs::read_to_string(f).ok()?).ok()
}

/// Fa la captura de la pantalla (amb ImageMagick) o, sense fitxer, tanca l'app quan ja s'han fet totes
#[tauri::command]
pub(crate) async fn captura(fitxer: Option<String>) -> R<()> {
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
pub(crate) async fn revisa_accessibilitat(webview: tauri::Webview) -> R<()> {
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
pub(crate) async fn desa_revisio(ruta: String, json: String) -> R<()> {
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
