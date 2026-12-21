// Economia: rebuts, remeses, banc, caixa, pressupost i loteria
// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(unused_imports)]
use crate::*;

/* ---------- Economia, loteria i caixa ---------- */

#[tauri::command]
pub(crate) async fn resum_economia(app: State<'_, App>) -> R<ResumEconomia> {
    bloqueja(&app).resum_economia()
}

#[tauri::command]
pub(crate) async fn opcions_generacio(app: State<'_, App>, any: Option<i32>, curs: Option<i64>) -> R<OpcionsGeneracio> {
    bloqueja(&app).opcions_generacio(any, curs)
}

#[tauri::command]
pub(crate) async fn previsualitza_rebuts(app: State<'_, App>, demanda: DemandaRebuts) -> R<Previsualitzacio> {
    bloqueja(&app).previsualitza_rebuts(&demanda)
}

#[tauri::command]
pub(crate) async fn genera_rebuts(app: State<'_, App>, demanda: DemandaRebuts, data: String) -> R<(usize, f64, String)> {
    bloqueja(&app).genera_rebuts(&demanda, &data)
}

#[tauri::command]
pub(crate) async fn accio_rebut(app: State<'_, App>, id: i64, accio: String, forma: Option<String>, data: Option<String>) -> R<String> {
    bloqueja(&app).amb_desfer(|c| c.accio_rebut(id, &accio, forma.as_deref(), data.as_deref()))
}

#[tauri::command]
pub(crate) async fn remeses(app: State<'_, App>) -> R<EstatRemeses> {
    bloqueja(&app).remeses()
}

#[tauri::command]
pub(crate) async fn crea_remesa(app: State<'_, App>, rebuts: Vec<i64>, data: String, observacions: Option<String>) -> R<(i64, String)> {
    bloqueja(&app).crea_remesa(&rebuts, &data, observacions.as_deref())
}

#[tauri::command]
pub(crate) async fn remesa(app: State<'_, App>, id: i64) -> R<DetallRemesa> {
    bloqueja(&app).remesa(id)
}

#[tauri::command]
pub(crate) async fn accio_remesa(app: State<'_, App>, id: i64, accio: String, rebut: Option<i64>) -> R<String> {
    bloqueja(&app).accio_remesa(id, &accio, rebut)
}

/// Torna el nom que ha de tindre el fitxer; si es dona un destí, l'escriu
#[tauri::command]
pub(crate) async fn xml_remesa(app: State<'_, App>, id: i64, desti: Option<String>) -> R<String> {
    let (nom, xml) = bloqueja(&app).xml_remesa(id)?;
    if let Some(d) = desti {
        escriu(&d, xml.as_bytes())?;
    }
    Ok(nom)
}

#[tauri::command]
pub(crate) async fn csv_caixa(app: State<'_, App>, any: Option<i32>, compte: Option<String>, desti: Option<String>) -> R<String> {
    let (nom, csv) = bloqueja(&app).csv_caixa(any, compte.as_deref())?;
    if let Some(d) = desti {
        escriu(&d, csv.as_bytes())?;
    }
    Ok(nom)
}

/* ---------------- Versió 3: banc, pressupost, protecció de dades i evolució ---------------- */

#[tauri::command]
pub(crate) async fn llig_fitxer_banc(app: State<'_, App>, fitxer: String) -> R<FitxerBanc> {
    bloqueja(&app).llig_fitxer_banc(std::path::Path::new(&fitxer))
}

#[tauri::command]
pub(crate) async fn marca_devolucions(app: State<'_, App>, llista: Vec<MarcaDevolucio>) -> R<usize> {
    bloqueja(&app).marca_devolucions(&llista)
}

#[tauri::command]
pub(crate) async fn afig_moviments_banc(app: State<'_, App>, llista: Vec<NouMovimentBanc>) -> R<usize> {
    bloqueja(&app).afig_moviments_banc(&llista)
}

#[tauri::command]
pub(crate) async fn categories_caixa(app: State<'_, App>) -> R<Vec<(String, String)>> {
    bloqueja(&app).categories_caixa_visibles()
}

#[tauri::command]
pub(crate) async fn pressupost(app: State<'_, App>, any: Option<i32>) -> R<Pressupost> {
    bloqueja(&app).pressupost(any)
}

#[tauri::command]
pub(crate) async fn desa_pressupost(app: State<'_, App>, any: i32, linies: Vec<ImportPressupost>) -> R<()> {
    bloqueja(&app).desa_pressupost(any, &linies)
}

#[tauri::command]
pub(crate) async fn proposta_pressupost(app: State<'_, App>, any: i32) -> R<Vec<ImportPressupost>> {
    bloqueja(&app).proposta_pressupost(any)
}

#[tauri::command]
pub(crate) async fn evolucio(app: State<'_, App>) -> R<Evolucio> {
    bloqueja(&app).evolucio()
}

#[tauri::command]
pub(crate) async fn rebuts_doc(app: State<'_, App>, id: Option<i64>, periode: Option<String>) -> R<RebutsDoc> {
    bloqueja(&app).rebuts_doc(id, periode.as_deref())
}

#[tauri::command]
pub(crate) async fn mandat_doc(app: State<'_, App>, id: i64) -> R<MandatDoc> {
    bloqueja(&app).mandat_doc(id)
}

#[tauri::command]
pub(crate) async fn config_economia(app: State<'_, App>) -> R<ConfigEconomia> {
    bloqueja(&app).config_economia()
}

#[tauri::command]
pub(crate) async fn desa_config_economia(app: State<'_, App>, valors: BTreeMap<String, String>) -> R<()> {
    bloqueja(&app).desa_config_economia(&valors)
}

#[tauri::command]
pub(crate) async fn resum_loteria(app: State<'_, App>, id: i64) -> R<ResumLoteria> {
    bloqueja(&app).resum_loteria(id)
}

#[tauri::command]
pub(crate) async fn entrega_loteria(
    app: State<'_, App>,
    id: i64,
    persona: Option<i64>,
    quants: i64,
    des_de: Option<i64>,
) -> R<(String, i64)> {
    bloqueja(&app).entrega_loteria(id, persona, quants, des_de)
}

#[tauri::command]
pub(crate) async fn desfes_entrega(app: State<'_, App>, id: i64) -> R<()> {
    bloqueja(&app).desfes_entrega(id)
}

#[tauri::command]
pub(crate) async fn participacions(
    app: State<'_, App>,
    loteria: Option<i64>,
    entrega: Option<i64>,
    talonari: Option<i64>,
) -> R<Participacions> {
    bloqueja(&app).participacions(loteria, entrega, talonari)
}

#[tauri::command]
pub(crate) async fn llibre_caixa(app: State<'_, App>, any: Option<i32>, compte: Option<String>) -> R<LlibreCaixa> {
    bloqueja(&app).llibre_caixa(any, compte.as_deref())
}

#[tauri::command]
pub(crate) async fn desa_saldos_caixa(app: State<'_, App>, any: i32, banc: Option<String>, caixa: Option<String>) -> R<()> {
    bloqueja(&app).desa_saldos_caixa(any, banc.as_deref(), caixa.as_deref())
}
