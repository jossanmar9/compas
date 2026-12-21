// Economia: tarifes, domiciliacions (mandats SEPA), rebuts, remeses i el fitxer XML per al banc, com src/pages/economia.php i src/sepa.php.
// Compàs fa rebuts, no factures: els rebuts no entren en el sistema de facturació (Verifactu).
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::entitats::{camp, estat, obs, Defecte, Entitat, Tipus, NOM_PERSONA_SQL};
use crate::escola::{es_major_edat, Opcio};
use crate::{avui, data_valida, db, Compas, Error, Result};
use chrono::{Datelike, Months, NaiveDate};
use rusqlite::{params, params_from_iter, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/* ---------------- IBAN, BIC i identificador de creditor ---------------- */

pub const FORMATS_SEPA: [&str; 2] = ["pain.008.001.02", "pain.008.001.08"];

/// «es12 3456…» → «ES123456…»
pub fn iban_net(iban: &str) -> String {
    iban.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_uppercase()
}

/// Resta mòdul 97 d'un text numèric llarg
fn mod97(numeric: &str) -> u32 {
    numeric.bytes().fold(0u32, |r, b| (r * 10 + (b - b'0') as u32) % 97)
}

/// A=10 … Z=35
fn lletres_a_numeros(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                (c as u32 - 55).to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

pub fn iban_valid(iban: &str) -> bool {
    let i = iban_net(iban);
    let b = i.as_bytes();
    if i.len() < 15 || i.len() > 34 || !b[..2].iter().all(u8::is_ascii_uppercase) || !b[2..4].iter().all(u8::is_ascii_digit) {
        return false;
    }
    if i.starts_with("ES") && i.len() != 24 {
        return false;
    }
    mod97(&lletres_a_numeros(&format!("{}{}", &i[4..], &i[..4]))) == 1
}

/// Accepta també el compte espanyol antic (CCC de 20 xifres) i el converteix en IBAN
pub fn iban_entrada(s: &str) -> String {
    let i = iban_net(s);
    if i.len() == 20 && i.bytes().all(|b| b.is_ascii_digit()) {
        return format!("ES{:02}{i}", 98 - mod97(&format!("{i}142800")));
    }
    i
}

/// «ES12 3456 7890 …»
pub fn iban_format(iban: &str) -> String {
    iban_net(iban)
        .as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// «ES12 •••• 1234»: per als llistats
pub fn iban_amagat(iban: &str) -> String {
    let i = iban_net(iban);
    if i.len() < 8 {
        i
    } else {
        format!("{} •••• {}", &i[..4], &i[i.len() - 4..])
    }
}

pub fn bic_valid(bic: &str) -> bool {
    let b = bic.trim().to_uppercase();
    let b = b.as_bytes();
    (b.len() == 8 || b.len() == 11) && b[..6].iter().all(u8::is_ascii_uppercase) && b[6..].iter().all(u8::is_ascii_alphanumeric)
}

/// Identificador de creditor SEPA (AT-02): país + dígits de control + sufix + NIF
pub fn identificador_creditor(nif: &str, sufix: &str) -> String {
    let nif = iban_net(nif);
    let mut sufix: String = iban_net(sufix).chars().take(3).collect();
    if sufix.is_empty() {
        sufix = "000".into();
    }
    let control = 98 - mod97(&lletres_a_numeros(&format!("{nif}ES00")));
    format!("ES{control:02}{sufix:0>3}{nif}")
}

/// Text amb només els caràcters permesos en SEPA (sense accents, ñ → n, ç → c)
pub fn text_sepa(s: &str, max: usize) -> String {
    let mut o = String::new();
    for c in s.chars() {
        let r: &str = match c {
            'à' | 'á' | 'â' | 'ä' => "a",
            'À' | 'Á' | 'Â' | 'Ä' => "A",
            'è' | 'é' | 'ê' | 'ë' => "e",
            'È' | 'É' | 'Ê' | 'Ë' => "E",
            'ì' | 'í' | 'î' | 'ï' => "i",
            'Ì' | 'Í' | 'Î' | 'Ï' => "I",
            'ò' | 'ó' | 'ô' | 'ö' => "o",
            'Ò' | 'Ó' | 'Ô' | 'Ö' => "O",
            'ù' | 'ú' | 'û' | 'ü' => "u",
            'Ù' | 'Ú' | 'Û' | 'Ü' => "U",
            'ñ' => "n",
            'Ñ' => "N",
            'ç' => "c",
            'Ç' => "C",
            '·' => ".",
            'ª' => "a",
            'º' => "o",
            '’' | '‘' => "'",
            '“' | '”' | '«' | '»' => "",
            '–' | '—' => "-",
            '€' => "EUR",
            '&' => "+",
            c if c.is_ascii_alphanumeric() || "/-?:().,'+ ".contains(c) => {
                o.push(c);
                continue;
            }
            _ => " ",
        };
        o.push_str(r);
    }
    o.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

/// Identificador d'una transacció o missatge: sense espais i amb els caràcters bàsics
pub fn id_sepa(s: &str, max: usize) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '/')
        .take(max)
        .collect()
}

/// «1.234,50 €»
pub fn euros(x: f64) -> String {
    let x = round2(x);
    let neg = x < 0.0;
    let cents = (x.abs() * 100.0).round() as i64;
    let (e, c) = (cents / 100, cents % 100);
    let digits = e.to_string();
    let mut grups = vec![];
    let mut i = digits.len();
    while i > 3 {
        grups.push(&digits[i - 3..i]);
        i -= 3;
    }
    grups.push(&digits[..i]);
    grups.reverse();
    format!("{}{},{c:02} €", if neg { "-" } else { "" }, grups.join("."))
}

/// Arrodoneix a cèntims com round() de PHP (que corregeix l'error de coma flotant: 2,675 → 2,68)
pub fn round2(x: f64) -> f64 {
    ((x * 100.0 * 1e6).round() / 1e6).round() / 100.0
}

fn fmt_pct(x: f64) -> String {
    let s = format!("{x:.2}").replace('.', ",");
    format!("{} %", s.trim_end_matches('0').trim_end_matches(','))
}

/// Referència única d'un mandat: «CMP-000012»
pub fn referencia_mandat(id: i64) -> String {
    format!("CMP-{id:06}")
}

/* ---------------- Entitats ---------------- */

const PERIODICITATS: [&str; 5] = ["anual", "semestral", "trimestral", "mensual", "unica"];
const ESTATS_REBUT: [&str; 4] = ["per_cobrar", "pagat", "retornat", "anullat"];
const FORMES: [&str; 3] = ["domiciliacio", "efectiu", "transferencia"];

pub fn entitats() -> Vec<Entitat> {
    let mut v = vec![];

    let mut tarifes = Entitat::nova(
        "tarifes",
        "economia",
        "t.tipus, t.nom COLLATE ALFA",
        "SELECT id, nom AS e FROM tarifes ORDER BY nom COLLATE ALFA",
    );
    tarifes.cerca = vec!["t.nom"];
    tarifes.camps = vec![
        camp("nom", Tipus::Text).req().llista().ajuda("ajuda.tarifa_nom"),
        camp("tipus", Tipus::Select(vec!["quota_soci", "matricula", "classe", "altres"]))
            .llista()
            .defecte(Defecte::Valor("quota_soci")),
        camp("tipus_soci", Tipus::Ref("tipus_socis"))
            .llista()
            .ajuda("ajuda.tarifa_tipus_soci"),
        camp("assignatura_id", Tipus::Ref("assignatures"))
            .llista()
            .ajuda("ajuda.tarifa_assignatura"),
        camp("periodicitat", Tipus::Select(PERIODICITATS.to_vec()))
            .llista()
            .defecte(Defecte::Valor("anual"))
            .ajuda("ajuda.tarifa_periodicitat"),
        camp("import", Tipus::Decimal).req().llista().euros(),
        estat(),
        obs(),
    ];
    tarifes.valida = Some(|c, d, _| {
        if d.get("import").and_then(Value::as_f64).is_none_or(|x| x < 0.0) {
            return Ok(Some(c.t("err.import")));
        }
        let tipus = d.get("tipus").and_then(Value::as_str).unwrap_or("");
        let per = d.get("periodicitat").and_then(Value::as_str).unwrap_or("");
        let permeses: &[&str] = match tipus {
            "quota_soci" => &["anual", "semestral", "trimestral", "mensual"],
            "matricula" => &["unica"],
            "classe" => &["anual", "trimestral", "mensual"],
            _ => return Ok(None),
        };
        if !permeses.contains(&per) {
            let noms = permeses.iter().map(|p| c.t(&format!("opt.{p}"))).collect::<Vec<_>>().join(", ");
            return Ok(Some(c.tf("err.tarifa_periodicitat", &[&c.t(&format!("opt.{tipus}")), &noms])));
        }
        Ok(None)
    });
    v.push(tarifes);

    let mut tipus_socis = Entitat::nova(
        "tipus_socis",
        "socis",
        "COALESCE(t.ordre, 999999), t.nom",
        "SELECT id, nom AS e FROM tipus_socis ORDER BY COALESCE(ordre, 999999), nom",
    );
    tipus_socis.ordre = "(t.estat <> 'actiu'), COALESCE(t.ordre, 999999), t.nom";
    tipus_socis.cerca = vec!["t.nom", "t.descripcio"];
    tipus_socis.camps = vec![
        camp("nom", Tipus::Text).req().llista(),
        camp("descripcio", Tipus::Text).llista().ajuda("ajuda.tipus_soci_descripcio"),
        camp("ordre", Tipus::Number).llista().ajuda("ajuda.ordre"),
        camp("full_alta", Tipus::Bool)
            .llista()
            .defecte(Defecte::Valor("1"))
            .ajuda("ajuda.tipus_soci_full_alta"),
        estat(),
        obs(),
    ];
    tipus_socis.fills = vec![("tarifes", "tipus_soci")];
    tipus_socis.elimina_permes = Some(|c, id| {
        let n: i64 = c.conn.query_row(
            "SELECT (SELECT COUNT(*) FROM socis WHERE tipus = ?1) + (SELECT COUNT(*) FROM tarifes WHERE tipus_soci = ?1)",
            [id],
            |r| r.get(0),
        )?;
        Ok((n > 0).then(|| c.t("err.tipus_soci_en_us")))
    });
    v.push(tipus_socis);

    let mut mandats = Entitat::nova(
        "mandats",
        "economia",
        "p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
        &format!("SELECT m.id, {NOM_PERSONA_SQL} || ' · ' || m.referencia AS e FROM mandats m JOIN persones p ON p.id = m.persona_id ORDER BY e COLLATE ALFA"),
    );
    mandats.from = "mandats t JOIN persones p ON p.id = t.persona_id".into();
    mandats.cerca = vec!["p.nom", "p.cognoms", "t.titular", "t.referencia", "t.iban"];
    mandats.camps = vec![
        camp("persona_id", Tipus::Ref("persones"))
            .req()
            .llista()
            .etiqueta("camp.titular_persona")
            .ajuda("ajuda.mandat_persona"),
        camp("titular", Tipus::Text).ajuda("ajuda.mandat_titular"),
        camp("iban", Tipus::Iban).req().llista(),
        camp("bic", Tipus::Text).ajuda("ajuda.bic"),
        camp("referencia", Tipus::Text).llista().ajuda("ajuda.mandat_referencia"),
        camp("data_signatura", Tipus::Date).req().llista().defecte(Defecte::Avui),
        estat(),
        obs(),
    ];
    mandats.valida = Some(|c, d, id| {
        if !d.get("iban").and_then(Value::as_str).is_some_and(iban_valid) {
            return Ok(Some(c.t("err.iban")));
        }
        if d.get("bic").and_then(Value::as_str).is_some_and(|b| !bic_valid(b)) {
            return Ok(Some(c.t("err.bic")));
        }
        if d.get("estat").and_then(Value::as_str) == Some("actiu") {
            let n: i64 = c.conn.query_row(
                "SELECT COUNT(*) FROM mandats WHERE persona_id = ? AND estat = 'actiu' AND id IS NOT ?",
                params![d.get("persona_id").and_then(Value::as_i64), id],
                |r| r.get(0),
            )?;
            if n > 0 {
                return Ok(Some(c.t("err.mandat_actiu")));
            }
        }
        Ok(None)
    });
    mandats.despres = Some(|c, id, d| {
        c.conn
            .execute("UPDATE mandats SET bic = upper(bic) WHERE id = ? AND bic IS NOT NULL", [id])?;
        if d.get("referencia").is_none_or(Value::is_null) {
            c.conn
                .execute("UPDATE mandats SET referencia = ? WHERE id = ?", params![referencia_mandat(id), id])?;
        }
        Ok(())
    });
    mandats.fills = vec![("rebuts", "mandat_id")];
    v.push(mandats);

    let mut rebuts = Entitat::nova(
        "rebuts",
        "economia",
        "t.data_emissio DESC, t.numero DESC",
        &format!("SELECT r.id, r.numero || ' · ' || {NOM_PERSONA_SQL} AS e FROM rebuts r JOIN persones p ON p.id = r.persona_id ORDER BY r.id DESC"),
    );
    rebuts.from = "rebuts t JOIN persones p ON p.id = t.persona_id".into();
    rebuts.cerca = vec!["p.nom", "p.cognoms", "t.numero", "t.concepte", "t.periode"];
    rebuts.suma = Some("import");
    rebuts.filtres = vec![
        ("per_cobrar", "t.estat IN ('per_cobrar', 'retornat')"),
        ("retornats", "t.estat = 'retornat'"),
        (
            "efectiu",
            "t.estat IN ('per_cobrar', 'retornat') AND t.forma_pagament <> 'domiciliacio'",
        ),
        (
            "domiciliar",
            "t.estat IN ('per_cobrar', 'retornat') AND t.forma_pagament = 'domiciliacio' AND t.remesa_id IS NULL",
        ),
        ("any", "substr(t.data_emissio, 1, 4) = strftime('%Y', 'now', 'localtime')"),
    ];
    rebuts.camps = vec![
        camp("numero", Tipus::Text)
            .llista()
            .etiqueta("camp.numero_rebut")
            .ajuda("ajuda.rebut_numero"),
        camp("persona_id", Tipus::Ref("persones"))
            .req()
            .llista()
            .etiqueta("camp.pagador")
            .ajuda("ajuda.rebut_persona"),
        camp("concepte", Tipus::Text).req().llista(),
        camp(
            "tipus",
            Tipus::Select(vec![
                "quota_soci",
                "matricula",
                "classe",
                "loteria",
                "activitat",
                "quota_entitat",
                "altres",
            ]),
        )
        .defecte(Defecte::Valor("altres")),
        camp("periode", Tipus::Text).ajuda("ajuda.rebut_periode"),
        camp("data_emissio", Tipus::Date).req().llista().defecte(Defecte::Avui),
        camp("import", Tipus::Decimal)
            .llista()
            .euros()
            .defecte(Defecte::Valor("0"))
            .ajuda("ajuda.rebut_import"),
        camp("forma_pagament", Tipus::Select(FORMES.to_vec()))
            .llista()
            .defecte(Defecte::Valor("efectiu")),
        camp("estat", Tipus::Select(ESTATS_REBUT.to_vec()))
            .llista()
            .defecte(Defecte::Valor("per_cobrar")),
        camp("data_pagament", Tipus::Date),
        camp("mandat_id", Tipus::Ref("mandats")).ajuda("ajuda.rebut_mandat"),
        camp("remesa_id", Tipus::Ref("remeses")).ajuda("ajuda.rebut_remesa"),
        obs(),
    ];
    rebuts.valida = Some(|c, d, _| {
        if d.get("import").and_then(Value::as_f64).is_some_and(|x| x < 0.0) {
            return Ok(Some(c.t("err.import")));
        }
        if d.get("estat").and_then(Value::as_str) == Some("pagat") && d.get("data_pagament").is_none_or(Value::is_null) {
            return Ok(Some(c.t("err.data_pagament")));
        }
        Ok(None)
    });
    rebuts.despres = Some(|c, id, d| {
        if d.get("numero").is_none_or(Value::is_null) {
            let n = c.numero_rebut_nou(d.get("data_emissio").and_then(Value::as_str))?;
            c.conn.execute("UPDATE rebuts SET numero = ? WHERE id = ?", params![n, id])?;
        }
        if d.get("import").is_none_or(Value::is_null) {
            c.conn
                .execute("UPDATE rebuts SET import = 0 WHERE id = ? AND import IS NULL", [id])?;
        }
        c.recalcula_rebut(id)
    });
    rebuts.elimina_permes = Some(|c, id| {
        let n: i64 = c.conn.query_row(
            "SELECT COUNT(*) FROM rebuts r JOIN remeses re ON re.id = r.remesa_id WHERE r.id = ?",
            [id],
            |r| r.get(0),
        )?;
        Ok((n > 0).then(|| c.t("err.rebut_en_remesa")))
    });
    rebuts.fills = vec![("rebut_linies", "rebut_id")];
    v.push(rebuts);

    let mut linies = Entitat::nova(
        "rebut_linies",
        "economia",
        "t.ordre, t.id",
        "SELECT id, concepte AS e FROM rebut_linies",
    );
    linies.camps = vec![
        camp("rebut_id", Tipus::Ref("rebuts")).req(),
        camp("concepte", Tipus::Text).req().llista(),
        camp("import", Tipus::Decimal).req().llista().euros().ajuda("ajuda.linia_import"),
        camp("alumne_id", Tipus::Ref("alumnes")).llista(),
        camp("ordre", Tipus::Number).defecte(Defecte::Valor("0")),
    ];
    linies.despres = Some(|c, _, d| c.recalcula_rebut(d.get("rebut_id").and_then(Value::as_i64).unwrap_or(0)));
    linies.despres_elimina = Some(|c, f| c.recalcula_rebut(f.get("rebut_id").and_then(Value::as_i64).unwrap_or(0)));
    v.push(linies);

    let mut remeses = Entitat::nova(
        "remeses",
        "economia",
        "t.data_cobrament DESC, t.id DESC",
        "SELECT id, referencia || ' (' || strftime('%d/%m/%Y', data_cobrament) || ')' AS e FROM remeses ORDER BY id DESC",
    );
    remeses.nomes_lectura = true;
    remeses.cerca = vec!["t.referencia"];
    remeses.camps = vec![
        camp("referencia", Tipus::Text).llista(),
        camp("data_creacio", Tipus::Date).llista(),
        camp("data_cobrament", Tipus::Date).llista(),
        camp("estat", Tipus::Select(vec!["preparada", "cobrada"])).llista(),
        obs(),
    ];
    remeses.fills = vec![("rebuts", "remesa_id")];
    v.push(remeses);

    v.extend(crate::loteria::entitats());
    v
}

/* ---------------- Rebuts ---------------- */

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Linia {
    pub concepte: String,
    pub import: f64,
    pub alumne_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebutPrevist {
    pub persona_id: i64,
    pub nom: String,
    pub concepte: String,
    pub tipus: String,
    pub periode: String,
    pub clau: String,
    pub linies: Vec<Linia>,
    pub total: f64,
    pub mandat_id: Option<i64>,
    /// domiciliacio (si té domiciliació activa) o efectiu
    pub forma: String,
    /// Número del rebut si ja s'havia fet
    pub existeix: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DemandaRebuts {
    /// socis o escola
    pub tipus: String,
    pub any: Option<i32>,
    pub curs: Option<i64>,
    #[serde(default)]
    pub periode: String,
    /// Per als rebuts d'una activitat
    #[serde(default)]
    pub activitat: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Previsualitzacio {
    pub titol: String,
    pub rebuts: Vec<RebutPrevist>,
    pub sense_tarifa: Vec<String>,
    pub sense_pagador: Vec<String>,
    pub nous: usize,
    pub total_nous: f64,
    pub sense_mandat: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpcionsGeneracio {
    pub any: i32,
    pub anys: Vec<(i32, String)>,
    /// Períodes de les quotes (només les periodicitats que tenen tarifa)
    pub periodes_quotes: Vec<(String, String)>,
    pub escola: bool,
    pub cursos: Vec<Opcio>,
    pub curs: Option<i64>,
    pub periodes_escola: Vec<(String, String)>,
    /// Activitats amb inscripcions per cobrar (si el mòdul està actiu)
    pub activitats: Option<Vec<Opcio>>,
    /// Si es poden fer els rebuts de les entitats federades
    pub federades: bool,
}

/// Un període: (codi, etiqueta, periodicitat o què es cobra, inici, fi)
type Periode = (String, String, &'static str, Option<String>, Option<String>);

fn darrer_dia(d: NaiveDate) -> NaiveDate {
    d.checked_add_months(Months::new(1)).unwrap_or(d).pred_opt().unwrap_or(d)
}

fn majuscula(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|p| p.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

impl Compas {
    pub fn mes_inici_exercici(&self) -> u32 {
        let m: u32 = self.config("mes_exercici").ok().flatten().and_then(|m| m.parse().ok()).unwrap_or(0);
        if (1..=12).contains(&m) {
            m
        } else {
            crate::textos::paquet(self.idioma())
                .tipus
                .get(&self.tipus_entitat())
                .map(|t| t.mes_exercici as u32)
                .filter(|m| (1..=12).contains(m))
                .unwrap_or(1)
        }
    }

    /// Any en què comença l'exercici d'avui
    pub fn any_exercici(&self) -> i32 {
        let hui = chrono::Local::now().date_naive();
        if hui.month() >= self.mes_inici_exercici() {
            hui.year()
        } else {
            hui.year() - 1
        }
    }

    pub fn nom_exercici(&self, any: i32) -> String {
        if self.mes_inici_exercici() == 1 {
            any.to_string()
        } else {
            format!("{any}-{}", any + 1)
        }
    }

    /// Períodes de les quotes d'un exercici (com periodes_quotes de PHP)
    fn periodes_quotes(&self, any: i32) -> Vec<Periode> {
        let m0 = self.mes_inici_exercici();
        let nom = self.nom_exercici(any);
        let inici = NaiveDate::from_ymd_opt(any, m0, 1).unwrap();
        let mes = |n: u32| inici.checked_add_months(Months::new(n - 1)).unwrap();
        let rang = |a: u32, b: u32| (Some(mes(a).to_string()), Some(darrer_dia(mes(b)).to_string()));
        let mut p = vec![];
        let (i, f) = rang(1, 12);
        p.push((
            "A".to_string(),
            self.tf(if m0 == 1 { "per.anual" } else { "per.anual_exercici" }, &[&nom]),
            "anual",
            i,
            f,
        ));
        for s in 1..=2 {
            let (i, f) = rang(s * 6 - 5, s * 6);
            p.push((format!("S{s}"), self.tf(&format!("per.semestre{s}"), &[&nom]), "semestral", i, f));
        }
        for t in 1..=4 {
            let (i, f) = rang(t * 3 - 2, t * 3);
            p.push((format!("T{t}"), self.tf(&format!("per.trimestre{t}"), &[&nom]), "trimestral", i, f));
        }
        for m in 1..=12 {
            let d = mes(m);
            let (i, f) = rang(m, m);
            p.push((
                format!("M{m:02}"),
                format!("{} {}", self.t(&format!("mes.{}", d.month())), d.year()),
                "mensual",
                i,
                f,
            ));
        }
        p
    }

    /// Períodes de cobrament de l'escola d'un curs (com periodes_escola de PHP)
    fn periodes_escola(&self, curs: i64) -> Result<Vec<Periode>> {
        let (nom, inici, fi): (String, Option<String>, Option<String>) =
            self.conn
                .query_row("SELECT nom, data_inici, data_fi FROM cursos WHERE id = ?", [curs], |r| {
                    Ok((r.get(0)?, r.get(1)?, r.get(2)?))
                })?;
        let mut p: Vec<Periode> = vec![("MAT".into(), self.tf("per.matricula", &[&nom]), "matricula", None, None)];
        let data = |d: &Option<String>| d.as_deref().and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
        if let (Some(i), Some(f)) = (data(&inici), data(&fi)) {
            let mut m = i.with_day(1).unwrap();
            let mut n = 0;
            while m <= f && n < 24 {
                p.push((
                    format!("M{}", m.format("%Y-%m")),
                    format!("{} {}", majuscula(&self.t(&format!("mes.{}", m.month()))), m.year()),
                    "mensual",
                    None,
                    None,
                ));
                m = m.checked_add_months(Months::new(1)).unwrap();
                n += 1;
            }
        }
        let mut st = self.conn.prepare("SELECT id, nom FROM periodes WHERE curs_id = ? ORDER BY ordre")?;
        let pers: Vec<(i64, String)> = st
            .query_map([curs], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        for (id, pn) in pers {
            p.push((format!("P{id}"), format!("{pn} · {nom}"), "trimestral", None, None));
        }
        p.push(("CURS".into(), self.tf("per.curs", &[&nom]), "anual", None, None));
        Ok(p)
    }

    pub fn opcions_generacio(&self, any: Option<i32>, curs: Option<i64>) -> Result<OpcionsGeneracio> {
        self.requereix("economia.edit")?;
        let actual = self.any_exercici();
        let any = any.unwrap_or(actual);
        let mut st = self
            .conn
            .prepare("SELECT DISTINCT periodicitat FROM tarifes WHERE tipus = 'quota_soci' AND estat = 'actiu'")?;
        let pers: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        let periodes_quotes = self
            .periodes_quotes(any)
            .into_iter()
            .filter(|p| pers.iter().any(|x| x == p.2))
            .map(|p| (p.0, p.1))
            .collect();
        let escola = self.modul_actiu("escola");
        let mut st = self.conn.prepare("SELECT id, nom FROM cursos ORDER BY data_inici DESC, nom DESC")?;
        let cursos: Vec<Opcio> = st
            .query_map([], |r| {
                Ok(Opcio {
                    id: r.get(0)?,
                    nom: r.get(1)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let curs = curs.filter(|c| cursos.iter().any(|x| x.id == *c)).or(self.curs_actual()?);
        let periodes_escola = match curs {
            Some(c) if escola => self.periodes_escola(c)?.into_iter().map(|p| (p.0, p.1)).collect(),
            _ => vec![],
        };
        Ok(OpcionsGeneracio {
            any,
            anys: (actual - 1..=actual + 1).map(|a| (a, self.nom_exercici(a))).collect(),
            periodes_quotes,
            escola,
            cursos,
            curs,
            periodes_escola,
            activitats: if self.modul_actiu("activitats") {
                let mut st = self.conn.prepare(
                    "SELECT a.id, a.nom || ' (' || strftime('%d/%m/%Y', a.data) || ')' FROM activitats a WHERE a.estat <> 'anullada' \
                     AND EXISTS (SELECT 1 FROM activitat_inscripcions i WHERE i.activitat_id = a.id AND i.rebut_id IS NULL AND COALESCE(i.import, 0) > 0) \
                     ORDER BY a.data DESC LIMIT 100",
                )?;
                let v = st
                    .query_map([], |r| {
                        Ok(Opcio {
                            id: r.get(0)?,
                            nom: r.get(1)?,
                        })
                    })?
                    .collect::<std::result::Result<_, _>>()?;
                Some(v)
            } else {
                None
            },
            federades: self.modul_actiu("entitats"),
        })
    }

    pub fn modul_actiu(&self, m: &str) -> bool {
        !self
            .config("moduls_desactivats")
            .ok()
            .flatten()
            .unwrap_or_default()
            .split(',')
            .any(|x| x == m)
    }

    fn es_soci_actiu(&self, persona: i64) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM socis WHERE persona_id = ? AND estat = 'actiu'",
            [persona],
            |r| r.get::<_, i64>(0),
        )? > 0)
    }

    /// Qui paga les classes d'un alumne: el pagador indicat, un tutor (el principal primer) o ell mateix si és major d'edat
    fn pagador_alumne(&self, alumne: i64, pagador: Option<i64>, persona: i64, naixement: Option<&str>) -> Result<Option<i64>> {
        if pagador.is_some() {
            return Ok(pagador);
        }
        let tutor: Option<i64> = self
            .conn
            .query_row(
                "SELECT tutor_id FROM tutories WHERE alumne_id = ? ORDER BY principal DESC, id LIMIT 1",
                [alumne],
                |r| r.get(0),
            )
            .optional()?;
        Ok(tutor.or_else(|| naixement.filter(|n| es_major_edat(n)).map(|_| persona)))
    }

    /// Els rebuts que es farien, sense fer-los
    pub fn previsualitza_rebuts(&self, d: &DemandaRebuts) -> Result<Previsualitzacio> {
        self.requereix("economia.edit")?;
        let (titol, rebuts, sense_tarifa, sense_pagador) = match d.tipus.as_str() {
            "socis" => {
                let any = d.any.unwrap_or_else(|| self.any_exercici());
                let p = self
                    .periodes_quotes(any)
                    .into_iter()
                    .find(|p| p.0 == d.periode)
                    .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let (r, st) = self.calcula_quotes(any, &p)?;
                (p.1, r, st, vec![])
            }
            "escola" => {
                let curs = d.curs.ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let p = self
                    .periodes_escola(curs)?
                    .into_iter()
                    .find(|p| p.0 == d.periode)
                    .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let (r, st, sp) = self.calcula_escola(curs, &p)?;
                (p.1, r, st, sp)
            }
            "activitat" if self.modul_actiu("activitats") => {
                let a = d.activitat.ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
                let (nom, r) = self.calcula_activitat(a)?;
                (nom, r, vec![], vec![])
            }
            "federades" if self.modul_actiu("entitats") => {
                let any = d.any.unwrap_or_else(|| self.any_exercici());
                let (r, sp) = self.calcula_federades(any)?;
                (self.tf("rebut.concepte_federada", &[&self.nom_exercici(any)]), r, vec![], sp)
            }
            _ => return Err(Error::NoTrobat(self.t("err.no_trobat"))),
        };
        let rebuts = self.completa_rebuts(rebuts)?;
        let nous: Vec<&RebutPrevist> = rebuts.iter().filter(|r| r.existeix.is_none() && r.total > 0.0).collect();
        Ok(Previsualitzacio {
            titol,
            nous: nous.len(),
            total_nous: round2(nous.iter().map(|r| r.total).sum()),
            sense_mandat: nous.iter().filter(|r| r.forma == "efectiu").count(),
            rebuts,
            sense_tarifa,
            sense_pagador,
        })
    }

    fn calcula_quotes(&self, any: i32, p: &Periode) -> Result<(Vec<RebutPrevist>, Vec<String>)> {
        let mut st = self
            .conn
            .prepare("SELECT * FROM tarifes WHERE tipus = 'quota_soci' AND estat = 'actiu' AND periodicitat = ? ORDER BY id")?;
        let mut tarifes: HashMap<String, (String, f64)> = HashMap::new();
        let files: Vec<(String, String, f64)> = st
            .query_map([p.2], |r| {
                let ts: Option<rusqlite::types::Value> = r.get("tipus_soci")?;
                let ts = match ts {
                    Some(rusqlite::types::Value::Integer(i)) => i.to_string(),
                    Some(rusqlite::types::Value::Text(t)) => t,
                    _ => String::new(),
                };
                Ok((ts, r.get("nom")?, r.get("import")?))
            })?
            .collect::<std::result::Result<_, _>>()?;
        for (ts, nom, import) in files {
            tarifes.entry(ts).or_insert((nom, import));
        }
        let mut st = self.conn.prepare(&format!(
            "SELECT s.id, s.persona_id, s.numero, s.tipus, {NOM_PERSONA_SQL} FROM socis s JOIN persones p ON p.id = s.persona_id \
             WHERE s.estat = 'actiu' AND (s.data_alta IS NULL OR s.data_alta <= ?) AND (s.data_baixa IS NULL OR s.data_baixa >= ?) \
             ORDER BY CAST(s.numero AS INTEGER), s.numero, p.cognoms, p.nom"
        ))?;
        type S = (i64, i64, Option<String>, Option<rusqlite::types::Value>, String);
        let socis: Vec<S> = st
            .query_map(params![p.4, p.3], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let mut sense = vec![];
        let mut rebuts = vec![];
        for (id, persona, numero, tipus, nom) in socis {
            let tipus = match tipus {
                Some(rusqlite::types::Value::Integer(i)) => i.to_string(),
                Some(rusqlite::types::Value::Text(t)) => t,
                _ => String::new(),
            };
            let Some((tnom, import)) = tarifes.get(&tipus).or_else(|| tarifes.get("")) else {
                sense.push(nom);
                continue;
            };
            if *import <= 0.0 {
                continue;
            }
            let numero = numero.filter(|n| !n.is_empty());
            rebuts.push(RebutPrevist {
                persona_id: persona,
                nom,
                concepte: self.tf("rebut.concepte_quota", &[&p.1]),
                tipus: "quota_soci".into(),
                periode: p.1.clone(),
                clau: format!("soci:{id}:{any}-{}", p.0),
                linies: vec![Linia {
                    concepte: match &numero {
                        Some(n) => format!("{tnom} · {}", self.tf("rebut.num_soci", &[n])),
                        None => tnom.clone(),
                    },
                    import: round2(*import),
                    alumne_id: None,
                }],
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        Ok((rebuts, sense))
    }

    fn calcula_escola(&self, curs: i64, p: &Periode) -> Result<(Vec<RebutPrevist>, Vec<String>, Vec<String>)> {
        let que = p.2;
        let nom_curs: String = self.conn.query_row("SELECT nom FROM cursos WHERE id = ?", [curs], |r| r.get(0))?;
        let pct = |k: &str| {
            self.config(k)
                .ok()
                .flatten()
                .and_then(|v| v.replace(',', ".").parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        let (pct_soci, pct_germans) = (pct("descompte_soci"), pct("descompte_germans"));
        let sql = if que == "matricula" {
            "SELECT id, nom, import, assignatura_id FROM tarifes WHERE tipus = 'matricula' AND estat = 'actiu' AND ?1 = ?1 ORDER BY id"
        } else {
            "SELECT id, nom, import, assignatura_id FROM tarifes WHERE tipus = 'classe' AND estat = 'actiu' AND periodicitat = ?1 ORDER BY id"
        };
        let mut st = self.conn.prepare(sql)?;
        let tarifes: Vec<(i64, String, f64, Option<i64>)> = st
            .query_map([que], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let mut per_assig: HashMap<i64, (i64, String, f64)> = HashMap::new();
        let mut generals = vec![];
        for (id, nom, import, assig) in &tarifes {
            match assig {
                Some(a) => {
                    per_assig.entry(*a).or_insert((*id, nom.clone(), *import));
                }
                None => generals.push((nom.clone(), *import)),
            }
        }
        let mut st = self.conn.prepare(
            "SELECT al.id, al.persona_id, al.pagador_id, al.descompte_pct, p.nom, p.cognoms, p.data_naixement, m.id FROM matricules m \
             JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id \
             WHERE m.curs_id = ? AND m.estat = 'actiu' AND al.estat = 'actiu' ORDER BY p.cognoms, p.nom",
        )?;
        type A = (i64, i64, Option<i64>, Option<f64>, String, Option<String>, Option<String>, i64);
        let alumnes: Vec<A> = st
            .query_map([curs], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                ))
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut st = self.conn.prepare(
            "SELECT mg.matricula_id, g.assignatura_id FROM matricules m JOIN matricula_grups mg ON mg.matricula_id = m.id \
             JOIN grups g ON g.id = mg.grup_id JOIN assignatures a ON a.id = g.assignatura_id \
             WHERE m.curs_id = ? AND m.estat = 'actiu' AND g.estat = 'actiu' ORDER BY mg.matricula_id, a.nom",
        )?;
        let mut grups: HashMap<i64, Vec<i64>> = HashMap::new();
        for x in st.query_map([curs], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)))? {
            let (m, a) = x?;
            grups.entry(m).or_default().push(a);
        }
        let (mut sense_tarifa, mut sense_pagador) = (vec![], vec![]);
        // Pagador → [(alumne, persona, descompte, nom, línies, subtotal)]
        type Fill = (i64, i64, f64, String, Vec<Linia>, f64);
        let mut per_pagador: Vec<(i64, Vec<Fill>)> = vec![];
        for (al, persona, pagador, desc, nom, cognoms, naix, matricula) in alumnes {
            let nom = format!("{nom} {}", cognoms.unwrap_or_default()).trim().to_string();
            let mut linies: Vec<Linia> = generals
                .iter()
                .map(|(t, i)| Linia {
                    concepte: format!("{t} — {nom}"),
                    import: round2(*i),
                    alumne_id: Some(al),
                })
                .collect();
            let mut vistes = vec![];
            for a in grups.get(&matricula).into_iter().flatten() {
                if let Some((tid, t, i)) = per_assig.get(a) {
                    if !vistes.contains(tid) {
                        vistes.push(*tid);
                        linies.push(Linia {
                            concepte: format!("{t} — {nom}"),
                            import: round2(*i),
                            alumne_id: Some(al),
                        });
                    }
                }
            }
            if linies.is_empty() {
                if !tarifes.is_empty() {
                    sense_tarifa.push(nom);
                }
                continue;
            }
            let Some(pag) = self.pagador_alumne(al, pagador, persona, naix.as_deref())? else {
                sense_pagador.push(nom);
                continue;
            };
            let subtotal: f64 = linies.iter().map(|l| l.import).sum();
            let f = (al, persona, desc.unwrap_or(0.0), nom, linies, subtotal);
            match per_pagador.iter_mut().find(|(p, _)| *p == pag) {
                Some((_, v)) => v.push(f),
                None => per_pagador.push((pag, vec![f])),
            }
        }
        let mut rebuts = vec![];
        for (pagador, mut fills) in per_pagador {
            // El germà amb més import paga sencer; els altres tenen el descompte de germans
            fills.sort_by(|a, b| b.5.partial_cmp(&a.5).unwrap_or(std::cmp::Ordering::Equal));
            let pagador_soci = self.es_soci_actiu(pagador)?;
            let mut linies = vec![];
            for (i, (al, persona, desc, nom, ls, subtotal)) in fills.into_iter().enumerate() {
                linies.extend(ls);
                if que == "matricula" {
                    continue;
                }
                let mut parts = vec![];
                let mut pct = 0.0;
                if pct_soci > 0.0 && (pagador_soci || self.es_soci_actiu(persona)?) {
                    pct += pct_soci;
                    parts.push(self.tf("desc.soci", &[&fmt_pct(pct_soci)]));
                }
                if pct_germans > 0.0 && i > 0 {
                    pct += pct_germans;
                    parts.push(self.tf("desc.germans", &[&fmt_pct(pct_germans)]));
                }
                if desc > 0.0 {
                    pct += desc;
                    parts.push(self.tf("desc.alumne", &[&fmt_pct(desc)]));
                }
                let pct = pct.min(100.0);
                if pct > 0.0 {
                    linies.push(Linia {
                        concepte: format!("{} — {nom}", self.tf("desc.linia", &[&parts.join(", ")])),
                        import: -round2(subtotal * pct / 100.0),
                        alumne_id: Some(al),
                    });
                }
            }
            let nom: String = self.conn.query_row(
                &format!("SELECT {NOM_PERSONA_SQL} FROM persones p WHERE p.id = ?"),
                [pagador],
                |r| r.get(0),
            )?;
            rebuts.push(RebutPrevist {
                persona_id: pagador,
                nom,
                concepte: if que == "matricula" {
                    self.tf("rebut.concepte_matricula", &[&nom_curs])
                } else {
                    self.tf("rebut.concepte_escola", &[&p.1])
                },
                tipus: if que == "matricula" { "matricula" } else { "classe" }.into(),
                periode: p.1.clone(),
                clau: format!("escola:{pagador}:{curs}:{}", p.0),
                linies,
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        rebuts.sort_by(|a, b| db::compara_alfa(&a.nom, &b.nom));
        Ok((rebuts, sense_tarifa, sense_pagador))
    }

    /// Total, forma de pagament (domiciliació si hi ha mandat actiu) i si ja s'havia fet
    /// Un rebut per inscripció amb import; els menors que són alumnes, a nom de qui paga les seues classes
    fn calcula_activitat(&self, activitat: i64) -> Result<(String, Vec<RebutPrevist>)> {
        let (nom, data): (String, String) = self
            .conn
            .query_row("SELECT nom, data FROM activitats WHERE id = ?", [activitat], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        type Ins = (i64, i64, String, Option<String>, Option<String>, Option<i64>, Option<i64>, i64, f64);
        let mut st = self.conn.prepare(
            "SELECT i.id, i.persona_id, p.nom, p.cognoms, p.data_naixement, al.id, al.pagador_id, i.places, i.import \
             FROM activitat_inscripcions i JOIN persones p ON p.id = i.persona_id LEFT JOIN alumnes al ON al.persona_id = p.id \
             WHERE i.activitat_id = ? AND COALESCE(i.import, 0) > 0 ORDER BY p.cognoms, p.nom",
        )?;
        let files: Vec<Ins> = st
            .query_map([activitat], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                ))
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut rebuts = vec![];
        for (id, persona, pnom, cognoms, naix, alumne, pag, places, import) in files {
            let mut pagador = persona;
            if let Some(al) = alumne {
                if !naix.as_deref().is_some_and(es_major_edat) {
                    pagador = self.pagador_alumne(al, pag, persona, naix.as_deref())?.unwrap_or(persona);
                }
            }
            let nom_pagador = if pagador == persona {
                crate::persones::nom_complet(&Some(pnom.clone()), &cognoms)
            } else {
                self.conn.query_row(
                    &format!("SELECT {NOM_PERSONA_SQL} FROM persones p WHERE p.id = ?"),
                    [pagador],
                    |r| r.get(0),
                )?
            };
            let natural = format!("{pnom} {}", cognoms.as_deref().unwrap_or("")).trim().to_string();
            let extra = if places > 1 {
                format!(" ({})", self.tf("act.n_places", &[&places.to_string()]))
            } else {
                String::new()
            };
            rebuts.push(RebutPrevist {
                persona_id: pagador,
                nom: nom_pagador,
                concepte: self.tf("rebut.concepte_activitat", &[&nom]),
                tipus: "activitat".into(),
                periode: data_llegible_zero(&data),
                clau: format!("activitat:{activitat}:{id}"),
                linies: vec![Linia {
                    concepte: format!("{nom} — {natural}{extra}"),
                    import: round2(import),
                    alumne_id: None,
                }],
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        Ok((nom, rebuts))
    }

    /// La quota anual de cada entitat federada d'alta, a nom de qui la representa
    fn calcula_federades(&self, any: i32) -> Result<(Vec<RebutPrevist>, Vec<String>)> {
        let exercici = self.nom_exercici(any);
        let concepte = self.tf("rebut.concepte_federada", &[&exercici]);
        type Fed = (i64, String, Option<String>, Option<i64>, f64, Option<String>);
        let mut st = self.conn.prepare(&format!(
            "SELECT e.id, e.nom, e.numero, e.persona_id, e.quota, {NOM_PERSONA_SQL} FROM entitats_federades e LEFT JOIN persones p ON p.id = e.persona_id \
             WHERE e.estat = 'actiu' AND COALESCE(e.quota, 0) > 0 ORDER BY e.nom COLLATE ALFA"
        ))?;
        let files: Vec<Fed> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let (mut rebuts, mut sense) = (vec![], vec![]);
        for (id, nom, numero, persona, quota, rep) in files {
            let Some(persona) = persona else {
                sense.push(nom);
                continue;
            };
            let num = numero
                .filter(|n| !n.is_empty())
                .map(|n| format!(" ({})", self.tf("rebut.num_federada", &[&n])))
                .unwrap_or_default();
            rebuts.push(RebutPrevist {
                persona_id: persona,
                nom: format!("{nom} · {}", rep.unwrap_or_default()),
                concepte: concepte.clone(),
                tipus: "quota_entitat".into(),
                periode: exercici.clone(),
                clau: format!("entitat:{id}:{any}"),
                linies: vec![Linia {
                    concepte: format!("{concepte} — {nom}{num}"),
                    import: round2(quota),
                    alumne_id: None,
                }],
                total: 0.0,
                mandat_id: None,
                forma: String::new(),
                existeix: None,
            });
        }
        Ok((rebuts, sense))
    }

    fn completa_rebuts(&self, mut rebuts: Vec<RebutPrevist>) -> Result<Vec<RebutPrevist>> {
        for r in rebuts.iter_mut() {
            r.total = round2(r.linies.iter().map(|l| l.import).sum());
            r.mandat_id = self.mandat_actiu(r.persona_id)?;
            r.forma = if r.mandat_id.is_some() { "domiciliacio" } else { "efectiu" }.into();
            r.existeix = self
                .conn
                .query_row("SELECT numero FROM rebuts WHERE clau = ?", [&r.clau], |x| x.get(0))
                .optional()?;
        }
        Ok(rebuts)
    }

    fn mandat_actiu(&self, persona: i64) -> Result<Option<i64>> {
        Ok(self
            .conn
            .query_row(
                "SELECT id FROM mandats WHERE persona_id = ? AND estat = 'actiu' ORDER BY data_signatura DESC LIMIT 1",
                [persona],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Fa els rebuts que encara no existeixen. Torna (quants, import, títol)
    pub fn genera_rebuts(&mut self, d: &DemandaRebuts, data: &str) -> Result<(usize, f64, String)> {
        let data = if data_valida(data) { data.to_string() } else { avui() };
        let p = self.previsualitza_rebuts(d)?;
        let tx = self.conn.unchecked_transaction()?;
        let any = &data[..4];
        let mut seguent = self.ultim_numero_rebut(any)? + 1;
        let (mut n, mut total) = (0, 0.0);
        for r in &p.rebuts {
            if r.existeix.is_some() || r.total <= 0.0 {
                continue;
            }
            tx.execute(
                "INSERT INTO rebuts(numero, persona_id, concepte, tipus, periode, data_emissio, import, forma_pagament, estat, mandat_id, clau) \
                 VALUES(?,?,?,?,?,?,?,?,'per_cobrar',?,?)",
                params![format!("{any}/{seguent:04}"), r.persona_id, r.concepte, r.tipus, r.periode, data, r.total, r.forma, r.mandat_id, r.clau],
            )?;
            seguent += 1;
            let id = tx.last_insert_rowid();
            for (i, l) in r.linies.iter().enumerate() {
                tx.execute(
                    "INSERT INTO rebut_linies(rebut_id, concepte, import, alumne_id, ordre) VALUES(?,?,?,?,?)",
                    params![id, l.concepte, l.import, l.alumne_id, i as i64 + 1],
                )?;
            }
            n += 1;
            total += r.total;
        }
        if let (Some(a), "activitat") = (d.activitat, d.tipus.as_str()) {
            // Cada inscripció apunta al seu rebut
            tx.execute(
                "UPDATE activitat_inscripcions SET rebut_id = (SELECT r.id FROM rebuts r \
                 WHERE r.clau = 'activitat:' || activitat_inscripcions.activitat_id || ':' || activitat_inscripcions.id) \
                 WHERE activitat_id = ? AND rebut_id IS NULL",
                [a],
            )?;
        }
        tx.commit()?;
        self.audita(
            "genera_rebuts",
            Some("rebuts"),
            None,
            Some(&format!("{} {}: {n}", d.tipus, p.titol)),
        )?;
        Ok((n, round2(total), p.titol))
    }

    fn ultim_numero_rebut(&self, any: &str) -> Result<i64> {
        Ok(self.conn.query_row(
            "SELECT COALESCE(MAX(CAST(substr(numero, 6) AS INTEGER)), 0) FROM rebuts WHERE numero LIKE ?",
            [format!("{any}/%")],
            |r| r.get(0),
        )?)
    }

    /// Número correlatiu de rebut per any: «2026/0001»
    pub(crate) fn numero_rebut_nou(&self, data: Option<&str>) -> Result<String> {
        let hui = avui();
        let any = &data.filter(|d| d.len() >= 4).unwrap_or(&hui)[..4];
        Ok(format!("{any}/{:04}", self.ultim_numero_rebut(any)? + 1))
    }

    /// Si el rebut té línies, l'import és la suma
    pub(crate) fn recalcula_rebut(&self, id: i64) -> Result<()> {
        self.conn.execute(
            "UPDATE rebuts SET import = ROUND((SELECT SUM(import) FROM rebut_linies WHERE rebut_id = ?1), 2) \
             WHERE id = ?1 AND EXISTS (SELECT 1 FROM rebut_linies WHERE rebut_id = ?1)",
            [id],
        )?;
        Ok(())
    }

    /// Pagat, anul·lat, retornat o desfer el pagament (com accio_rebut de PHP)
    pub fn accio_rebut(&mut self, id: i64, accio: &str, forma: Option<&str>, data: Option<&str>) -> Result<String> {
        self.requereix("economia.edit")?;
        let remesa: Option<Option<i64>> = self
            .conn
            .query_row("SELECT remesa_id FROM rebuts WHERE id = ?", [id], |r| r.get(0))
            .optional()?;
        let Some(remesa) = remesa else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        let missatge = match accio {
            "pagat" => {
                let forma = forma.filter(|f| FORMES.contains(f)).unwrap_or("efectiu");
                let data = data.filter(|d| data_valida(d)).map(str::to_string).unwrap_or_else(avui);
                self.conn.execute(
                    "UPDATE rebuts SET estat = 'pagat', forma_pagament = ?, data_pagament = ? WHERE id = ?",
                    params![forma, data, id],
                )?;
                self.t("rebut.fet_pagat")
            }
            "anulla" => {
                self.conn.execute(
                    "UPDATE rebuts SET estat = 'anullat' WHERE id = ? AND estat IN ('per_cobrar', 'retornat')",
                    [id],
                )?;
                self.t("rebut.fet_anullat")
            }
            "retornat" => {
                let referencia: String = match remesa {
                    Some(r) => self
                        .conn
                        .query_row("SELECT referencia FROM remeses WHERE id = ?", [r], |x| x.get(0))
                        .optional()?
                        .unwrap_or_default(),
                    None => String::new(),
                };
                let nota = self.tf("rebut.nota_retornat", &[&data_llegible(&avui()), &referencia]);
                self.conn.execute(
                    "UPDATE rebuts SET estat = 'retornat', data_pagament = NULL, observacions = trim(COALESCE(observacions, '') || char(10) || ?) WHERE id = ?",
                    params![nota, id],
                )?;
                self.t("rebut.fet_retornat")
            }
            "desfes" => {
                self.conn
                    .execute("UPDATE rebuts SET estat = 'per_cobrar', data_pagament = NULL WHERE id = ?", [id])?;
                self.t("desat")
            }
            _ => return Err(Error::NoTrobat(self.t("err.no_trobat"))),
        };
        self.audita(&format!("rebut_{accio}"), Some("rebuts"), Some(id), None)?;
        Ok(missatge)
    }
}

/// «07/03/2026», com data_llegible de PHP
pub fn data_llegible_zero(d: &str) -> String {
    match NaiveDate::parse_from_str(d.get(..10).unwrap_or(d), "%Y-%m-%d") {
        Ok(x) => x.format("%d/%m/%Y").to_string(),
        Err(_) => d.to_string(),
    }
}

/// «7/3/2026»
pub fn data_llegible(d: &str) -> String {
    match NaiveDate::parse_from_str(d.get(..10).unwrap_or(d), "%Y-%m-%d") {
        Ok(x) => format!("{}/{}/{}", x.day(), x.month(), x.year()),
        Err(_) => d.to_string(),
    }
}

/* ---------------- Remeses ---------------- */

#[derive(Debug, Clone, Serialize)]
pub struct Creditor {
    pub nom: String,
    pub nif: String,
    pub iban: String,
    pub bic: String,
    pub id: String,
    pub format: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebutRemesa {
    pub id: i64,
    pub numero: String,
    pub persona_id: i64,
    pub pagador: String,
    pub concepte: String,
    pub import: f64,
    pub estat: String,
    pub remesa_id: Option<i64>,
    pub mandat_id: Option<i64>,
    pub iban: String,
    pub referencia_mandat: String,
    /// Primer cobrament amb esta domiciliació (FRST)
    pub primer: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct RemesaFila {
    pub id: i64,
    pub referencia: String,
    pub data_cobrament: String,
    pub estat: String,
    pub rebuts: i64,
    pub total: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EstatRemeses {
    pub creditor: bool,
    pub fetes: Vec<RemesaFila>,
    pub pendents: Vec<RebutRemesa>,
    pub sense_mandat: Vec<RebutRemesa>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetallRemesa {
    pub remesa: RemesaFila,
    pub observacions: Option<String>,
    pub rebuts: Vec<RebutRemesa>,
}

impl Compas {
    /// Dades del creditor (l'entitat) per a les remeses; None si en falta alguna
    pub fn creditor_sepa(&self) -> Option<Creditor> {
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.trim().is_empty());
        let nif = cfg("sepa_nif").or_else(|| cfg("societat_cif"))?;
        let nom = cfg("sepa_nom").or_else(|| cfg("societat_nom"))?;
        let iban = iban_net(&cfg("sepa_iban").unwrap_or_default());
        if !iban_valid(&iban) {
            return None;
        }
        let format = cfg("sepa_format")
            .filter(|f| FORMATS_SEPA.contains(&f.as_str()))
            .unwrap_or_else(|| FORMATS_SEPA[0].into());
        Some(Creditor {
            id: identificador_creditor(&nif, &cfg("sepa_sufix").unwrap_or_else(|| "000".into())),
            bic: cfg("sepa_bic").unwrap_or_default().trim().to_uppercase(),
            nom,
            nif,
            iban,
            format,
        })
    }

    fn rebuts_remesa(&self, on: &str, p: impl rusqlite::Params) -> Result<Vec<RebutRemesa>> {
        let mut st = self.conn.prepare(&format!(
            "SELECT r.id, r.numero, r.persona_id, {NOM_PERSONA_SQL}, r.concepte, r.import, r.estat, r.remesa_id, \
             COALESCE((SELECT m.id FROM mandats m WHERE m.id = r.mandat_id AND m.estat = 'actiu'), \
                      (SELECT m.id FROM mandats m WHERE m.persona_id = r.persona_id AND m.estat = 'actiu' ORDER BY m.data_signatura DESC LIMIT 1)) \
             FROM rebuts r JOIN persones p ON p.id = r.persona_id WHERE {on} ORDER BY r.data_emissio, r.numero"
        ))?;
        let mut v: Vec<RebutRemesa> = st
            .query_map(p, |r| {
                Ok(RebutRemesa {
                    id: r.get(0)?,
                    numero: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    persona_id: r.get(2)?,
                    pagador: r.get(3)?,
                    concepte: r.get(4)?,
                    import: r.get(5)?,
                    estat: r.get(6)?,
                    remesa_id: r.get(7)?,
                    mandat_id: r.get(8)?,
                    iban: String::new(),
                    referencia_mandat: String::new(),
                    primer: false,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        for r in v.iter_mut() {
            if let Some(m) = r.mandat_id {
                let (iban, refe, ultim): (String, Option<String>, Option<String>) =
                    self.conn
                        .query_row("SELECT iban, referencia, ultim_us FROM mandats WHERE id = ?", [m], |x| {
                            Ok((x.get(0)?, x.get(1)?, x.get(2)?))
                        })?;
                r.iban = iban_amagat(&iban);
                r.referencia_mandat = refe.unwrap_or_default();
                r.primer = ultim.is_none_or(|u| u.is_empty());
            }
        }
        Ok(v)
    }

    pub fn remeses(&self) -> Result<EstatRemeses> {
        self.requereix("economia.view")?;
        let tots = self.rebuts_remesa(
            "r.forma_pagament = 'domiciliacio' AND (r.estat = 'retornat' OR (r.estat = 'per_cobrar' AND r.remesa_id IS NULL))",
            [],
        )?;
        let (pendents, sense_mandat) = tots.into_iter().partition(|r| r.mandat_id.is_some());
        let mut st = self.conn.prepare(
            "SELECT re.id, re.referencia, re.data_cobrament, re.estat, COUNT(r.id), COALESCE(SUM(r.import), 0) FROM remeses re \
             LEFT JOIN rebuts r ON r.remesa_id = re.id AND r.estat <> 'anullat' GROUP BY re.id ORDER BY re.id DESC LIMIT 30",
        )?;
        let fetes = st.query_map([], remesa_fila)?.collect::<std::result::Result<_, _>>()?;
        Ok(EstatRemeses {
            creditor: self.creditor_sepa().is_some(),
            fetes,
            pendents,
            sense_mandat,
        })
    }

    /// Prepara una remesa amb els rebuts triats (els que encara es poden posar en una remesa)
    pub fn crea_remesa(&mut self, rebuts: &[i64], data_cobrament: &str, observacions: Option<&str>) -> Result<(i64, String)> {
        self.requereix("economia.edit")?;
        if self.creditor_sepa().is_none() {
            return Err(Error::validacio(None, self.t("remesa.err_creditor")));
        }
        if !data_valida(data_cobrament) || data_cobrament <= avui().as_str() {
            return Err(Error::validacio(Some("data_cobrament"), self.t("remesa.err_data")));
        }
        let tx = self.conn.unchecked_transaction()?;
        let pendents: Vec<RebutRemesa> = self
            .rebuts_remesa(
                "r.forma_pagament = 'domiciliacio' AND (r.estat = 'retornat' OR (r.estat = 'per_cobrar' AND r.remesa_id IS NULL))",
                [],
            )?
            .into_iter()
            .filter(|r| r.mandat_id.is_some() && rebuts.contains(&r.id))
            .collect();
        if pendents.is_empty() {
            return Err(Error::validacio(None, self.t("remesa.err_buida")));
        }
        let tmp = format!("tmp-{}", rand::random::<u64>());
        tx.execute(
            "INSERT INTO remeses(referencia, data_cobrament, observacions) VALUES(?, ?, ?)",
            params![tmp, data_cobrament, observacions.map(str::trim).filter(|o| !o.is_empty())],
        )?;
        let id = tx.last_insert_rowid();
        let referencia = format!("REM-{}-{id:03}", chrono::Local::now().format("%Y%m%d"));
        tx.execute("UPDATE remeses SET referencia = ? WHERE id = ?", params![referencia, id])?;
        for r in &pendents {
            tx.execute(
                "UPDATE rebuts SET remesa_id = ?, mandat_id = ? WHERE id = ?",
                params![id, r.mandat_id, r.id],
            )?;
        }
        tx.commit()?;
        self.audita("crea_remesa", Some("remeses"), Some(id), Some(&pendents.len().to_string()))?;
        Ok((id, self.tf("remesa.creada", &[&pendents.len().to_string()])))
    }

    pub fn remesa(&self, id: i64) -> Result<DetallRemesa> {
        self.requereix("economia.view")?;
        let r = self
            .conn
            .query_row(
                "SELECT re.id, re.referencia, re.data_cobrament, re.estat, \
                 (SELECT COUNT(*) FROM rebuts r WHERE r.remesa_id = re.id AND r.estat <> 'anullat'), \
                 (SELECT COALESCE(SUM(import), 0) FROM rebuts r WHERE r.remesa_id = re.id AND r.estat <> 'anullat') FROM remeses re WHERE re.id = ?",
                [id],
                remesa_fila,
            )
            .optional()?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        let observacions = self
            .conn
            .query_row("SELECT observacions FROM remeses WHERE id = ?", [id], |x| x.get(0))?;
        // En la remesa, el mandat és el que s'hi va posar
        let mut rebuts = self.rebuts_remesa("r.remesa_id = ? AND r.estat <> 'anullat'", [id])?;
        for rb in rebuts.iter_mut() {
            let m: Option<MandatRemesa> = self
                .conn
                .query_row(
                    "SELECT m.id, m.iban, m.referencia, m.ultim_us FROM rebuts r JOIN mandats m ON m.id = r.mandat_id WHERE r.id = ?",
                    [rb.id],
                    |x| Ok((x.get(0)?, x.get(1)?, x.get(2)?, x.get(3)?)),
                )
                .optional()?;
            if let Some((mid, iban, refe, ultim)) = m {
                rb.mandat_id = mid;
                rb.iban = iban_amagat(&iban);
                rb.referencia_mandat = refe.unwrap_or_default();
                rb.primer = ultim.is_none_or(|u| u.is_empty());
            }
        }
        Ok(DetallRemesa {
            remesa: r,
            observacions,
            rebuts,
        })
    }

    /// cobrada, desfes (esborra la remesa) o treu (un rebut)
    pub fn accio_remesa(&mut self, id: i64, accio: &str, rebut: Option<i64>) -> Result<String> {
        self.requereix("economia.edit")?;
        let re = self.remesa(id)?.remesa;
        if re.estat != "preparada" {
            return Err(Error::validacio(None, self.t("err.no_trobat")));
        }
        let tx = self.conn.unchecked_transaction()?;
        let m = match accio {
            "cobrada" => {
                tx.execute(
                    "UPDATE rebuts SET estat = 'pagat', data_pagament = ? WHERE remesa_id = ? AND estat IN ('per_cobrar', 'retornat')",
                    params![re.data_cobrament, id],
                )?;
                tx.execute(
                    "UPDATE mandats SET ultim_us = ? WHERE id IN (SELECT mandat_id FROM rebuts WHERE remesa_id = ?)",
                    params![re.data_cobrament, id],
                )?;
                tx.execute("UPDATE remeses SET estat = 'cobrada' WHERE id = ?", [id])?;
                self.t("remesa.fet_cobrada")
            }
            "desfes" => {
                tx.execute("UPDATE rebuts SET remesa_id = NULL WHERE remesa_id = ?", [id])?;
                tx.execute("DELETE FROM remeses WHERE id = ?", [id])?;
                self.t("remesa.fet_desfeta")
            }
            "treu" => {
                tx.execute(
                    "UPDATE rebuts SET remesa_id = NULL WHERE id = ? AND remesa_id = ?",
                    params![rebut, id],
                )?;
                self.t("desat")
            }
            _ => return Err(Error::NoTrobat(self.t("err.no_trobat"))),
        };
        tx.commit()?;
        let nom_accio = if accio == "desfes" {
            "desfes_remesa".to_string()
        } else {
            format!("remesa_{accio}")
        };
        self.audita(&nom_accio, Some("remeses"), Some(id), None)?;
        Ok(m)
    }

    /// El fitxer XML de la remesa (pain.008, esquema CORE) i el nom que ha de tindre
    pub fn xml_remesa(&self, id: i64) -> Result<(String, String)> {
        self.requereix("economia.view")?;
        let creditor = self
            .creditor_sepa()
            .ok_or_else(|| Error::validacio(None, self.t("remesa.err_creditor")))?;
        let (referencia, data): (String, String) =
            self.conn
                .query_row("SELECT referencia, data_cobrament FROM remeses WHERE id = ?", [id], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
        let mut st = self.conn.prepare(&format!(
            "SELECT r.id, r.numero, r.concepte, r.import, {NOM_PERSONA_SQL}, m.referencia, m.data_signatura, m.bic, m.titular, m.iban, m.ultim_us \
             FROM rebuts r JOIN persones p ON p.id = r.persona_id LEFT JOIN mandats m ON m.id = r.mandat_id \
             WHERE r.remesa_id = ? AND r.estat <> 'anullat' ORDER BY r.numero"
        ))?;
        let cobraments: Vec<Cobrament> = st
            .query_map([id], |r| {
                Ok(Cobrament {
                    id: r.get(0)?,
                    numero: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    concepte: r.get(2)?,
                    import: r.get(3)?,
                    deutor: r.get(4)?,
                    mandat: r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    signatura: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
                    bic: r.get::<_, Option<String>>(7)?.unwrap_or_default(),
                    titular: r.get::<_, Option<String>>(8)?.filter(|t| !t.is_empty()),
                    iban: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
                    primer: r.get::<_, Option<String>>(10)?.is_none_or(|u| u.is_empty()),
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let ara = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
        let xml = xml_remesa(&referencia, &data, &cobraments, &creditor, &ara);
        self.audita("descarrega_remesa", Some("remeses"), Some(id), None)?;
        Ok((format!("{referencia}.xml"), xml))
    }
}

type MandatRemesa = (Option<i64>, String, Option<String>, Option<String>);

fn remesa_fila(r: &rusqlite::Row) -> rusqlite::Result<RemesaFila> {
    Ok(RemesaFila {
        id: r.get(0)?,
        referencia: r.get(1)?,
        data_cobrament: r.get(2)?,
        estat: r.get(3)?,
        rebuts: r.get(4)?,
        total: round2(r.get(5)?),
    })
}

pub struct Cobrament {
    pub id: i64,
    pub numero: String,
    pub concepte: String,
    pub import: f64,
    pub deutor: String,
    pub mandat: String,
    pub signatura: String,
    pub bic: String,
    pub titular: Option<String>,
    pub iban: String,
    pub primer: bool,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Un element XML amb fills, sagnat com el DOMDocument de PHP
struct Xml {
    o: String,
    nivell: usize,
}

impl Xml {
    fn obri(&mut self, nom: &str, atributs: &str) {
        self.o += &format!("{}<{nom}{atributs}>\n", "  ".repeat(self.nivell));
        self.nivell += 1;
    }
    fn tanca(&mut self, nom: &str) {
        self.nivell -= 1;
        self.o += &format!("{}</{nom}>\n", "  ".repeat(self.nivell));
    }
    fn valor(&mut self, nom: &str, v: &str) {
        self.o += &format!("{}<{nom}>{}</{nom}>\n", "  ".repeat(self.nivell), esc(v));
    }
    /// Un camí d'elements on només l'últim té valor: «CdtrAcct/Id/IBAN»
    fn cami(&mut self, cami: &str, v: &str) {
        let parts: Vec<&str> = cami.split('/').collect();
        for p in &parts[..parts.len() - 1] {
            self.obri(p, "");
        }
        self.valor(parts[parts.len() - 1], v);
        for p in parts[..parts.len() - 1].iter().rev() {
            self.tanca(p);
        }
    }
    fn agent(&mut self, nom: &str, bic: &str, v08: bool) {
        self.obri(nom, "");
        self.obri("FinInstnId", "");
        if !bic.is_empty() && bic_valid(bic) {
            self.valor(if v08 { "BICFI" } else { "BIC" }, &bic.to_uppercase());
        } else {
            self.cami("Othr/Id", "NOTPROVIDED");
        }
        self.tanca("FinInstnId");
        self.tanca(nom);
    }
}

/// XML de la remesa (adeutes directes SEPA, esquema CORE), com xml_remesa de PHP
pub fn xml_remesa(referencia: &str, data_cobrament: &str, cobraments: &[Cobrament], c: &Creditor, ara: &str) -> String {
    let v08 = c.format == "pain.008.001.08";
    let import = |x: f64| format!("{:.2}", round2(x));
    let mut x = Xml {
        o: "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".into(),
        nivell: 0,
    };
    x.obri("Document", &format!(" xmlns=\"urn:iso:std:iso:20022:tech:xsd:{}\"", c.format));
    x.obri("CstmrDrctDbtInitn", "");
    let total: f64 = cobraments.iter().map(|c| round2(c.import)).sum();
    x.obri("GrpHdr", "");
    x.valor("MsgId", &id_sepa(referencia, 35));
    x.valor("CreDtTm", ara);
    x.valor("NbOfTxs", &cobraments.len().to_string());
    x.valor("CtrlSum", &import(total));
    x.obri("InitgPty", "");
    x.valor("Nm", &text_sepa(&c.nom, 70));
    x.cami("Id/OrgId/Othr/Id", &c.id);
    x.tanca("InitgPty");
    x.tanca("GrpHdr");
    // Un bloc per tipus de seqüència: primer cobrament amb el mandat (FRST) o recurrent (RCUR), en l'ordre en què apareixen
    let mut blocs: Vec<(&str, Vec<&Cobrament>)> = vec![];
    for cb in cobraments {
        let seq = if cb.primer { "FRST" } else { "RCUR" };
        match blocs.iter_mut().find(|(s, _)| *s == seq) {
            Some((_, v)) => v.push(cb),
            None => blocs.push((seq, vec![cb])),
        }
    }
    for (seq, llista) in blocs {
        x.obri("PmtInf", "");
        x.valor("PmtInfId", &id_sepa(&format!("{referencia}-{seq}"), 35));
        x.valor("PmtMtd", "DD");
        x.valor("BtchBookg", "true");
        x.valor("NbOfTxs", &llista.len().to_string());
        x.valor("CtrlSum", &import(llista.iter().map(|c| round2(c.import)).sum()));
        x.obri("PmtTpInf", "");
        x.cami("SvcLvl/Cd", "SEPA");
        x.cami("LclInstrm/Cd", "CORE");
        x.valor("SeqTp", seq);
        x.tanca("PmtTpInf");
        x.valor("ReqdColltnDt", data_cobrament);
        x.cami("Cdtr/Nm", &text_sepa(&c.nom, 70));
        x.cami("CdtrAcct/Id/IBAN", &c.iban);
        x.agent("CdtrAgt", &c.bic, v08);
        x.valor("ChrgBr", "SLEV");
        x.obri("CdtrSchmeId", "");
        x.obri("Id", "");
        x.obri("PrvtId", "");
        x.obri("Othr", "");
        x.valor("Id", &c.id);
        x.cami("SchmeNm/Prtry", "SEPA");
        x.tanca("Othr");
        x.tanca("PrvtId");
        x.tanca("Id");
        x.tanca("CdtrSchmeId");
        for cb in llista {
            x.obri("DrctDbtTxInf", "");
            x.cami(
                "PmtId/EndToEndId",
                &id_sepa(&format!("R{}-{}", cb.id, cb.numero.replace('/', "-")), 35),
            );
            x.o += &format!("{}<InstdAmt Ccy=\"EUR\">{}</InstdAmt>\n", "  ".repeat(x.nivell), import(cb.import));
            x.obri("DrctDbtTx", "");
            x.obri("MndtRltdInf", "");
            x.valor("MndtId", &id_sepa(&cb.mandat, 35));
            x.valor("DtOfSgntr", &cb.signatura);
            x.tanca("MndtRltdInf");
            x.tanca("DrctDbtTx");
            x.agent("DbtrAgt", &cb.bic, v08);
            x.cami("Dbtr/Nm", &text_sepa(cb.titular.as_deref().unwrap_or(&cb.deutor), 70));
            x.cami("DbtrAcct/Id/IBAN", &iban_net(&cb.iban));
            x.cami("RmtInf/Ustrd", &text_sepa(&format!("{} {}", cb.numero, cb.concepte), 140));
            x.tanca("DrctDbtTxInf");
        }
        x.tanca("PmtInf");
    }
    x.tanca("CstmrDrctDbtInitn");
    x.tanca("Document");
    x.o
}

/* ---------------- Documents per a imprimir ---------------- */

#[derive(Debug, Clone, Serialize)]
pub struct RebutDoc {
    pub id: i64,
    pub numero: String,
    pub data_emissio: String,
    pub pagador: String,
    pub document: Option<String>,
    pub concepte: String,
    pub linies: Vec<Linia>,
    pub import: f64,
    pub estat: String,
    pub forma_pagament: String,
    pub data_pagament: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Capcalera {
    pub entitat: String,
    pub dades: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RebutsDoc {
    pub capcalera: Capcalera,
    pub peu: Option<String>,
    pub rebuts: Vec<RebutDoc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MandatDoc {
    pub capcalera: Capcalera,
    pub referencia: String,
    pub creditor_nom: String,
    pub creditor_id: Option<String>,
    pub creditor_adreca: String,
    pub titular: String,
    pub document: Option<String>,
    pub adreca: Option<String>,
    pub iban: String,
    pub bic: Option<String>,
    pub data_signatura: String,
    pub poblacio: String,
}

impl Compas {
    pub fn capcalera(&self) -> Capcalera {
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.is_empty());
        Capcalera {
            entitat: cfg("societat_nom").unwrap_or_else(|| "Compàs".into()),
            dades: ["societat_adreca", "societat_telefon", "societat_email", "societat_web"]
                .iter()
                .filter_map(|k| cfg(k))
                .collect(),
        }
    }

    /// Un rebut, o tots els que es cobren en mà (efectiu o transferència), si es vol d'un període
    pub fn rebuts_doc(&mut self, id: Option<i64>, periode: Option<&str>) -> Result<RebutsDoc> {
        self.requereix("economia.view")?;
        let (on, vals): (String, Vec<rusqlite::types::Value>) = match (id, periode.filter(|p| !p.is_empty())) {
            (Some(id), _) => ("r.id = ?".into(), vec![id.into()]),
            (None, Some(p)) => (
                "r.estat IN ('per_cobrar', 'retornat') AND r.forma_pagament <> 'domiciliacio' AND r.periode = ?".into(),
                vec![p.to_string().into()],
            ),
            (None, None) => (
                "r.estat IN ('per_cobrar', 'retornat') AND r.forma_pagament <> 'domiciliacio'".into(),
                vec![],
            ),
        };
        let mut st = self.conn.prepare(&format!(
            "SELECT r.id, r.numero, r.data_emissio, trim(p.nom || ' ' || COALESCE(p.cognoms, '')), p.document, r.concepte, r.import, r.estat, \
             r.forma_pagament, r.data_pagament FROM rebuts r JOIN persones p ON p.id = r.persona_id WHERE {on} ORDER BY r.numero"
        ))?;
        let mut rebuts: Vec<RebutDoc> = st
            .query_map(params_from_iter(vals.iter()), |r| {
                Ok(RebutDoc {
                    id: r.get(0)?,
                    numero: r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    data_emissio: r.get(2)?,
                    pagador: r.get(3)?,
                    document: r.get::<_, Option<String>>(4)?.filter(|d| !d.is_empty()),
                    concepte: r.get(5)?,
                    linies: vec![],
                    import: r.get(6)?,
                    estat: r.get(7)?,
                    forma_pagament: r.get(8)?,
                    data_pagament: r.get(9)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        drop(st);
        let mut st = self
            .conn
            .prepare("SELECT concepte, import, alumne_id FROM rebut_linies WHERE rebut_id = ? ORDER BY ordre, id")?;
        for r in rebuts.iter_mut() {
            r.linies = st
                .query_map([r.id], |x| {
                    Ok(Linia {
                        concepte: x.get(0)?,
                        import: x.get(1)?,
                        alumne_id: x.get(2)?,
                    })
                })?
                .collect::<std::result::Result<_, _>>()?;
        }
        drop(st);
        self.audita("imprimeix_rebuts", Some("rebuts"), None, Some(&rebuts.len().to_string()))?;
        Ok(RebutsDoc {
            capcalera: self.capcalera(),
            peu: self.config("rebut_peu")?.filter(|p| !p.is_empty()),
            rebuts,
        })
    }

    pub fn mandat_doc(&self, id: i64) -> Result<MandatDoc> {
        self.requereix("economia.view")?;
        type M = (Option<String>, Option<String>, String, Option<String>, String, i64);
        let m: Option<M> = self
            .conn
            .query_row(
                "SELECT referencia, titular, iban, bic, data_signatura, persona_id FROM mandats WHERE id = ?",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
            )
            .optional()?;
        let Some((referencia, titular, iban, bic, data, persona)) = m else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        type P = (
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
        );
        let p: P = self.conn.query_row(
            "SELECT trim(nom || ' ' || COALESCE(cognoms, '')), document, adreca, codi_postal, poblacio, provincia, NULL FROM persones WHERE id = ?",
            [persona],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
        )?;
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.is_empty());
        let nif = cfg("sepa_nif").or_else(|| cfg("societat_cif"));
        let titular = titular.filter(|t| !t.is_empty());
        let cp_pob = format!("{} {}", p.3.clone().unwrap_or_default(), p.4.clone().unwrap_or_default())
            .trim()
            .to_string();
        let adreca = [p.2.clone().unwrap_or_default(), cp_pob, p.5.clone().unwrap_or_default()]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .join(", ");
        Ok(MandatDoc {
            capcalera: self.capcalera(),
            referencia: referencia.unwrap_or_default(),
            creditor_nom: cfg("sepa_nom").or_else(|| cfg("societat_nom")).unwrap_or_default(),
            creditor_id: nif.map(|n| identificador_creditor(&n, &cfg("sepa_sufix").unwrap_or_else(|| "000".into()))),
            creditor_adreca: [cfg("societat_adreca"), cfg("societat_poblacio")]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(", "),
            document: if titular.is_some() { None } else { p.1.filter(|d| !d.is_empty()) },
            adreca: if titular.is_some() || adreca.is_empty() {
                None
            } else {
                Some(adreca)
            },
            titular: titular.unwrap_or(p.0),
            iban: iban_format(&iban),
            bic: bic.filter(|b| !b.is_empty()),
            data_signatura: data,
            poblacio: cfg("societat_poblacio").unwrap_or_default(),
        })
    }
}

/* ---------------- Configuració i resum ---------------- */

pub const CAMPS_CONFIG: [&str; 9] = [
    "sepa_nom",
    "sepa_nif",
    "sepa_iban",
    "sepa_bic",
    "sepa_sufix",
    "sepa_format",
    "descompte_soci",
    "descompte_germans",
    "rebut_peu",
];

#[derive(Debug, Clone, Serialize)]
pub struct ConfigEconomia {
    pub valors: BTreeMap<String, String>,
    pub id_creditor: Option<String>,
    pub creditor: bool,
    pub societat_nom: String,
    pub societat_cif: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct FilaPeriode {
    pub periode: String,
    pub rebuts: i64,
    pub emes: f64,
    pub cobrat: f64,
    pub pendent: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Deute {
    pub persona_id: i64,
    pub nom: String,
    pub rebuts: i64,
    pub import: f64,
    pub retornats: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumEconomia {
    pub per_cobrar: (i64, f64),
    pub cobrat: f64,
    pub any: i32,
    pub per_remesa: usize,
    pub retornats: i64,
    pub creditor: bool,
    pub te_tarifes: bool,
    pub periodes: Vec<FilaPeriode>,
    pub deutes: Vec<Deute>,
}

impl Compas {
    pub fn config_economia(&self) -> Result<ConfigEconomia> {
        self.requereix("economia.view")?;
        let mut valors = BTreeMap::new();
        for k in CAMPS_CONFIG {
            let v = self.config(k)?.unwrap_or_default();
            valors.insert(k.to_string(), if k == "sepa_iban" && !v.is_empty() { iban_format(&v) } else { v });
        }
        let cfg = |k: &str| self.config(k).ok().flatten().filter(|v| !v.is_empty());
        Ok(ConfigEconomia {
            id_creditor: cfg("sepa_nif")
                .or_else(|| cfg("societat_cif"))
                .map(|n| identificador_creditor(&n, &cfg("sepa_sufix").unwrap_or_else(|| "000".into()))),
            creditor: self.creditor_sepa().is_some(),
            societat_nom: cfg("societat_nom").unwrap_or_default(),
            societat_cif: cfg("societat_cif").unwrap_or_default(),
            valors,
        })
    }

    pub fn desa_config_economia(&mut self, entrada: &BTreeMap<String, String>) -> Result<()> {
        self.requereix("config.manage")?;
        let mut v: BTreeMap<&str, String> = BTreeMap::new();
        for k in CAMPS_CONFIG {
            v.insert(k, entrada.get(k).map(|x| x.trim().to_string()).unwrap_or_default());
        }
        let iban = iban_net(&v["sepa_iban"]);
        v.insert("sepa_iban", iban.clone());
        v.insert("sepa_bic", v["sepa_bic"].to_uppercase());
        for k in ["descompte_soci", "descompte_germans"] {
            if !v[k].is_empty() {
                let n: f64 = v[k]
                    .replace(',', ".")
                    .parse()
                    .map_err(|_| Error::validacio(Some(k), self.t("err.percentatge")))?;
                if !(0.0..=100.0).contains(&n) {
                    return Err(Error::validacio(Some(k), self.t("err.percentatge")));
                }
                v.insert(k, format!("{n}"));
            }
        }
        if !iban.is_empty() && !iban_valid(&iban) {
            return Err(Error::validacio(Some("sepa_iban"), self.t("err.iban")));
        }
        if !v["sepa_bic"].is_empty() && !bic_valid(&v["sepa_bic"]) {
            return Err(Error::validacio(Some("sepa_bic"), self.t("err.bic")));
        }
        if !v["sepa_format"].is_empty() && !FORMATS_SEPA.contains(&v["sepa_format"].as_str()) {
            v.insert("sepa_format", String::new());
        }
        let tx = self.conn.unchecked_transaction()?;
        for (k, x) in &v {
            db::desa_config(&tx, k, if x.is_empty() { None } else { Some(x) })?;
        }
        tx.commit()?;
        self.audita("config_economia", None, None, None)
    }

    pub fn resum_economia(&self) -> Result<ResumEconomia> {
        self.requereix("economia.view")?;
        let any = chrono::Local::now().year();
        let nr = |sql: &str| -> Result<(i64, f64)> { Ok(self.conn.query_row(sql, [], |r| Ok((r.get(0)?, round2(r.get(1)?))))?) };
        let per_cobrar = nr("SELECT COUNT(*), COALESCE(SUM(import), 0) FROM rebuts WHERE estat IN ('per_cobrar', 'retornat')")?;
        let cobrat: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(import), 0) FROM rebuts WHERE estat = 'pagat' AND substr(data_pagament, 1, 4) = ?",
            [any.to_string()],
            |r| r.get(0),
        )?;
        let retornats = nr("SELECT COUNT(*), COALESCE(SUM(import), 0) FROM rebuts WHERE estat = 'retornat'")?.0;
        let per_remesa = self.remeses()?.pendents.len();
        let mut st = self.conn.prepare(
            "SELECT periode, COUNT(*), SUM(CASE WHEN estat <> 'anullat' THEN import ELSE 0 END), SUM(CASE WHEN estat = 'pagat' THEN import ELSE 0 END), \
             SUM(CASE WHEN estat IN ('per_cobrar', 'retornat') THEN import ELSE 0 END), MAX(data_emissio) AS d \
             FROM rebuts WHERE periode IS NOT NULL GROUP BY periode ORDER BY d DESC LIMIT 12",
        )?;
        let periodes = st
            .query_map([], |r| {
                Ok(FilaPeriode {
                    periode: r.get(0)?,
                    rebuts: r.get(1)?,
                    emes: round2(r.get(2)?),
                    cobrat: round2(r.get(3)?),
                    pendent: round2(r.get(4)?),
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        let mut st = self.conn.prepare(&format!(
            "SELECT r.persona_id, {NOM_PERSONA_SQL}, COUNT(*), SUM(r.import) AS s, SUM(r.estat = 'retornat') FROM rebuts r JOIN persones p ON p.id = r.persona_id \
             WHERE r.estat IN ('per_cobrar', 'retornat') AND (r.forma_pagament <> 'domiciliacio' OR r.estat = 'retornat') \
             GROUP BY r.persona_id ORDER BY s DESC LIMIT 25"
        ))?;
        let deutes = st
            .query_map([], |r| {
                Ok(Deute {
                    persona_id: r.get(0)?,
                    nom: r.get(1)?,
                    rebuts: r.get(2)?,
                    import: round2(r.get(3)?),
                    retornats: r.get(4)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(ResumEconomia {
            per_cobrar,
            cobrat: round2(cobrat),
            any,
            per_remesa,
            retornats,
            creditor: self.creditor_sepa().is_some(),
            te_tarifes: self
                .conn
                .query_row("SELECT COUNT(*) FROM tarifes WHERE estat = 'actiu'", [], |r| r.get::<_, i64>(0))?
                > 0,
            periodes,
            deutes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iban_i_creditor() {
        assert!(iban_valid("ES91 2100 0418 4502 0005 1332"));
        assert!(!iban_valid("ES91 2100 0418 4502 0005 1333"));
        assert!(iban_valid("DE89370400440532013000"));
        assert_eq!(iban_entrada("2100 0418 4502 0005 1332"), "ES9121000418450200051332");
        assert_eq!(iban_format("ES9121000418450200051332"), "ES91 2100 0418 4502 0005 1332");
        assert_eq!(iban_amagat("ES9121000418450200051332"), "ES91 •••• 1332");
        assert!(bic_valid("caixesbbxxx") && bic_valid("CAIXESBB") && !bic_valid("CAIX"));
        // Exemple de l'AEB: NIF G12345678 → ES91000G12345678? calculat amb la mateixa regla que PHP
        let id = identificador_creditor("G12345678", "000");
        assert!(id.starts_with("ES") && id.ends_with("000G12345678") && id.len() == 16, "{id}");
        assert_eq!(
            text_sepa("Societat Musical «La Lira» d'Alcàsser · Ñ & ç", 70),
            "Societat Musical La Lira d'Alcasser . N + c"
        );
        assert_eq!(id_sepa("REM-20260101-001 ab", 35), "REM-20260101-001ab");
        assert_eq!(euros(1234.5), "1.234,50 €");
        assert_eq!(euros(-3.0), "-3,00 €");
        assert_eq!(euros(0.005), "0,01 €");
        assert_eq!(round2(-2.675), -2.68);
        assert_eq!(round2(1.005), 1.01);
        assert_eq!(fmt_pct(10.0), "10 %");
        assert_eq!(fmt_pct(12.5), "12,5 %");
    }
}
