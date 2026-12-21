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

mod ordres;
use ordres::*;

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
