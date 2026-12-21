// La resta de la vida de l'entitat: agrupacions i membres, instruments i cessions, uniformes, repertori, junta i reunions,
// documents, comunicats, subvencions, categories d'edat, activitats, llicències, entitats federades i càrrecs de festa
// (com les entitats de src/entitats.php i les funcions de src/pages/{associacions,repertori,uniformes,subvencions,societat}.php)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::economia::{data_llegible, euros, round2};
use crate::entitats::{camp, estat, obs, Defecte, Entitat, Tipus, Valors, NOM_PERSONA_SQL};
use crate::{avui, Compas, Error, Result};
use chrono::{Duration, Local};
use rusqlite::{params, OptionalExtension};
use serde_json::Value;
use std::collections::BTreeMap;

pub const CARRECS: [&str; 6] = [
    "presidencia",
    "vicepresidencia",
    "secretaria",
    "tresoreria",
    "vocal",
    "altre_carrec",
];
pub const ORDRE_CARRECS_SQL: &str = "CASE t.carrec WHEN 'presidencia' THEN 1 WHEN 'vicepresidencia' THEN 2 WHEN 'secretaria' THEN 3 \
     WHEN 'tresoreria' THEN 4 WHEN 'vocal' THEN 5 ELSE 6 END";
const TIPUS_DOCUMENTS: [&str; 11] = [
    "estatuts",
    "reglament",
    "acta",
    "registre",
    "fiscal",
    "asseguranca",
    "contracte",
    "conveni",
    "llicencia",
    "subvencio",
    "altre_document",
];
/// Extensions que es poden guardar als documents i el seu tipus MIME
pub const FITXERS_PERMESOS: [(&str, &str); 12] = [
    ("pdf", "application/pdf"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("png", "image/png"),
    ("txt", "text/plain"),
    ("odt", "application/vnd.oasis.opendocument.text"),
    ("ods", "application/vnd.oasis.opendocument.spreadsheet"),
    ("doc", "application/msword"),
    ("docx", "application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
    ("xls", "application/vnd.ms-excel"),
    ("xlsx", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
    ("csv", "text/csv"),
];
pub const MIDA_DOCUMENT_MB: u64 = 20;
pub const ESTATS_OBRA: [&str; 4] = ["complet", "incomplet", "en_revisio", "retirat"];
const TIPUS_UNIFORMES: [&str; 9] = [
    "samarreta",
    "polo",
    "camisa",
    "dessuadora",
    "jaqueta",
    "pantalo",
    "motxilla",
    "gorra",
    "altre_uniforme",
];
const ESTATS_SUBVENCIO: [&str; 6] = ["prevista", "sollicitada", "concedida", "denegada", "justificada", "tancada"];
const TIPUS_ACTIVITATS: [&str; 8] = [
    "acte",
    "eixida",
    "viatge",
    "apat",
    "competicio",
    "curs_taller",
    "reunio_oberta",
    "altra_activitat",
];
const ESTATS_ACTIVITAT: [&str; 4] = ["inscripcio_oberta", "inscripcio_tancada", "realitzada", "anullada"];
/// Tipus d'agrupació de cada tipus d'entitat
const TIPUS_AGRUPACIO: [(&str, &[&str]); 7] = [
    (
        "societat_musical",
        &["banda", "banda_juvenil", "coral", "orquestra", "cambra", "altra"],
    ),
    ("club_esportiu", &["equip", "seccio", "altra"]),
    ("colla", &["seccio", "grup", "altra"]),
    ("associacio_cultural", &["grup", "seccio", "coral", "altra"]),
    ("ampa", &["comissio", "grup", "altra"]),
    ("comparsa", &["esquadra", "seccio", "comissio", "altra"]),
    ("altra_associacio", &["grup", "seccio", "comissio", "altra"]),
];

fn persona() -> crate::entitats::Camp {
    camp("persona_id", Tipus::Ref("persones")).req().llista()
}

/// Avís que es mostra a la llista (columna «Avís»); el calcula el `carrega` de cada entitat
fn amb_avis(e: &mut Entitat) {
    e.extres.push(("_avis", "app.avis", "NULL"));
}

fn posa_avis(f: &mut Valors, a: Option<String>) -> Result<()> {
    f.insert("_avis".into(), a.map(Value::String).unwrap_or(Value::Null));
    Ok(())
}

fn s<'a>(f: &'a Valors, k: &str) -> Option<&'a str> {
    f.get(k).and_then(Value::as_str).filter(|x| !x.is_empty())
}
fn i(f: &Valors, k: &str) -> Option<i64> {
    f.get(k).and_then(Value::as_i64)
}
fn n(f: &Valors, k: &str) -> Option<f64> {
    f.get(k).and_then(Value::as_f64)
}
pub(crate) fn d_mes(dies: i64) -> String {
    (Local::now().date_naive() + Duration::days(dies)).to_string()
}

pub fn entitats() -> Vec<Entitat> {
    let mut v = vec![];

    // ---------- Agrupacions ----------
    let mut agrupacions = Entitat::nova(
        "agrupacions",
        "agrupacions",
        "t.nom",
        "SELECT id, nom AS e FROM agrupacions ORDER BY nom",
    );
    agrupacions.cerca = vec!["t.nom"];
    agrupacions.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("tipus", Tipus::Opcions("tipus_agrupacio")).llista(),
        camp("descripcio", Tipus::Textarea),
        estat(),
        camp("data_creacio", Tipus::Date),
    ];
    agrupacions.fills = vec![
        ("membres", "agrupacio_id"),
        ("llicencies", "agrupacio_id"),
        ("activitats", "agrupacio_id"),
    ];
    v.push(agrupacions);

    let mut membres = Entitat::nova(
        "membres",
        "agrupacions",
        "p.cognoms, p.nom",
        &format!("SELECT t.id, {NOM_PERSONA_SQL} AS e FROM membres t JOIN persones p ON p.id = t.persona_id ORDER BY e"),
    );
    membres.from = "membres t JOIN persones p ON p.id = t.persona_id".into();
    membres.cerca = vec!["p.nom", "p.cognoms", "t.instrument_veu"];
    membres.camps = vec![
        persona(),
        camp("agrupacio_id", Tipus::Ref("agrupacions")).req().llista(),
        camp("instrument_veu", Tipus::Text).llista(),
        camp(
            "funcio",
            Tipus::Select(vec!["membre", "director_titular", "director_assistent", "responsable"]),
        )
        .llista()
        .defecte(Defecte::Valor("membre")),
        camp("data_alta", Tipus::Date).defecte(Defecte::Avui),
        camp("data_baixa", Tipus::Date),
        estat(),
        obs(),
    ];
    v.push(membres);

    // ---------- Instruments ----------
    let mut instruments = Entitat::nova(
        "instruments",
        "instruments",
        "t.inventari",
        "SELECT id, inventari || ' · ' || tipus || COALESCE(' ' || marca, '') AS e FROM instruments ORDER BY inventari",
    );
    instruments.cerca = vec!["t.inventari", "t.tipus", "t.marca", "t.model", "t.num_serie", "t.ubicacio"];
    instruments.camps = vec![
        camp("inventari", Tipus::Text).req().llista(),
        camp("tipus", Tipus::Text).req().llista().ajuda("ajuda.tipus_instrument"),
        camp("marca", Tipus::Text).llista(),
        camp("model", Tipus::Text).llista(),
        camp("num_serie", Tipus::Text),
        camp("estat", Tipus::Select(vec!["bo", "regular", "reparacio", "baixa"]))
            .llista()
            .defecte(Defecte::Valor("bo")),
        camp("ubicacio", Tipus::Text).llista(),
        camp("data_adquisicio", Tipus::Date),
        obs(),
    ];
    instruments.fills = vec![("cessions", "instrument_id"), ("manteniments", "instrument_id")];
    v.push(instruments);

    let mut manteniments = Entitat::nova(
        "manteniments",
        "instruments",
        "t.data DESC",
        "SELECT id, descripcio AS e FROM manteniments",
    );
    manteniments.camps = vec![
        camp("instrument_id", Tipus::Ref("instruments")).req().llista(),
        camp("data", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("descripcio", Tipus::Text).req().llista(),
        camp("cost", Tipus::Decimal).llista().euros(),
        obs(),
    ];
    v.push(manteniments);

    let mut cessions = Entitat::nova(
        "cessions",
        "instruments",
        "(t.data_retorn IS NOT NULL), t.data_entrega DESC",
        "SELECT c.id, i.inventari || ' · ' || i.tipus AS e FROM cessions c JOIN instruments i ON i.id = c.instrument_id",
    );
    cessions.from = "cessions t JOIN instruments i ON i.id = t.instrument_id JOIN persones p ON p.id = t.persona_id".into();
    cessions.cerca = vec!["i.inventari", "i.tipus", "p.nom", "p.cognoms"];
    cessions.filtres = vec![
        ("actives", "t.data_retorn IS NULL"),
        ("vencudes", "t.data_retorn IS NULL AND t.data_prevista < date('now','localtime')"),
    ];
    cessions.camps = vec![
        camp("instrument_id", Tipus::Ref("instruments")).req().llista(),
        persona(),
        camp("data_entrega", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("data_prevista", Tipus::Date).llista(),
        camp("data_retorn", Tipus::Date).llista(),
        camp("estat_entrega", Tipus::Text),
        camp("estat_retorn", Tipus::Text),
        camp("fianca", Tipus::Decimal).euros(),
        obs(),
    ];
    cessions.valida = Some(|c, d, id| {
        if s(d, "data_retorn").is_none() {
            let ja: i64 = c.conn.query_row(
                "SELECT COUNT(*) FROM cessions WHERE instrument_id = ? AND data_retorn IS NULL AND id IS NOT ?",
                params![i(d, "instrument_id"), id],
                |r| r.get(0),
            )?;
            if ja > 0 {
                return Ok(Some(c.t("err.instrument_cedit")));
            }
        }
        if let (Some(r), Some(e)) = (s(d, "data_retorn"), s(d, "data_entrega")) {
            if r < e {
                return Ok(Some(c.t("err.dates")));
            }
        }
        Ok(None)
    });
    v.push(cessions);

    // ---------- Uniformes ----------
    let mut uniformes = Entitat::nova(
        "uniformes",
        "instruments",
        "(t.estat <> 'actiu'), t.tipus, t.nom",
        "SELECT id, nom AS e FROM uniformes ORDER BY nom",
    );
    uniformes.cerca = vec!["t.nom", "t.talles", "t.observacions"];
    uniformes.camps = vec![
        camp("nom", Tipus::Text).req().llista().ajuda("ajuda.uniforme_nom"),
        camp("tipus", Tipus::Select(TIPUS_UNIFORMES.to_vec())).llista(),
        camp("talles", Tipus::Text).llista().ajuda("ajuda.talles"),
        camp("preu", Tipus::Decimal)
            .llista()
            .euros()
            .etiqueta("camp.preu_venda")
            .ajuda("ajuda.uniforme_preu"),
        estat(),
        obs(),
    ];
    uniformes.despres = Some(|c, id, d| {
        let t = talles_text(s(d, "talles")).join(", ");
        c.conn.execute(
            "UPDATE uniformes SET talles = ? WHERE id = ?",
            params![if t.is_empty() { None } else { Some(t) }, id],
        )?;
        Ok(())
    });
    uniformes.fills = vec![("uniforme_compres", "uniforme_id"), ("uniforme_lliuraments", "uniforme_id")];
    v.push(uniformes);

    let mut compres = Entitat::nova(
        "uniforme_compres",
        "instruments",
        "t.data DESC, t.id DESC",
        "SELECT id, data AS e FROM uniforme_compres",
    );
    compres.from = "uniforme_compres t JOIN uniformes u ON u.id = t.uniforme_id".into();
    compres.cerca = vec!["u.nom", "t.talla", "t.proveidor", "t.observacions"];
    compres.camps = vec![
        camp("uniforme_id", Tipus::Ref("uniformes")).req().llista(),
        camp("data", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("talla", Tipus::Talla).llista(),
        camp("quantitat", Tipus::Number).req().llista(),
        camp("preu_unitat", Tipus::Decimal).llista().euros(),
        camp("proveidor", Tipus::Text).llista(),
        obs(),
    ];
    compres.valida = Some(|c, d, _| c.valida_talla(d));
    v.push(compres);

    let mut lliuraments = Entitat::nova(
        "uniforme_lliuraments",
        "instruments",
        "(t.tipus = 'prestec' AND t.data_retorn IS NULL) DESC, t.data DESC, t.id DESC",
        "SELECT id, data AS e FROM uniforme_lliuraments",
    );
    lliuraments.from = "uniforme_lliuraments t JOIN uniformes u ON u.id = t.uniforme_id JOIN persones p ON p.id = t.persona_id".into();
    lliuraments.cerca = vec!["u.nom", "t.talla", "p.nom", "p.cognoms", "t.observacions"];
    lliuraments.filtres = vec![("prestecs", "t.tipus = 'prestec' AND t.data_retorn IS NULL")];
    lliuraments.camps = vec![
        camp("uniforme_id", Tipus::Ref("uniformes")).req().llista(),
        persona(),
        camp("talla", Tipus::Talla).llista(),
        camp("quantitat", Tipus::Number).req().llista().defecte(Defecte::Valor("1")),
        camp("data", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("tipus", Tipus::Select(vec!["venda", "prestec", "gratuit"]))
            .llista()
            .defecte(Defecte::Valor("venda"))
            .ajuda("ajuda.lliurament_tipus"),
        camp("import", Tipus::Decimal).llista().euros().ajuda("ajuda.lliurament_import"),
        camp("data_retorn", Tipus::Date).llista().ajuda("ajuda.lliurament_retorn"),
        obs(),
    ];
    lliuraments.valida = Some(|c, d, _| {
        if let Some(m) = c.valida_talla(d)? {
            return Ok(Some(m));
        }
        if s(d, "data_retorn").is_some() && s(d, "tipus") != Some("prestec") {
            return Ok(Some(c.t("err.retorn_prestec")));
        }
        Ok(match (s(d, "data_retorn"), s(d, "data")) {
            (Some(r), Some(x)) if r < x => Some(c.t("err.dates")),
            _ => None,
        })
    });
    amb_avis(&mut lliuraments);
    lliuraments.carrega = Some(|c, f| {
        let a = avis_lliurament(c, f)?;
        posa_avis(f, a)
    });
    v.push(lliuraments);

    // ---------- Repertori ----------
    let mut obres = Entitat::nova(
        "obres",
        "agrupacions",
        "t.titol COLLATE NOCASE",
        "SELECT id, titol AS e FROM obres ORDER BY titol COLLATE NOCASE",
    );
    obres.from = "obres t LEFT JOIN tipus_obres tp ON tp.id = t.tipus_id".into();
    obres.cerca = vec![
        "t.titol",
        "t.compositor",
        "t.arranjador",
        "t.numero_arxiu",
        "t.ubicacio",
        "t.material",
        "t.observacions",
        "tp.nom",
    ];
    obres.camps = vec![
        camp("titol", Tipus::Text).req().llista(),
        camp("tipus_id", Tipus::Ref("tipus_obres"))
            .llista()
            .etiqueta("rep.tipus_obra")
            .ajuda("ajuda.tipus_obra"),
        camp("compositor", Tipus::Text).llista(),
        camp("arranjador", Tipus::Text).ajuda("ajuda.opcional"),
        camp(
            "agrupacions",
            Tipus::Refs("agrupacions", "obra_agrupacions", "obra_id", "agrupacio_id"),
        )
        .ajuda("ajuda.obra_agrupacions"),
        camp("numero_arxiu", Tipus::Text)
            .llista()
            .defecte(Defecte::NumeroArxiu)
            .ajuda("ajuda.numero_arxiu"),
        camp("ubicacio", Tipus::Text).llista().ajuda("ajuda.ubicacio"),
        camp("material", Tipus::Text).ajuda("ajuda.material"),
        camp("estat", Tipus::Select(ESTATS_OBRA.to_vec()))
            .llista()
            .defecte(Defecte::Valor("complet")),
        camp("digitalitzada", Tipus::Bool).llista().ajuda("ajuda.digitalitzada"),
        camp("observacions", Tipus::Textarea).ajuda("ajuda.obra_observacions"),
    ];
    obres.valida = Some(|c, d, id| {
        let Some(num) = s(d, "numero_arxiu") else { return Ok(None) };
        let ja: Option<i64> = c
            .conn
            .query_row(
                "SELECT id FROM obres WHERE numero_arxiu = ? AND id IS NOT ?",
                params![num, id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(ja.map(|_| c.tf("err.numero_arxiu", &[num])))
    });
    amb_avis(&mut obres);
    obres.carrega = Some(|c, f| {
        let a = avis_obra(c, f)?;
        posa_avis(f, a)
    });
    v.push(obres);

    let mut tipus_obres = Entitat::nova(
        "tipus_obres",
        "agrupacions",
        "(t.estat <> 'actiu'), COALESCE(t.ordre, 999999), t.nom",
        "SELECT id, nom AS e FROM tipus_obres ORDER BY COALESCE(ordre, 999999), nom",
    );
    tipus_obres.cerca = vec!["t.nom"];
    tipus_obres.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("ordre", Tipus::Number).llista().ajuda("ajuda.ordre"),
        estat(),
        obs(),
    ];
    tipus_obres.fills = vec![("obres", "tipus_id")];
    tipus_obres.elimina_permes = Some(|c, id| {
        let n: i64 = c
            .conn
            .query_row("SELECT COUNT(*) FROM obres WHERE tipus_id = ?", [id], |r| r.get(0))?;
        Ok((n > 0).then(|| c.t("err.tipus_obra_en_us")))
    });
    v.push(tipus_obres);

    // ---------- Junta i reunions ----------
    let mut carrecs = Entitat::nova(
        "carrecs",
        "societat",
        "(t.data_fi IS NOT NULL AND t.data_fi < date('now','localtime')), t.data_inici DESC, CASE t.carrec WHEN 'presidencia' THEN 1 \
         WHEN 'vicepresidencia' THEN 2 WHEN 'secretaria' THEN 3 WHEN 'tresoreria' THEN 4 WHEN 'vocal' THEN 5 ELSE 6 END",
        "SELECT id, carrec AS e FROM carrecs",
    );
    carrecs.from = "carrecs t JOIN persones p ON p.id = t.persona_id".into();
    carrecs.cerca = vec!["p.nom", "p.cognoms", "t.descripcio"];
    carrecs.filtres = vec![("vigents", "(t.data_fi IS NULL OR t.data_fi >= date('now','localtime'))")];
    carrecs.camps = vec![
        persona(),
        camp("carrec", Tipus::Select(CARRECS.to_vec()))
            .llista()
            .defecte(Defecte::Valor("vocal")),
        camp("descripcio", Tipus::Text).llista().ajuda("ajuda.carrec_descripcio"),
        camp("data_inici", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("data_fi", Tipus::Date).llista().ajuda("ajuda.carrec_fi"),
        obs(),
    ];
    carrecs.valida = Some(|c, d, _| Ok(dates(c, d, "data_inici", "data_fi")));
    v.push(carrecs);

    let mut reunions = Entitat::nova(
        "reunions",
        "societat",
        "t.data DESC, t.hora DESC",
        "SELECT id, data AS e FROM reunions ORDER BY data DESC",
    );
    reunions.cerca = vec!["t.lloc", "t.ordre_del_dia", "t.acords"];
    reunions.camps = vec![
        camp(
            "tipus",
            Tipus::Select(vec!["junta", "assemblea_ordinaria", "assemblea_extraordinaria"]),
        )
        .llista()
        .defecte(Defecte::Valor("junta")),
        camp("data", Tipus::Date).req().llista(),
        camp("hora", Tipus::Time).llista(),
        camp("hora_segona", Tipus::Time).ajuda("ajuda.hora_segona"),
        camp("lloc", Tipus::Text).llista(),
        camp("data_convocatoria", Tipus::Date).defecte(Defecte::Avui),
        camp("ordre_del_dia", Tipus::Textarea).ajuda("ajuda.una_per_linia"),
        camp("estat", Tipus::Select(vec!["convocada", "celebrada", "anullada"]))
            .llista()
            .defecte(Defecte::Valor("convocada")),
        camp("assistents", Tipus::Textarea).ajuda("ajuda.assistents"),
        camp("desenvolupament", Tipus::Textarea).ajuda("ajuda.desenvolupament"),
        camp("acords", Tipus::Textarea).ajuda("ajuda.acords"),
        camp("hora_fi", Tipus::Time),
        obs(),
    ];
    v.push(reunions);

    // ---------- Documents i comunicats ----------
    let mut documents = Entitat::nova(
        "documents",
        "societat",
        "t.tipus, t.titol",
        "SELECT id, titol AS e FROM documents ORDER BY titol",
    );
    documents.from = "documents t LEFT JOIN persones p ON p.id = t.persona_id".into();
    documents.cerca = vec!["t.titol", "t.observacions", "p.nom", "p.cognoms", "t.fitxer_nom"];
    documents.filtres = vec![
        (
            "caduquen",
            "t.data_caducitat IS NOT NULL AND t.data_caducitat <= date('now','localtime','+60 days')",
        ),
        ("sense_fitxer", "t.fitxer_nom IS NULL"),
    ];
    documents.camps = vec![
        camp("titol", Tipus::Text).req().llista(),
        camp("tipus", Tipus::Select(TIPUS_DOCUMENTS.to_vec()))
            .llista()
            .defecte(Defecte::Valor("altre_document")),
        camp("persona_id", Tipus::Ref("persones")).llista().ajuda("ajuda.document_persona"),
        camp("data_document", Tipus::Date).llista(),
        camp("data_caducitat", Tipus::Date).llista().ajuda("ajuda.caducitat"),
        camp("subvencio_id", Tipus::Ref("subvencions")).ajuda("ajuda.document_subvencio"),
        camp("fitxer", Tipus::Fitxer).ajuda("ajuda.fitxer"),
        obs(),
    ];
    amb_avis(&mut documents);
    documents.carrega = Some(|c, f| {
        let a = avis_document(c, f)?;
        posa_avis(f, a)
    });
    v.push(documents);

    let mut comunicats = Entitat::nova(
        "comunicats",
        "societat",
        "t.data DESC, t.id DESC",
        "SELECT id, assumpte AS e FROM comunicats",
    );
    comunicats.nomes_lectura = true;
    comunicats.cerca = vec!["t.assumpte", "t.destinataris", "t.cos"];
    comunicats.camps = vec![
        camp("data", Tipus::Date).llista(),
        camp("assumpte", Tipus::Text).llista(),
        camp("destinataris", Tipus::Text).llista(),
        camp("n_destinataris", Tipus::Number).llista(),
        camp("cos", Tipus::Textarea),
        camp("adreces", Tipus::Textarea),
        camp("usuari", Tipus::Text),
    ];
    v.push(comunicats);

    // ---------- Subvencions ----------
    let mut subvencions = Entitat::nova(
        "subvencions",
        "economia",
        "COALESCE(t.exercici, 0) DESC, CASE t.estat WHEN 'concedida' THEN 1 WHEN 'sollicitada' THEN 2 WHEN 'prevista' THEN 3 \
         WHEN 'justificada' THEN 4 ELSE 5 END, t.nom",
        "SELECT s.id, s.nom || COALESCE(' (' || s.exercici || ')', '') AS e FROM subvencions s ORDER BY COALESCE(s.exercici, 0) DESC, s.nom",
    );
    subvencions.from = "subvencions t LEFT JOIN organismes o ON o.id = t.organisme_id".into();
    subvencions.cerca = vec!["t.nom", "t.expedient", "t.objecte", "t.observacions", "o.nom"];
    subvencions.filtres = vec![
        ("en_curs", "t.estat IN ('prevista', 'sollicitada', 'concedida')"),
        ("per_justificar", "t.estat = 'concedida'"),
        (
            "per_cobrar",
            "t.estat IN ('concedida', 'justificada') AND COALESCE(t.import_concedit, 0) > 0.005 + \
             (SELECT COALESCE(SUM(c.import), 0) FROM subvencio_cobraments c WHERE c.subvencio_id = t.id)",
        ),
    ];
    subvencions.suma = Some("import_concedit");
    subvencions.camps = vec![
        camp("nom", Tipus::Text)
            .req()
            .llista()
            .etiqueta("camp.convocatoria")
            .ajuda("ajuda.subvencio_nom"),
        camp("organisme_id", Tipus::Ref("organismes"))
            .req()
            .llista()
            .ajuda("ajuda.organisme"),
        camp("exercici", Tipus::Number).llista().defecte(Defecte::Any),
        camp("expedient", Tipus::Text).ajuda("ajuda.expedient"),
        camp("objecte", Tipus::Text).ajuda("ajuda.subvencio_objecte"),
        camp("estat", Tipus::Select(ESTATS_SUBVENCIO.to_vec()))
            .llista()
            .defecte(Defecte::Valor("prevista"))
            .etiqueta("camp.estat_subvencio")
            .ajuda("ajuda.subvencio_estat"),
        camp(
            "requisits",
            Tipus::Refs("requisits_justificacio", "subvencio_requisits", "subvencio_id", "requisit_id"),
        )
        .etiqueta("camp.com_es_justifica")
        .ajuda("ajuda.subvencio_requisits"),
        camp("data_limit_sollicitud", Tipus::Date),
        camp("data_sollicitud", Tipus::Date),
        camp("data_resolucio", Tipus::Date),
        camp("data_limit_justificacio", Tipus::Date).llista(),
        camp("data_justificacio", Tipus::Date),
        camp("import_pressupost", Tipus::Decimal).euros().ajuda("ajuda.import_pressupost"),
        camp("import_sollicitat", Tipus::Decimal).euros(),
        camp("import_concedit", Tipus::Decimal).euros().llista(),
        camp("import_justificar", Tipus::Decimal).euros().ajuda("ajuda.import_justificar"),
        obs(),
    ];
    subvencions.valida = Some(|c, d, _| {
        if ["import_pressupost", "import_sollicitat", "import_concedit", "import_justificar"]
            .iter()
            .any(|k| n(d, k).is_some_and(|x| x < 0.0))
        {
            return Ok(Some(c.t("err.import_positiu")));
        }
        Ok(i(d, "exercici").filter(|e| !(1900..=2200).contains(e)).map(|_| c.t("err.exercici")))
    });
    subvencions.fills = vec![
        ("subvencio_cobraments", "subvencio_id"),
        ("subvencio_despeses", "subvencio_id"),
        ("documents", "subvencio_id"),
    ];
    amb_avis(&mut subvencions);
    subvencions.carrega = Some(|c, f| {
        let a = avis_subvencio(c, f)?;
        posa_avis(f, a)
    });
    v.push(subvencions);

    let mut organismes = Entitat::nova(
        "organismes",
        "economia",
        "(t.estat <> 'actiu'), COALESCE(t.ordre, 999999), t.nom",
        "SELECT id, nom AS e FROM organismes ORDER BY (estat <> 'actiu'), COALESCE(ordre, 999999), nom",
    );
    organismes.cerca = vec!["t.nom", "t.observacions"];
    organismes.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp(
            "requisits",
            Tipus::Refs("requisits_justificacio", "organisme_requisits", "organisme_id", "requisit_id"),
        )
        .etiqueta("camp.com_es_justifica_normalment")
        .ajuda("ajuda.organisme_requisits"),
        camp("ordre", Tipus::Number).llista().ajuda("ajuda.ordre"),
        estat(),
        obs(),
    ];
    organismes.fills = vec![("subvencions", "organisme_id")];
    organismes.elimina_permes = Some(|c, id| {
        let n: i64 = c
            .conn
            .query_row("SELECT COUNT(*) FROM subvencions WHERE organisme_id = ?", [id], |r| r.get(0))?;
        Ok((n > 0).then(|| c.t("err.organisme_en_us")))
    });
    v.push(organismes);

    let mut requisits = Entitat::nova(
        "requisits_justificacio",
        "economia",
        "(t.estat <> 'actiu'), COALESCE(t.ordre, 999999), t.nom",
        "SELECT id, nom AS e FROM requisits_justificacio ORDER BY (estat <> 'actiu'), COALESCE(ordre, 999999), nom",
    );
    requisits.cerca = vec!["t.nom", "t.descripcio"];
    requisits.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("descripcio", Tipus::Text).llista().ajuda("ajuda.requisit_descripcio"),
        camp("ordre", Tipus::Number).llista().ajuda("ajuda.ordre"),
        estat().ajuda("ajuda.requisit_estat"),
        obs(),
    ];
    requisits.elimina_permes = Some(|c, id| {
        let n: i64 = c
            .conn
            .query_row("SELECT COUNT(*) FROM subvencio_requisits WHERE requisit_id = ?", [id], |r| r.get(0))?;
        Ok((n > 0).then(|| c.t("err.requisit_en_us")))
    });
    v.push(requisits);

    let mut cobraments = Entitat::nova(
        "subvencio_cobraments",
        "economia",
        "t.data DESC, t.id DESC",
        "SELECT id, data AS e FROM subvencio_cobraments",
    );
    cobraments.from = "subvencio_cobraments t JOIN subvencions s ON s.id = t.subvencio_id".into();
    cobraments.cerca = vec!["s.nom", "t.concepte", "t.observacions"];
    cobraments.suma = Some("import");
    cobraments.camps = vec![
        camp("subvencio_id", Tipus::Ref("subvencions")).req().llista(),
        camp("data", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("concepte", Tipus::Text).llista().ajuda("ajuda.cobrament_concepte"),
        camp("import", Tipus::Decimal).req().euros().llista(),
        camp("compte", Tipus::Select(vec!["banc", "caixa"]))
            .llista()
            .defecte(Defecte::Valor("banc"))
            .ajuda("ajuda.cobrament_compte"),
        obs(),
    ];
    cobraments.valida = Some(|c, d, _| Ok(n(d, "import").is_none_or(|x| x <= 0.0).then(|| c.t("err.import_positiu"))));
    v.push(cobraments);

    let mut despeses = Entitat::nova(
        "subvencio_despeses",
        "economia",
        "m.data, m.id",
        "SELECT id, id AS e FROM subvencio_despeses",
    );
    despeses.from = "subvencio_despeses t JOIN moviments m ON m.id = t.moviment_id JOIN subvencions s ON s.id = t.subvencio_id".into();
    despeses.cerca = vec!["m.concepte", "m.proveidor", "m.justificant", "s.nom", "t.observacions"];
    despeses.suma = Some("import");
    despeses.camps = vec![
        camp("subvencio_id", Tipus::Ref("subvencions")).req().llista(),
        camp("moviment_id", Tipus::Ref("moviments"))
            .req()
            .llista()
            .etiqueta("camp.despesa")
            .ajuda("ajuda.despesa_imputada"),
        camp("import", Tipus::Decimal)
            .euros()
            .llista()
            .etiqueta("camp.import_imputat")
            .ajuda("ajuda.import_imputat"),
        obs(),
    ];
    despeses.valida = Some(|c, d, id| c.valida_despesa_subvencio(d, id));
    despeses.despres = Some(|c, id, _| {
        c.conn.execute(
            "UPDATE subvencio_despeses SET import = (SELECT m.import - COALESCE((SELECT SUM(x.import) FROM subvencio_despeses x \
             WHERE x.moviment_id = m.id AND x.id <> ?1), 0) FROM moviments m WHERE m.id = subvencio_despeses.moviment_id) WHERE id = ?1 AND import IS NULL",
            [id],
        )?;
        Ok(())
    });
    v.push(despeses);

    // ---------- Categories d'edat, activitats, llicències, federades i càrrecs de festa ----------
    let mut categories = Entitat::nova(
        "categories",
        "socis",
        "COALESCE(t.ordre, 999999), t.edat_min, t.nom",
        "SELECT id, nom AS e FROM categories ORDER BY COALESCE(ordre, 999999), edat_min, nom",
    );
    categories.cerca = vec!["t.nom", "t.observacions"];
    categories.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("edat_min", Tipus::Number)
            .req()
            .llista()
            .defecte(Defecte::Valor("0"))
            .ajuda("ajuda.categoria_edat"),
        camp("edat_max", Tipus::Number).req().llista().defecte(Defecte::Valor("120")),
        camp("ordre", Tipus::Number).llista().ajuda("ajuda.ordre"),
        obs(),
    ];
    categories.valida = Some(|c, d, _| {
        let (a, b) = (i(d, "edat_min").unwrap_or(0), i(d, "edat_max").unwrap_or(0));
        Ok((a < 0 || b < a || b > 150).then(|| c.t("err.edats")))
    });
    v.push(categories);

    let mut activitats = Entitat::nova(
        "activitats",
        "societat",
        "(t.data < date('now','localtime')), CASE WHEN t.data >= date('now','localtime') THEN t.data END, t.data DESC, t.hora",
        "SELECT id, nom || ' (' || strftime('%d/%m/%Y', data) || ')' AS e FROM activitats ORDER BY data DESC, nom",
    );
    activitats.from = "activitats t LEFT JOIN agrupacions a ON a.id = t.agrupacio_id".into();
    activitats.cerca = vec!["t.nom", "t.lloc", "t.descripcio", "t.observacions", "a.nom"];
    activitats.filtres = vec![
        ("properes", "t.data >= date('now','localtime') AND t.estat <> 'anullada'"),
        ("obertes", "t.estat = 'inscripcio_oberta'"),
        ("any_actual", "t.data >= date('now','localtime','start of year')"),
    ];
    activitats.camps = vec![
        camp("nom", Tipus::Text).req().llista().ajuda("ajuda.activitat_nom"),
        camp("tipus", Tipus::Select(TIPUS_ACTIVITATS.to_vec()))
            .llista()
            .defecte(Defecte::Valor("acte"))
            .etiqueta("camp.tipus_activitat"),
        camp("data", Tipus::Date).req().llista(),
        camp("hora", Tipus::Time).llista(),
        camp("data_fi", Tipus::Date).ajuda("ajuda.activitat_data_fi"),
        camp("lloc", Tipus::Text).llista(),
        camp("agrupacio_id", Tipus::Ref("agrupacions")).ajuda("ajuda.activitat_agrupacio"),
        camp("preu", Tipus::Decimal)
            .euros()
            .llista()
            .etiqueta("camp.preu_placa")
            .ajuda("ajuda.activitat_preu"),
        camp("places", Tipus::Number).llista().ajuda("ajuda.activitat_places"),
        camp("data_limit", Tipus::Date).etiqueta("camp.data_limit_inscripcio"),
        camp("estat", Tipus::Select(ESTATS_ACTIVITAT.to_vec()))
            .llista()
            .defecte(Defecte::Valor("inscripcio_oberta"))
            .etiqueta("camp.estat_activitat"),
        camp("descripcio", Tipus::Textarea).ajuda("ajuda.activitat_descripcio"),
        obs(),
    ];
    activitats.valida = Some(|c, d, _| {
        if let Some(m) = dates(c, d, "data", "data_fi") {
            return Ok(Some(m));
        }
        Ok((n(d, "preu").is_some_and(|x| x < 0.0) || i(d, "places").is_some_and(|x| x < 1)).then(|| c.t("err.activitat_valors")))
    });
    activitats.fills = vec![("activitat_inscripcions", "activitat_id")];
    amb_avis(&mut activitats);
    activitats.carrega = Some(|c, f| {
        let a = avis_activitat(c, f)?;
        posa_avis(f, a)
    });
    v.push(activitats);

    let mut inscripcions = Entitat::nova(
        "activitat_inscripcions",
        "societat",
        "p.cognoms, p.nom",
        &format!(
            "SELECT t.id, ac.nom || ' · ' || {NOM_PERSONA_SQL} AS e FROM activitat_inscripcions t JOIN persones p ON p.id = t.persona_id \
             JOIN activitats ac ON ac.id = t.activitat_id ORDER BY ac.data DESC, e"
        ),
    );
    inscripcions.from =
        "activitat_inscripcions t JOIN persones p ON p.id = t.persona_id JOIN activitats ac ON ac.id = t.activitat_id".into();
    inscripcions.cerca = vec!["p.nom", "p.cognoms", "ac.nom", "t.observacions"];
    inscripcions.suma = Some("import");
    inscripcions.camps = vec![
        camp("activitat_id", Tipus::Ref("activitats")).req().llista(),
        persona(),
        camp("places", Tipus::Number)
            .req()
            .llista()
            .defecte(Defecte::Valor("1"))
            .etiqueta("camp.places_inscripcio")
            .ajuda("ajuda.inscripcio_places"),
        camp("import", Tipus::Decimal).euros().llista().ajuda("ajuda.inscripcio_import"),
        camp("data", Tipus::Date)
            .llista()
            .defecte(Defecte::Avui)
            .etiqueta("camp.data_inscripcio"),
        camp("rebut_id", Tipus::Ref("rebuts")).llista().ajuda("ajuda.inscripcio_rebut"),
        obs(),
    ];
    inscripcions.valida = Some(|c, d, id| c.valida_inscripcio(d, id));
    inscripcions.despres = Some(|c, id, _| {
        c.conn.execute(
            "UPDATE activitat_inscripcions SET import = (SELECT ROUND(a.preu * activitat_inscripcions.places, 2) FROM activitats a \
             WHERE a.id = activitat_inscripcions.activitat_id AND a.preu IS NOT NULL) WHERE id = ? AND import IS NULL",
            [id],
        )?;
        Ok(())
    });
    v.push(inscripcions);

    let mut llicencies = Entitat::nova(
        "llicencies",
        "socis",
        "(t.estat = 'baixa'), COALESCE(t.temporada, '') DESC, p.cognoms, p.nom",
        "SELECT id, numero AS e FROM llicencies",
    );
    llicencies.from = "llicencies t JOIN persones p ON p.id = t.persona_id LEFT JOIN agrupacions a ON a.id = t.agrupacio_id".into();
    llicencies.cerca = vec!["p.nom", "p.cognoms", "t.numero", "t.federacio", "t.temporada", "a.nom"];
    llicencies.filtres = vec![
        ("temporada_actual", "t.temporada = {exercici}"),
        (
            "llic_caduquen",
            "t.estat <> 'baixa' AND ((t.data_caducitat IS NOT NULL AND t.data_caducitat <= date('now','localtime','+30 days')) \
             OR (t.revisio_medica IS NOT NULL AND t.revisio_medica <= date('now','localtime','+30 days')))",
        ),
        ("sense_revisio", "t.estat <> 'baixa' AND t.revisio_medica IS NULL"),
        ("en_tramit", "t.estat = 'tramit'"),
    ];
    llicencies.camps = vec![
        persona(),
        camp("agrupacio_id", Tipus::Ref("agrupacions"))
            .llista()
            .ajuda("ajuda.llicencia_agrupacio"),
        camp("federacio", Tipus::Text)
            .llista()
            .suggeriments("llicencies.federacio")
            .ajuda("ajuda.llicencia_federacio"),
        camp("numero", Tipus::Text).llista().etiqueta("camp.numero_llicencia"),
        camp("temporada", Tipus::Text)
            .llista()
            .defecte(Defecte::Exercici)
            .etiqueta("camp.temporada"),
        camp("data_alta", Tipus::Date).defecte(Defecte::Avui).etiqueta("camp.data_tramit"),
        camp("data_caducitat", Tipus::Date).llista().ajuda("ajuda.llicencia_caducitat"),
        camp("revisio_medica", Tipus::Date).llista().ajuda("ajuda.revisio_medica"),
        camp("import", Tipus::Decimal).euros().ajuda("ajuda.llicencia_import"),
        camp("estat", Tipus::Select(vec!["tramit", "actiu", "baixa"]))
            .llista()
            .defecte(Defecte::Valor("tramit"))
            .etiqueta("camp.estat_llicencia"),
        obs(),
    ];
    amb_avis(&mut llicencies);
    llicencies.carrega = Some(|c, f| {
        let a = avis_llicencia(c, f)?;
        posa_avis(f, a)
    });
    v.push(llicencies);

    let mut federades = Entitat::nova(
        "entitats_federades",
        "socis",
        "(t.estat <> 'actiu'), t.nom",
        "SELECT id, nom AS e FROM entitats_federades ORDER BY nom",
    );
    federades.from = "entitats_federades t LEFT JOIN persones p ON p.id = t.persona_id".into();
    federades.cerca = vec!["t.nom", "t.cif", "t.poblacio", "t.numero", "t.email", "p.nom", "p.cognoms"];
    federades.suma = Some("quota");
    federades.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("numero", Tipus::Text).llista().etiqueta("camp.numero_federada"),
        camp("tipus", Tipus::Text)
            .llista()
            .etiqueta("camp.tipus_federada")
            .suggeriments("entitats_federades.tipus"),
        camp("cif", Tipus::Text),
        camp("adreca", Tipus::Text),
        camp("codi_postal", Tipus::Text),
        camp("poblacio", Tipus::Text).llista(),
        camp("telefon", Tipus::Tel),
        camp("email", Tipus::Email),
        camp("persona_id", Tipus::Ref("persones"))
            .llista()
            .etiqueta("camp.representant")
            .ajuda("ajuda.representant"),
        camp("data_alta", Tipus::Date).defecte(Defecte::Avui),
        camp("data_baixa", Tipus::Date),
        camp("quota", Tipus::Decimal).euros().llista().ajuda("ajuda.quota_federada"),
        estat(),
        obs(),
    ];
    federades.valida = Some(|c, d, _| {
        if n(d, "quota").is_some_and(|x| x < 0.0) {
            return Ok(Some(c.t("err.import_positiu")));
        }
        Ok(dates(c, d, "data_alta", "data_baixa"))
    });
    v.push(federades);

    let mut festa = Entitat::nova(
        "carrecs_festa",
        "societat",
        "t.exercici DESC, t.id",
        "SELECT id, carrec AS e FROM carrecs_festa",
    );
    festa.from = "carrecs_festa t JOIN persones p ON p.id = t.persona_id".into();
    festa.cerca = vec!["p.nom", "p.cognoms", "t.carrec", "t.exercici"];
    festa.filtres = vec![("exercici_actual", "t.exercici = {exercici}")];
    festa.camps = vec![
        camp("exercici", Tipus::Text)
            .req()
            .llista()
            .defecte(Defecte::Exercici)
            .ajuda("ajuda.exercici_festa"),
        camp("carrec", Tipus::Text)
            .req()
            .llista()
            .etiqueta("camp.carrec_festa")
            .suggeriments("carrecs_festa")
            .ajuda("ajuda.carrec_festa"),
        persona(),
        camp("data", Tipus::Date).llista().etiqueta("camp.data_proclamacio"),
        obs(),
    ];
    v.push(festa);

    v
}

fn dates(c: &Compas, d: &Valors, a: &str, b: &str) -> Option<String> {
    match (s(d, a), s(d, b)) {
        (Some(x), Some(y)) if y < x => Some(c.t("err.dates")),
        _ => None,
    }
}

/// «s, M ,l» → ["S", "M", "L"] (sense repetides i en l'ordre escrit)
pub fn talles_text(t: Option<&str>) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for x in t.unwrap_or("").split([',', ';', '/']) {
        let x = x.split_whitespace().collect::<Vec<_>>().join(" ").to_uppercase();
        if !x.is_empty() && !v.contains(&x) {
            v.push(x);
        }
    }
    v
}

/// Avís d'un document segons la data de caducitat
fn avis_document(c: &Compas, f: &Valors) -> Result<Option<String>> {
    let Some(d) = s(f, "data_caducitat") else { return Ok(None) };
    Ok(if d < avui().as_str() {
        Some(c.tf("doc.caducat", &[&data_llegible(d)]))
    } else if d <= d_mes(60).as_str() {
        Some(c.tf("doc.caduca", &[&data_llegible(d)]))
    } else {
        None
    })
}

fn avis_obra(c: &Compas, f: &Valors) -> Result<Option<String>> {
    Ok(s(f, "estat")
        .filter(|e| ["incomplet", "en_revisio"].contains(e))
        .map(|e| c.t(&format!("rep.avis_{e}"))))
}

fn avis_lliurament(c: &Compas, f: &Valors) -> Result<Option<String>> {
    let Some(u) = i(f, "uniforme_id") else { return Ok(None) };
    let talla = s(f, "talla").unwrap_or("").to_string();
    Ok(c.existencies(u)?.get(&talla).filter(|e| e.2 < 0).map(|_| c.t("unif.avis_negatiu")))
}

fn avis_subvencio(c: &Compas, f: &Valors) -> Result<Option<String>> {
    let (tipus, data) = match s(f, "estat") {
        Some("prevista") => ("sollicitud", s(f, "data_limit_sollicitud")),
        Some("concedida") => ("justificacio", s(f, "data_limit_justificacio")),
        _ => return Ok(None),
    };
    let Some(data) = data else { return Ok(None) };
    let Ok(d) = chrono::NaiveDate::parse_from_str(data, "%Y-%m-%d") else {
        return Ok(None);
    };
    let dies = (d - Local::now().date_naive()).num_days();
    Ok(if dies > 30 {
        None
    } else if dies < 0 {
        Some(c.tf(&format!("subv.termini_passat_{tipus}"), &[&data_llegible(data)]))
    } else {
        Some(c.tf(&format!("subv.queden_{tipus}"), &[&dies.to_string(), &data_llegible(data)]))
    })
}

fn avis_activitat(c: &Compas, f: &Valors) -> Result<Option<String>> {
    if matches!(s(f, "estat"), Some("anullada") | Some("realitzada")) {
        return Ok(None);
    }
    if let (Some(places), Some(id)) = (i(f, "places"), i(f, "id")) {
        if c.places_ocupades(id, None)? >= places {
            return Ok(Some(c.t("act.avis_completa")));
        }
    }
    Ok(
        (s(f, "estat") == Some("inscripcio_oberta") && s(f, "data_limit").is_some_and(|d| d < avui().as_str()))
            .then(|| c.t("act.avis_termini")),
    )
}

fn avis_llicencia(c: &Compas, f: &Valors) -> Result<Option<String>> {
    if s(f, "estat") == Some("baixa") {
        return Ok(None);
    }
    let (hui, prop) = (avui(), d_mes(30));
    let mut a = vec![];
    for (camp, passat, prop_k) in [
        ("data_caducitat", "llic.caducada", "llic.caduca"),
        ("revisio_medica", "llic.revisio_caducada", "llic.revisio_caduca"),
    ] {
        if let Some(d) = s(f, camp) {
            if d < hui.as_str() {
                a.push(c.tf(passat, &[&data_llegible(d)]));
            } else if d <= prop.as_str() {
                a.push(c.tf(prop_k, &[&data_llegible(d)]));
            }
        }
    }
    Ok((!a.is_empty()).then(|| a.join(" · ")))
}

impl Compas {
    /// Tipus d'agrupació del tipus d'entitat, més els que ja hi ha guardats
    pub(crate) fn opcions_agrupacio(&self) -> Result<Vec<&'static str>> {
        let tipus = self.tipus_entitat();
        let mut ops: Vec<&'static str> = TIPUS_AGRUPACIO
            .iter()
            .find(|(k, _)| *k == tipus)
            .map(|(_, v)| v.to_vec())
            .unwrap_or_else(|| vec!["seccio", "grup", "comissio", "altra"]);
        let mut st = self
            .conn
            .prepare("SELECT DISTINCT tipus FROM agrupacions WHERE tipus IS NOT NULL")?;
        let usades: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        for u in usades {
            if let Some(x) = TIPUS_AGRUPACIO.iter().flat_map(|(_, v)| v.iter()).find(|x| **x == u) {
                if !ops.contains(x) {
                    let pos = ops.len().saturating_sub(1);
                    ops.insert(pos, x);
                }
            }
        }
        Ok(ops)
    }

    /// Valors per a triar en un camp de text: els ja usats (i, per als càrrecs de festa, els habituals del tipus d'entitat)
    pub(crate) fn suggeriments(&self, font: &str) -> Result<Vec<String>> {
        let usats = |taula: &str, col: &str| -> Result<Vec<String>> {
            let mut st = self.conn.prepare(&format!(
                "SELECT DISTINCT {col} FROM {taula} WHERE COALESCE({col}, '') <> '' ORDER BY {col} COLLATE ALFA LIMIT 200"
            ))?;
            let v = st.query_map([], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
            Ok(v)
        };
        Ok(match font {
            "carrecs_festa" => {
                let mut v = crate::textos::paquet(self.idioma())
                    .tipus
                    .get(&self.tipus_entitat())
                    .map(|t| t.carrecs.clone())
                    .unwrap_or_default();
                for x in usats("carrecs_festa", "carrec")? {
                    if !v.contains(&x) {
                        v.push(x);
                    }
                }
                v
            }
            f => match f.split_once('.') {
                Some((t, c)) => usats(t, c)?,
                None => vec![],
            },
        })
    }

    /// Número d'arxiu que es proposa per a una obra nova: el següent al de l'última («ARX-0027» → «ARX-0028»)
    pub fn seguent_numero_arxiu(&self) -> Result<Option<String>> {
        let ultim: Option<String> = self
            .conn
            .query_row(
                "SELECT numero_arxiu FROM obres WHERE numero_arxiu IS NOT NULL ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?;
        let Some(ultim) = ultim else { return Ok(None) };
        let xifres = ultim.chars().rev().take_while(char::is_ascii_digit).count();
        if xifres == 0 {
            return Ok(None);
        }
        let prefix = &ultim[..ultim.len() - xifres];
        let mut st = self
            .conn
            .prepare("SELECT numero_arxiu FROM obres WHERE numero_arxiu LIKE ? || '%'")?;
        let tots: Vec<String> = st.query_map([prefix], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        let max = tots
            .iter()
            .filter_map(|x| {
                x.strip_prefix(prefix)
                    .filter(|r| !r.is_empty() && r.chars().all(|c| c.is_ascii_digit()))
                    .and_then(|r| r.parse::<u64>().ok())
            })
            .max()
            .unwrap_or(0);
        let mut n = max + 1;
        loop {
            let p = format!("{prefix}{n:0xifres$}");
            if !tots.contains(&p) {
                return Ok(Some(p));
            }
            n += 1;
        }
    }

    /// Existències d'un article per talla: talla → (total, en préstec, disponibles)
    pub fn existencies(&self, uniforme: i64) -> Result<BTreeMap<String, (i64, i64, i64)>> {
        let talles: Option<String> = self
            .conn
            .query_row("SELECT talles FROM uniformes WHERE id = ?", [uniforme], |r| r.get(0))
            .optional()?
            .flatten();
        let mut m: Vec<(String, (i64, i64, i64))> = talles_text(talles.as_deref()).into_iter().map(|t| (t, (0, 0, 0))).collect();
        let mut posa = |t: String, f: &dyn Fn(&mut (i64, i64, i64))| match m.iter_mut().find(|(x, _)| *x == t) {
            Some((_, v)) => f(v),
            None => {
                let mut v = (0, 0, 0);
                f(&mut v);
                m.push((t, v));
            }
        };
        let mut st = self
            .conn
            .prepare("SELECT COALESCE(talla, ''), SUM(quantitat) FROM uniforme_compres WHERE uniforme_id = ? GROUP BY 1")?;
        for r in st.query_map([uniforme], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
            let (t, q) = r?;
            posa(t, &|v| v.0 += q);
        }
        let mut st = self.conn.prepare(
            "SELECT COALESCE(talla, ''), SUM(CASE WHEN tipus <> 'prestec' THEN quantitat ELSE 0 END), \
             SUM(CASE WHEN tipus = 'prestec' AND data_retorn IS NULL THEN quantitat ELSE 0 END) FROM uniforme_lliuraments WHERE uniforme_id = ? GROUP BY 1",
        )?;
        for r in st.query_map([uniforme], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?))
        })? {
            let (t, fora, prest) = r?;
            posa(t, &|v| {
                v.0 -= fora;
                v.1 += prest;
            });
        }
        // L'ordre: el de les talles de l'article (BTreeMap per a la interfície; l'ordre real va a `talles_ordenades`)
        Ok(m.into_iter().map(|(t, (a, b, _))| (t, (a, b, a - b))).collect())
    }

    /// Les existències en l'ordre de les talles de l'article
    pub fn existencies_ordenades(&self, uniforme: i64) -> Result<Vec<(String, i64, i64, i64)>> {
        self.requereix("instruments.view")?;
        let e = self.existencies(uniforme)?;
        let talles: Option<String> = self
            .conn
            .query_row("SELECT talles FROM uniformes WHERE id = ?", [uniforme], |r| r.get(0))
            .optional()?
            .flatten();
        let ordre = talles_text(talles.as_deref());
        let mut v: Vec<(String, i64, i64, i64)> = e.into_iter().map(|(t, (a, b, c))| (t, a, b, c)).collect();
        v.sort_by_key(|(t, ..)| ordre.iter().position(|x| x == t).unwrap_or(usize::MAX));
        Ok(v)
    }

    /// Talla d'una compra o d'un lliurament i que la quantitat siga positiva
    fn valida_talla(&self, d: &Valors) -> Result<Option<String>> {
        if i(d, "quantitat").unwrap_or(0) <= 0 {
            return Ok(Some(self.t("err.quantitat")));
        }
        let talles: Option<String> = self
            .conn
            .query_row("SELECT talles FROM uniformes WHERE id = ?", [i(d, "uniforme_id")], |r| r.get(0))
            .optional()?
            .flatten();
        let talles = talles_text(talles.as_deref());
        if talles.is_empty() {
            return Ok(None);
        }
        Ok(match s(d, "talla") {
            None => Some(self.tf("err.tria_talla", &[&talles.join(", ")])),
            Some(t) if !talles.iter().any(|x| x == t) => Some(self.tf("err.talla", &[t, &talles.join(", ")])),
            _ => None,
        })
    }

    /// Una despesa no es pot imputar (entre totes les subvencions) per més del que val
    fn valida_despesa_subvencio(&self, d: &Valors, id: Option<i64>) -> Result<Option<String>> {
        let m: Option<(String, f64)> = self
            .conn
            .query_row("SELECT tipus, import FROM moviments WHERE id = ?", [i(d, "moviment_id")], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let Some((tipus, import)) = m.filter(|(t, _)| t == "despesa") else {
            return Ok(Some(self.t("err.no_es_despesa")));
        };
        let _ = tipus;
        if n(d, "import").is_some_and(|x| x <= 0.0) {
            return Ok(Some(self.t("err.import_positiu")));
        }
        let altres: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(import), 0) FROM subvencio_despeses WHERE moviment_id = ? AND id IS NOT ?",
            params![i(d, "moviment_id"), id],
            |r| r.get(0),
        )?;
        let disponible = round2(import - altres);
        if disponible <= 0.0 {
            return Ok(Some(self.tf("err.despesa_ja_imputada", &[&euros(import)])));
        }
        Ok(n(d, "import")
            .filter(|x| *x > disponible + 0.005)
            .map(|_| self.tf("err.despesa_massa", &[&euros(disponible)])))
    }

    pub fn places_ocupades(&self, activitat: i64, sense: Option<i64>) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(SUM(places), 0) FROM activitat_inscripcions WHERE activitat_id = ? AND id IS NOT ?",
            params![activitat, sense],
            |r| r.get(0),
        )?)
    }

    fn valida_inscripcio(&self, d: &Valors, id: Option<i64>) -> Result<Option<String>> {
        let a: Option<(i64, String, Option<i64>)> = self
            .conn
            .query_row(
                "SELECT id, estat, places FROM activitats WHERE id = ?",
                [i(d, "activitat_id")],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((aid, estat, places)) = a else {
            return Ok(Some(self.t("err.no_trobat")));
        };
        let p = i(d, "places");
        if p.is_none_or(|p| !(1..=999).contains(&p)) {
            return Ok(Some(self.t("err.inscripcio_places")));
        }
        if n(d, "import").is_some_and(|x| x < 0.0) {
            return Ok(Some(self.t("err.import_positiu")));
        }
        if estat == "anullada" {
            return Ok(Some(self.t("err.activitat_anullada")));
        }
        let rep: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM activitat_inscripcions WHERE activitat_id = ? AND persona_id = ? AND id IS NOT ?",
                params![aid, i(d, "persona_id"), id],
                |r| r.get(0),
            )
            .optional()?;
        if rep.is_some() {
            return Ok(Some(self.t("err.inscripcio_repetida")));
        }
        if let Some(max) = places {
            let ocupades = self.places_ocupades(aid, id)?;
            if ocupades + p.unwrap_or(0) > max {
                return Ok(Some(self.tf("err.activitat_completa", &[&(max - ocupades).to_string()])));
            }
        }
        Ok(None)
    }

    /// Guarda un fitxer dins del document (substitueix l'anterior), com desa_fitxer_document de PHP
    pub fn desa_fitxer_document(&mut self, id: i64, cami: &std::path::Path) -> Result<()> {
        self.requereix("societat.edit")?;
        let nom_original = cami.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let ext = cami.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let Some((_, mime)) = FITXERS_PERMESOS.iter().find(|(e, _)| *e == ext) else {
            let llista = FITXERS_PERMESOS
                .iter()
                .filter(|(e, _)| *e != "csv")
                .map(|(e, _)| *e)
                .collect::<Vec<_>>()
                .join(", ");
            return Err(Error::validacio(Some("fitxer"), self.tf("doc.err_tipus", &[&llista])));
        };
        let mida = std::fs::metadata(cami)
            .map_err(|_| Error::validacio(Some("fitxer"), self.t("doc.err_pujar")))?
            .len();
        if mida > MIDA_DOCUMENT_MB * 1024 * 1024 {
            return Err(Error::validacio(
                Some("fitxer"),
                self.tf("doc.err_mida", &[&MIDA_DOCUMENT_MB.to_string()]),
            ));
        }
        let bytes = std::fs::read(cami).map_err(|_| Error::validacio(Some("fitxer"), self.t("doc.err_pujar")))?;
        let nom: String = nom_original
            .chars()
            .map(|c| if "\\/:*?\"<>|".contains(c) || (c as u32) < 0x20 { '_' } else { c })
            .take(150)
            .collect();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO document_fitxers(document_id, contingut) VALUES(?, ?) ON CONFLICT(document_id) DO UPDATE SET contingut = excluded.contingut",
            params![id, bytes],
        )?;
        let n = tx.execute(
            "UPDATE documents SET fitxer_nom = ?, fitxer_tipus = ?, fitxer_mida = ? WHERE id = ?",
            params![nom, mime, mida as i64, id],
        )?;
        if n == 0 {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        }
        tx.commit()?;
        self.audita("modifica", Some("documents"), Some(id), Some(&nom))
    }

    /// El fitxer d'un document: (nom, contingut)
    pub fn fitxer_document(&self, id: i64) -> Result<(String, Vec<u8>)> {
        self.requereix("societat.view")?;
        let r: Option<(Option<String>, Vec<u8>)> = self
            .conn
            .query_row(
                "SELECT d.fitxer_nom, f.contingut FROM documents d JOIN document_fitxers f ON f.document_id = d.id WHERE d.id = ?",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (nom, bytes) = r.ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        Ok((nom.unwrap_or_else(|| format!("document-{id}")), bytes))
    }

    /// Extensions que es poden adjuntar a un document
    pub fn extensions_documents() -> Vec<&'static str> {
        FITXERS_PERMESOS.iter().map(|(e, _)| *e).filter(|e| *e != "csv").collect()
    }
}
