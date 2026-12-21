// Documents per a imprimir (A4): certificats, actes, contractes, consentiments, el full d'alta, el registre RGPD,
// la relació de despeses d'una subvenció i la llista d'inscrits d'una activitat. Cada document es descriu amb
// blocs (títol, paràgrafs, taules, signatures…) i l'app els pinta tots igual, com els fulls de PHP.
// Copyright (C) 2026 José Vicente Sanjuan
// SPDX-License-Identifier: AGPL-3.0-or-later

use crate::economia::{data_llegible_zero as dl, euros, identificador_creditor, Capcalera};
use crate::entitats::Valors;
use crate::escola::es_major_edat;
use crate::{avui, Compas, Error, Result};
use chrono::{Datelike, Local, Months, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Un tros de paràgraf: text (en negreta o no) o, si falta, una línia per a omplir a mà
#[derive(Debug, Clone, Serialize)]
pub struct Tros {
    pub text: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub negreta: bool,
}

/// Una cel·la: text, «None» és una línia per a omplir a mà
#[derive(Debug, Clone, Serialize)]
pub struct Cela {
    pub text: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub th: bool,
    #[serde(skip_serializing_if = "is_1")]
    pub colspan: u8,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub negreta: bool,
}

fn is_1(n: &u8) -> bool {
    *n == 1
}

#[derive(Debug, Clone, Serialize)]
pub struct Signa {
    pub rol: Option<String>,
    pub nom: String,
    pub carrec: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Casella {
    pub text: String,
    pub detall: Option<String>,
    pub descripcio: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Bloc {
    Titol {
        text: String,
    },
    Subtitol {
        text: String,
    },
    Apartat {
        text: String,
    },
    /// estil: justificat, certifica, legal, lloc o buit
    P {
        trossos: Vec<Tros>,
        estil: &'static str,
    },
    Llista {
        ordenada: bool,
        items: Vec<String>,
    },
    Cita {
        text: String,
    },
    /// forma: paper (formulari amb capçalera a l'esquerra) o llistat (taula amb capçalera a dalt)
    Taula {
        forma: &'static str,
        cap: Vec<String>,
        num: Vec<usize>,
        files: Vec<Vec<Cela>>,
        destacats: Vec<usize>,
        peu: Vec<String>,
        buit: Option<String>,
    },
    Caselles {
        items: Vec<Casella>,
    },
    /// Requadre de l'IBAN amb caixetes per a escriure'l a mà
    Iban {
        titol: String,
        detall: String,
        titular: String,
        legal: String,
    },
    Signatures {
        signes: Vec<Signa>,
        lloc: Option<String>,
    },
    Requadre {
        titol: String,
        linies: Vec<String>,
    },
    Etiquetes {
        cols: u32,
        amplada: f64,
        alcada: f64,
        dalt: f64,
        esquerra: f64,
        vores: bool,
        caselles: Vec<Option<Vec<String>>>,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct Full {
    pub classe: &'static str,
    pub capcalera: bool,
    pub blocs: Vec<Bloc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Document {
    pub titol: String,
    pub resum: String,
    pub consell: String,
    pub capcalera: Capcalera,
    pub fulls: Vec<Full>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct DemandaDocument {
    pub doc: String,
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default)]
    pub tipus: Option<String>,
    #[serde(default)]
    pub grup: Option<i64>,
    #[serde(default)]
    pub persona: Option<i64>,
    #[serde(default)]
    pub pendents: bool,
    #[serde(default)]
    pub acord: Option<usize>,
}

/* ---------- Peces petites ---------- */

pub(crate) fn tx(t: impl Into<String>) -> Tros {
    Tros {
        text: Some(t.into()),
        negreta: false,
    }
}
pub(crate) fn negreta(t: impl Into<String>) -> Tros {
    Tros {
        text: Some(t.into()),
        negreta: true,
    }
}
pub(crate) fn linia() -> Tros {
    Tros {
        text: None,
        negreta: false,
    }
}
pub(crate) fn p(estil: &'static str, t: impl Into<String>) -> Bloc {
    Bloc::P {
        trossos: vec![tx(t)],
        estil,
    }
}
pub(crate) fn th(t: impl Into<String>) -> Cela {
    Cela {
        text: Some(t.into()),
        th: true,
        colspan: 1,
        negreta: false,
    }
}
pub(crate) fn td(t: impl Into<String>) -> Cela {
    Cela {
        text: Some(t.into()),
        th: false,
        colspan: 1,
        negreta: false,
    }
}
/// Una dada o una línia per a omplir si falta
pub(crate) fn tdo(t: Option<String>) -> Cela {
    Cela {
        text: t.filter(|x| !x.trim().is_empty()),
        th: false,
        colspan: 1,
        negreta: false,
    }
}
impl Cela {
    pub(crate) fn span(mut self, n: u8) -> Self {
        self.colspan = n;
        self
    }
    pub(crate) fn b(mut self) -> Self {
        self.negreta = true;
        self
    }
}
fn paper(files: Vec<Vec<Cela>>) -> Bloc {
    Bloc::Taula {
        forma: "paper",
        cap: vec![],
        num: vec![],
        files,
        destacats: vec![],
        peu: vec![],
        buit: None,
    }
}
fn llistat(cap: Vec<String>, num: Vec<usize>, files: Vec<Vec<String>>, peu: Vec<String>, buit: Option<String>) -> Bloc {
    Bloc::Taula {
        forma: "llistat",
        cap,
        num,
        files: files.into_iter().map(|f| f.into_iter().map(td).collect()).collect(),
        destacats: vec![],
        peu,
        buit,
    }
}

/// Accés còmode a les columnes d'una fila
pub(crate) trait Camps {
    fn s(&self, k: &str) -> Option<String>;
    fn i(&self, k: &str) -> Option<i64>;
    fn n(&self, k: &str) -> Option<f64>;
    fn txt(&self, k: &str) -> String {
        self.s(k).unwrap_or_default()
    }
}
impl Camps for Valors {
    fn s(&self, k: &str) -> Option<String> {
        match self.get(k) {
            Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
            Some(Value::Number(n)) => Some(n.to_string()),
            _ => None,
        }
    }
    fn i(&self, k: &str) -> Option<i64> {
        match self.get(k) {
            Some(Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
            Some(Value::String(s)) => s.trim().parse().ok(),
            _ => None,
        }
    }
    fn n(&self, k: &str) -> Option<f64> {
        match self.get(k) {
            Some(Value::Number(n)) => n.as_f64(),
            Some(Value::String(s)) => s.trim().replace(',', ".").parse().ok(),
            _ => None,
        }
    }
}

/// «Nom Cognoms»
pub(crate) fn nom_natural(f: &Valors) -> String {
    format!("{} {}", f.txt("nom"), f.txt("cognoms")).trim().to_string()
}
/// «Cognoms, Nom»
pub(crate) fn nom_llista(f: &Valors) -> String {
    match f.s("cognoms") {
        Some(c) => format!("{c}, {}", f.txt("nom")),
        None => f.txt("nom"),
    }
}
/// Text dins d'una frase, o «________» si falta
fn o_text(v: Option<String>) -> String {
    v.filter(|x| !x.is_empty()).unwrap_or_else(|| "________".into())
}
fn dlo(v: Option<String>) -> Option<String> {
    v.map(|d| dl(&d))
}
fn majuscula(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}
/// Major d'edat en una data
pub(crate) fn major_en(naixement: Option<&str>, data: &str) -> bool {
    match (
        naixement.and_then(|n| NaiveDate::parse_from_str(n, "%Y-%m-%d").ok()),
        NaiveDate::parse_from_str(data, "%Y-%m-%d").ok(),
    ) {
        (Some(n), Some(d)) => d.checked_sub_months(Months::new(12 * 18)).is_some_and(|l| n <= l),
        _ => false,
    }
}
/// Línies d'un camp de text (ordre del dia, acords), sense numeració inicial
pub fn linies_text(text: Option<&str>) -> Vec<String> {
    let re = regex::Regex::new(r"^\s*(\d+[\.\)\-]|[-•*])\s*").unwrap();
    text.unwrap_or("")
        .lines()
        .map(|l| re.replace(l, "").trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

pub(crate) const ORDRE_CARRECS_SQL: &str =
    "CASE t.carrec WHEN 'presidencia' THEN 1 WHEN 'vicepresidencia' THEN 2 WHEN 'secretaria' THEN 3 \
     WHEN 'tresoreria' THEN 4 WHEN 'vocal' THEN 5 ELSE 6 END";

impl Compas {
    pub(crate) fn cfg(&self, k: &str) -> Option<String> {
        self.config(k).ok().flatten().filter(|v| !v.trim().is_empty())
    }
    fn societat(&self) -> String {
        self.cfg("societat_nom").unwrap_or_else(|| "Compàs".into())
    }

    /// Capçalera dels documents: el nom i les dades de la societat (com capcalera_societat de PHP)
    pub fn capcalera_document(&self) -> Capcalera {
        let mut dades = vec![];
        if let Some(c) = self.cfg("societat_cif") {
            dades.push(format!("CIF {c}"));
        }
        for k in [
            "societat_adreca",
            "societat_poblacio",
            "societat_telefon",
            "societat_email",
            "societat_web",
        ] {
            if let Some(v) = self.cfg(k) {
                dades.push(v);
            }
        }
        Capcalera {
            entitat: self.societat(),
            dades,
        }
    }

    /// «20 d'octubre de 2026»
    pub fn data_llarga(&self, ymd: Option<&str>) -> String {
        let d = ymd
            .and_then(|x| NaiveDate::parse_from_str(x.get(..10).unwrap_or(x), "%Y-%m-%d").ok())
            .unwrap_or_else(|| Local::now().date_naive());
        let mes = self.t(&format!("mes.{}", d.month()));
        let de = if self.idioma() == "ca" && mes.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "d'"
        } else {
            "de "
        };
        format!("{} {de}{mes} de {}", d.day(), d.year())
    }

    /// Càrrecs vigents de la junta, en l'ordre habitual
    pub(crate) fn carrecs_vigents(&self) -> Result<Vec<Valors>> {
        self.consulta(
            &format!(
                "SELECT t.*, p.nom, p.cognoms, p.document FROM carrecs t JOIN persones p ON p.id = t.persona_id \
                 WHERE t.data_fi IS NULL OR t.data_fi >= date('now','localtime') ORDER BY {ORDRE_CARRECS_SQL}, t.data_inici"
            ),
            [],
        )
    }

    pub(crate) fn nom_carrec(&self, c: &Valors) -> String {
        let n = self.t(&format!("opt.{}", c.txt("carrec")));
        match c.s("descripcio") {
            Some(d) => format!("{n} ({d})"),
            None => n,
        }
    }

    /// Qui signa: [signant, càrrec del signant, president/a]
    pub(crate) fn signants(&self) -> Result<(Option<String>, String, Option<String>)> {
        let vigents = self.carrecs_vigents()?;
        let de = |c: &str| vigents.iter().find(|x| x.txt("carrec") == c).map(nom_natural);
        let secretaria = de("secretaria");
        let config_signant = self.cfg("certificat_signant");
        let signant = config_signant.clone().or(secretaria.clone());
        let carrec = self.cfg("certificat_carrec").unwrap_or_else(|| {
            if secretaria.is_some() && config_signant.is_none() {
                self.t("opt.secretaria").to_lowercase()
            } else {
                self.t("cert.carrec_defecte")
            }
        });
        let president = self.cfg("certificat_president").or(de("presidencia"));
        Ok((signant, carrec, president))
    }

    fn signatures(&self, signant: &Option<String>, carrec: &str, president: &Option<String>) -> Bloc {
        let mut signes = vec![];
        if let Some(p) = president {
            signes.push(Signa {
                rol: Some(self.t("cert.vistiplau")),
                nom: p.clone(),
                carrec: Some(self.t("cert.president")),
            });
        }
        signes.push(Signa {
            rol: Some(self.t("cert.signatura")),
            nom: signant.clone().unwrap_or_default(),
            carrec: Some(majuscula(carrec)),
        });
        Bloc::Signatures { signes, lloc: None }
    }

    /// «Nom Cognoms, secretari/ària de …, CERTIFICA:»
    fn intro_certificat(&self, signant: &Option<String>, carrec: &str) -> Vec<Bloc> {
        let mut trossos = vec![match signant {
            Some(s) => tx(s.clone()),
            None => linia(),
        }];
        trossos.push(tx(format!(", {}", self.tf("cert.intro", &[carrec, &self.societat()]))));
        vec![
            Bloc::P {
                trossos,
                estil: "justificat",
            },
            p("certifica", self.t("cert.certifica")),
        ]
    }

    fn final_certificat(&self) -> Bloc {
        let d = self.data_llarga(None);
        p(
            "justificat",
            match self.cfg("societat_poblacio") {
                Some(pob) => self.tf("cert.final", &[&pob, &d]),
                None => self.tf("cert.final_sense", &[&d]),
            },
        )
    }

    fn doc(&self, titol: String, resum: String, consell: String, fulls: Vec<Full>) -> Document {
        Document {
            titol,
            resum,
            consell,
            capcalera: self.capcalera_document(),
            fulls,
        }
    }

    fn no_trobat(&self) -> Error {
        Error::NoTrobat(self.t("err.no_trobat"))
    }

    /// Qualsevol document per a imprimir
    pub fn document(&mut self, d: &DemandaDocument) -> Result<Document> {
        let id = d.id.unwrap_or(0);
        match d.doc.as_str() {
            "consentiment" => self.doc_consentiment(d.persona, d.grup, d.pendents),
            "certificat" => self.doc_certificat(d.tipus.as_deref().unwrap_or(""), id),
            "junta" => self.doc_junta(),
            "reunio" => self.doc_reunio(id, d.tipus.as_deref().unwrap_or("acta"), d.acord.unwrap_or(1)),
            "cessio" => self.doc_cessio(id),
            "full_alta" => self.doc_full_alta(),
            "rgpd" => self.doc_rgpd(),
            "subvencio" => self.doc_subvencio(id),
            "activitat" => self.doc_activitat(id),
            _ => Err(self.no_trobat()),
        }
    }

    /* ---------- Consentiment d'imatge ---------- */

    /// Tutors d'una persona (si és alumne), primer el principal
    pub(crate) fn tutors_persona(&self, persona: i64) -> Result<Vec<Valors>> {
        self.consulta(
            "SELECT p.*, tu.tipus_relacio FROM tutories tu JOIN alumnes al ON al.id = tu.alumne_id JOIN persones p ON p.id = tu.tutor_id \
             WHERE al.persona_id = ? ORDER BY tu.principal DESC, p.cognoms, p.nom",
            [persona],
        )
    }

    fn doc_consentiment(&mut self, persona: Option<i64>, grup: Option<i64>, pendents: bool) -> Result<Document> {
        self.requereix("persones.view")?;
        let persones = if let Some(p) = persona {
            self.consulta("SELECT * FROM persones WHERE id = ?", [p])?
        } else if let Some(g) = grup {
            self.consulta(
                "SELECT DISTINCT p.* FROM matricula_grups mg JOIN matricules m ON m.id = mg.matricula_id JOIN alumnes al ON al.id = m.alumne_id \
                 JOIN persones p ON p.id = al.persona_id WHERE mg.grup_id = ? AND m.estat = 'actiu' ORDER BY p.cognoms, p.nom",
                [g],
            )?
        } else {
            let curs = self.curs_actual()?.unwrap_or(0);
            self.consulta(
                &format!(
                    "SELECT DISTINCT p.* FROM matricules m JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id \
                     WHERE m.curs_id = ? AND m.estat = 'actiu'{} ORDER BY p.cognoms, p.nom",
                    if pendents { " AND p.consentiment_imatge = 'pendent'" } else { "" }
                ),
                [curs],
            )?
        };
        self.audita("consentiments", None, None, Some(&persones.len().to_string()))?;
        let societat = self.societat();
        let contacte = self.cfg("societat_email").or(self.cfg("societat_adreca"));
        let mut fulls = vec![];
        for pe in &persones {
            let menor = !pe.s("data_naixement").is_some_and(|n| es_major_edat(&n));
            let mut b = vec![Bloc::Titol {
                text: self.t("consent.titol"),
            }];
            b.push(Bloc::Apartat {
                text: self.t(if menor { "consent.dades_alumne" } else { "consent.dades_persona" }),
            });
            let mut files = vec![
                vec![th(self.t("consent.nom_complet")), td(nom_natural(pe)).span(3).b()],
                vec![
                    th(self.t("camp.data_naixement")),
                    tdo(dlo(pe.s("data_naixement"))),
                    th(self.t("camp.document")),
                    tdo(pe.s("document")),
                ],
            ];
            if !menor {
                files.push(vec![
                    th(self.t("camp.telefon")),
                    tdo(pe.s("telefon")),
                    th(self.t("camp.email")),
                    tdo(pe.s("email")),
                ]);
            }
            b.push(paper(files));
            if menor {
                let tutor = self.tutors_persona(pe.i("id").unwrap_or(0))?.into_iter().next();
                let g = |k: &str| tutor.as_ref().and_then(|t| t.s(k));
                b.push(Bloc::Apartat {
                    text: self.t("consent.dades_tutor"),
                });
                b.push(paper(vec![
                    vec![th(self.t("consent.nom_complet")), tdo(tutor.as_ref().map(nom_natural)).span(3)],
                    vec![
                        th(self.t("camp.document")),
                        tdo(g("document")),
                        th(self.t("camp.tipus_relacio")),
                        tdo(g("tipus_relacio").map(|r| self.t(&format!("opt.{r}")))),
                    ],
                    vec![
                        th(self.t("camp.telefon")),
                        tdo(g("telefon")),
                        th(self.t("camp.email")),
                        tdo(g("email")),
                    ],
                ]));
            }
            b.push(p(
                "",
                self.tf(if menor { "consent.declara_menor" } else { "consent.declara_major" }, &[&societat]),
            ));
            b.push(Bloc::Caselles {
                items: ["consent.autoritze", "consent.no_autoritze"]
                    .iter()
                    .map(|k| Casella {
                        text: self.t(k),
                        detall: None,
                        descripcio: None,
                    })
                    .collect(),
            });
            b.push(p("justificat", self.t("consent.text")));
            if let Some(extra) = self.cfg("consentiment_extra") {
                b.push(p("justificat", extra));
            }
            let resp = match self.cfg("societat_cif") {
                Some(c) => format!("{societat} (CIF {c})"),
                None => societat.clone(),
            };
            let cont = contacte.as_ref().map(|c| format!(" ({c})")).unwrap_or_default();
            b.push(p("legal", self.tf("consent.legal", &[&resp, &cont])));
            b.push(Bloc::Signatures {
                lloc: Some(self.t("consent.lloc_data")),
                signes: vec![Signa {
                    rol: None,
                    nom: self.t(if menor { "consent.signa_tutor" } else { "consent.signa_persona" }),
                    carrec: None,
                }],
            });
            fulls.push(Full {
                classe: "document",
                capcalera: true,
                blocs: b,
            });
        }
        Ok(self.doc(
            self.t("consent.titol"),
            self.tf("consent.n_fulls", &[&persones.len().to_string()]),
            self.t("consent.consell"),
            fulls,
        ))
    }

    /* ---------- Certificats ---------- */

    fn cert_persona(&self, pe: &Valors) -> String {
        let mut s = self.tf("cert.que", &[&nom_natural(pe)]);
        if let Some(d) = pe.s("document") {
            s += &self.tf("cert.amb_dni", &[&d]);
        }
        if let Some(n) = pe.s("data_naixement") {
            s += &self.tf("cert.nascut", &[&dl(&n)]);
        }
        if let Some(n) = pe.s("nia") {
            s += &self.tf("cert.amb_nia", &[&n]);
        }
        s + ","
    }

    fn nom_tipus_soci(&self, id: Option<String>) -> String {
        let Some(id) = id.and_then(|x| x.parse::<i64>().ok()) else {
            return String::new();
        };
        self.conn
            .query_row("SELECT nom FROM tipus_socis WHERE id = ?", [id], |r| r.get(0))
            .unwrap_or_default()
    }

    fn doc_certificat(&mut self, tipus: &str, id: i64) -> Result<Document> {
        let (pe, cos, llista, taula) = match tipus {
            "soci" => {
                self.requereix("socis.view")?;
                let s = self
                    .consulta_una(
                        "SELECT s.*, p.nom, p.cognoms, p.document, p.data_naixement FROM socis s JOIN persones p ON p.id = s.persona_id WHERE s.id = ?",
                        [id],
                    )?
                    .ok_or_else(|| self.no_trobat())?;
                let num = s.s("numero").map(|n| self.tf("cert.amb_numero", &[&n])).unwrap_or_default();
                let nt = self.nom_tipus_soci(s.s("tipus"));
                let tip = if nt.is_empty() {
                    String::new()
                } else {
                    self.tf("cert.tipus_soci", &[&nt.to_lowercase()])
                };
                let cos = if s.txt("estat") == "actiu" {
                    match s.s("data_alta") {
                        Some(a) => self.tf("cert.soci_actiu", &[&dl(&a), &(num + &tip)]),
                        None => self.tf("cert.soci_actiu_sense", &[&(num + &tip)]),
                    }
                } else {
                    self.tf(
                        "cert.soci_baixa",
                        &[&o_text(dlo(s.s("data_alta"))), &o_text(dlo(s.s("data_baixa"))), &num],
                    )
                };
                (s, cos, vec![], "socis")
            }
            "membre" => {
                self.requereix("agrupacions.view")?;
                let m = self
                    .consulta_una(
                        "SELECT m.*, a.nom AS agrupacio, p.nom, p.cognoms, p.document, p.data_naixement FROM membres m \
                         JOIN agrupacions a ON a.id = m.agrupacio_id JOIN persones p ON p.id = m.persona_id WHERE m.id = ?",
                        [id],
                    )?
                    .ok_or_else(|| self.no_trobat())?;
                let mut extra = m
                    .s("instrument_veu")
                    .map(|x| self.tf("cert.amb_instrument", &[&x]))
                    .unwrap_or_default();
                if let Some(f) = m.s("funcio").filter(|f| f != "membre") {
                    extra += &self.tf("cert.com_a", &[&self.t(&format!("opt.{f}")).to_lowercase()]);
                }
                let alta = o_text(dlo(m.s("data_alta")));
                let cos = if m.txt("estat") == "actiu" {
                    self.tf("cert.membre_actiu", &[&m.txt("agrupacio"), &alta, &extra])
                } else {
                    self.tf(
                        "cert.membre_baixa",
                        &[&m.txt("agrupacio"), &alta, &o_text(dlo(m.s("data_baixa"))), &extra],
                    )
                };
                (m, cos, vec![], "membres")
            }
            "matricula" => {
                self.requereix("escola.view")?;
                let m = self
                    .consulta_una(
                        "SELECT m.*, c.nom AS curs, al.nia, p.nom, p.cognoms, p.document, p.data_naixement FROM matricules m \
                         JOIN cursos c ON c.id = m.curs_id JOIN alumnes al ON al.id = m.alumne_id JOIN persones p ON p.id = al.persona_id WHERE m.id = ?",
                        [id],
                    )?
                    .ok_or_else(|| self.no_trobat())?;
                let llista: Vec<String> = self
                    .consulta(
                        "SELECT a.nom || ' (' || g.nom || ')' AS e FROM matricula_grups mg JOIN grups g ON g.id = mg.grup_id \
                         JOIN assignatures a ON a.id = g.assignatura_id WHERE mg.matricula_id = ? ORDER BY a.nom",
                        [id],
                    )?
                    .iter()
                    .map(|f| f.txt("e"))
                    .collect();
                let mut cos = self.tf(
                    if m.txt("estat") == "actiu" {
                        "cert.matricula_actiu"
                    } else {
                        "cert.matricula_baixa"
                    },
                    &[&m.txt("curs")],
                );
                cos += &if llista.is_empty() {
                    ".".to_string()
                } else {
                    format!(" {}", self.t("cert.assignatures"))
                };
                (m, cos, llista, "matricules")
            }
            "carrec_festa" => {
                self.requereix("societat.view")?;
                let c = self
                    .consulta_una(
                        "SELECT c.*, p.nom, p.cognoms, p.document, p.data_naixement FROM carrecs_festa c JOIN persones p ON p.id = c.persona_id WHERE c.id = ?",
                        [id],
                    )?
                    .ok_or_else(|| self.no_trobat())?;
                let actual = c.txt("exercici") == self.nom_exercici(self.any_exercici());
                let mut cos = self.tf(
                    if actual { "cert.carrec_festa_actual" } else { "cert.carrec_festa" },
                    &[&c.txt("carrec"), &c.txt("exercici")],
                );
                if let Some(d) = c.s("data") {
                    cos += &self.tf("cert.proclamacio", &[&dl(&d)]);
                }
                (c, cos + ".", vec![], "carrecs_festa")
            }
            _ => return Err(self.no_trobat()),
        };
        self.audita("certificat", Some(taula), Some(id), None)?;
        let (signant, carrec, president) = self.signants()?;
        let nom = nom_natural(&pe);
        let mut b = vec![Bloc::Titol {
            text: self.t("cert.titol"),
        }];
        b.extend(self.intro_certificat(&signant, &carrec));
        b.push(p("justificat", format!("{} {cos}", self.cert_persona(&pe))));
        if !llista.is_empty() {
            b.push(Bloc::Llista {
                ordenada: false,
                items: llista,
            });
        }
        b.push(self.final_certificat());
        b.push(self.signatures(&signant, &carrec, &president));
        Ok(self.doc(
            format!("{} · {nom}", self.t("cert.titol")),
            nom,
            self.t("cert.consell"),
            vec![Full {
                classe: "document certificat",
                capcalera: true,
                blocs: b,
            }],
        ))
    }

    /* ---------- Junta i reunions ---------- */

    fn doc_junta(&mut self) -> Result<Document> {
        self.requereix("societat.view")?;
        let (signant, carrec, president) = self.signants()?;
        let mut b = vec![Bloc::Titol {
            text: self.t("cert.titol"),
        }];
        b.extend(self.intro_certificat(&signant, &carrec));
        b.push(p("justificat", self.t("junta.cert_text")));
        let files = self
            .carrecs_vigents()?
            .iter()
            .map(|c| vec![self.nom_carrec(c), nom_natural(c), c.txt("document"), dl(&c.txt("data_inici"))])
            .collect();
        b.push(llistat(
            vec![
                self.t("camp.carrec"),
                self.t("camp.nom"),
                self.t("camp.document"),
                self.t("camp.data_inici"),
            ],
            vec![],
            files,
            vec![],
            None,
        ));
        b.push(self.final_certificat());
        b.push(self.signatures(&signant, &carrec, &president));
        self.audita("certificat_junta", None, None, None)?;
        let t = self.t("junta.certificat");
        Ok(self.doc(
            t.clone(),
            t,
            self.t("cert.consell"),
            vec![Full {
                classe: "document certificat",
                capcalera: true,
                blocs: b,
            }],
        ))
    }

    fn doc_reunio(&mut self, id: i64, doc: &str, acord: usize) -> Result<Document> {
        self.requereix("societat.view")?;
        let r = self
            .consulta_una("SELECT * FROM reunions WHERE id = ?", [id])?
            .ok_or_else(|| self.no_trobat())?;
        let doc = if ["convocatoria", "acta", "certificat"].contains(&doc) {
            doc
        } else {
            "acta"
        };
        let (signant, carrec, president) = self.signants()?;
        let societat = self.societat();
        let organ = self.t(&format!("reunio.organ.{}", r.txt("tipus")));
        let data = self.data_llarga(r.s("data").as_deref());
        let poblacio = self.cfg("societat_poblacio");
        let titol = self.tf(&format!("reunio.titol_{doc}"), &[&organ]);
        let ordre = linies_text(r.s("ordre_del_dia").as_deref());
        let acords = linies_text(r.s("acords").as_deref());
        let o_punts = |v: &Vec<String>| if v.is_empty() { vec!["……".to_string()] } else { v.clone() };
        let mut b = vec![Bloc::Titol { text: titol.clone() }];
        match doc {
            "convocatoria" => {
                let hores = match (r.s("hora"), r.s("hora_segona")) {
                    (Some(h), Some(h2)) => self.tf("reunio.hores_dues", &[&h, &h2]),
                    (Some(h), None) => self.tf("reunio.hora", &[&h]),
                    _ => String::new(),
                };
                b.push(p(
                    "justificat",
                    self.tf("reunio.conv_text", &[&organ, &data, &hores, &o_text(r.s("lloc"))]),
                ));
                b.push(Bloc::Llista {
                    ordenada: true,
                    items: o_punts(&ordre),
                });
                if r.txt("tipus").starts_with("assemblea") {
                    b.push(p("justificat", self.t("reunio.conv_socis")));
                }
                let dc = self.data_llarga(Some(&r.s("data_convocatoria").unwrap_or_else(avui)));
                b.push(p("justificat", poblacio.map(|x| format!("{x}, {dc}")).unwrap_or(dc)));
            }
            "acta" => {
                let assistents = r.s("assistents").unwrap_or_else(|| {
                    if r.txt("tipus") == "junta" {
                        self.carrecs_vigents()
                            .unwrap_or_default()
                            .iter()
                            .map(|c| format!("{} ({})", nom_natural(c), self.nom_carrec(c)))
                            .collect::<Vec<_>>()
                            .join("\n")
                    } else {
                        String::new()
                    }
                });
                b.push(p(
                    "justificat",
                    self.tf(
                        "reunio.acta_intro",
                        &[
                            &o_text(r.s("lloc")),
                            &data,
                            &r.s("hora").unwrap_or_else(|| "___".into()),
                            &organ,
                            &societat,
                        ],
                    ),
                ));
                b.push(Bloc::Apartat {
                    text: self.t("camp.assistents"),
                });
                b.push(p("", if assistents.is_empty() { "……".into() } else { assistents }));
                b.push(Bloc::Apartat {
                    text: self.t("camp.ordre_del_dia"),
                });
                b.push(Bloc::Llista {
                    ordenada: true,
                    items: o_punts(&ordre),
                });
                if let Some(d) = r.s("desenvolupament") {
                    b.push(Bloc::Apartat {
                        text: self.t("camp.desenvolupament"),
                    });
                    b.push(p("justificat", d));
                }
                b.push(Bloc::Apartat {
                    text: self.t("camp.acords"),
                });
                b.push(Bloc::Llista {
                    ordenada: true,
                    items: o_punts(&acords),
                });
                b.push(p(
                    "justificat",
                    self.tf("reunio.acta_final", &[&r.s("hora_fi").unwrap_or_else(|| "___".into())]),
                ));
            }
            _ => {
                let a = acords.get(acord.max(1) - 1).cloned().unwrap_or_else(|| "……".into());
                b.extend(self.intro_certificat(&signant, &carrec));
                b.push(p("justificat", self.tf("reunio.cert_text", &[&organ, &data])));
                b.push(Bloc::Cita { text: a });
                b.push(self.final_certificat());
            }
        }
        b.push(self.signatures(&signant, &carrec, &president));
        self.audita(&format!("reunio_{doc}"), Some("reunions"), Some(id), None)?;
        Ok(self.doc(
            titol.clone(),
            titol,
            self.t("cert.consell"),
            vec![Full {
                classe: "document certificat",
                capcalera: true,
                blocs: b,
            }],
        ))
    }

    /* ---------- Contracte de cessió ---------- */

    fn files_persona_contracte(&self, pe: Option<&Valors>, amb_naixement: bool) -> Vec<Vec<Cela>> {
        let g = |k: &str| pe.and_then(|x| x.s(k));
        let cp_pob = format!("{} {}", g("codi_postal").unwrap_or_default(), g("poblacio").unwrap_or_default())
            .trim()
            .to_string();
        let adreca = [g("adreca"), Some(cp_pob).filter(|x| !x.is_empty())]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(", ");
        vec![
            vec![th(self.t("consent.nom_complet")), tdo(pe.map(nom_natural)).span(3).b()],
            vec![
                th(self.t("camp.document")),
                tdo(g("document")),
                if amb_naixement {
                    th(self.t("camp.data_naixement"))
                } else {
                    th(self.t("camp.tipus_relacio"))
                },
                if amb_naixement {
                    tdo(dlo(g("data_naixement")))
                } else {
                    tdo(g("tipus_relacio").map(|r| self.t(&format!("opt.{r}"))))
                },
            ],
            vec![th(self.t("camp.adreca")), tdo(Some(adreca)).span(3)],
            vec![
                th(self.t("camp.telefon")),
                tdo(g("telefon")),
                th(self.t("camp.email")),
                tdo(g("email")),
            ],
        ]
    }

    /// Contracte de cessió: qui cedix, qui rep i, si és menor el dia de l'entrega, les dades dels pares o tutors legals
    fn doc_cessio(&mut self, id: i64) -> Result<Document> {
        self.requereix("instruments.view")?;
        let c = self
            .consulta_una(
                "SELECT c.*, i.inventari, i.tipus AS instrument, i.marca, i.model, i.num_serie FROM cessions c \
                 JOIN instruments i ON i.id = c.instrument_id WHERE c.id = ?",
                [id],
            )?
            .ok_or_else(|| self.no_trobat())?;
        let pe = self
            .consulta_una("SELECT * FROM persones WHERE id = ?", [c.i("persona_id").unwrap_or(0)])?
            .ok_or_else(|| self.no_trobat())?;
        self.audita("contracte_cessio", Some("cessions"), Some(id), None)?;
        let entrega = c.txt("data_entrega");
        let menor = pe.s("data_naixement").is_some() && !major_en(pe.s("data_naixement").as_deref(), &entrega);
        let tutors = if menor {
            self.tutors_persona(pe.i("id").unwrap_or(0))?
        } else {
            vec![]
        };
        let societat = self.societat();
        let (signant, _, president) = self.signants()?;
        let per_entitat = president.or(signant);
        let nom = nom_natural(&pe);
        let amb_cif = match self.cfg("societat_cif") {
            Some(x) => format!("{societat} (CIF {x})"),
            None => societat.clone(),
        };

        let mut b = vec![Bloc::Titol {
            text: self.t("cessio.titol"),
        }];
        b.push(Bloc::P {
            trossos: vec![
                tx(self.tf("cessio.entitat", &[""])),
                match &per_entitat {
                    Some(x) => negreta(x.clone()),
                    None => linia(),
                },
                tx(self.tf("cessio.entitat_en_nom", &[&amb_cif])),
            ],
            estil: "justificat",
        });
        b.push(p("", self.t(if menor { "cessio.cessionari_menor" } else { "cessio.cessionari" })));
        b.push(paper(self.files_persona_contracte(Some(&pe), true)));
        if menor {
            b.push(p("", self.t("cessio.tutors")));
            if tutors.is_empty() {
                b.push(paper(self.files_persona_contracte(None, false)));
            }
            for tu in &tutors {
                b.push(paper(self.files_persona_contracte(Some(tu), false)));
            }
        }
        b.push(Bloc::Apartat {
            text: self.t("cessio.objecte"),
        });
        b.push(paper(vec![
            vec![
                th(self.t("camp.tipus")),
                td(c.txt("instrument")).b(),
                th(self.t("camp.inventari")),
                td(c.txt("inventari")),
            ],
            vec![
                th(self.t("camp.marca")),
                tdo(c.s("marca")),
                th(self.t("camp.model")),
                tdo(c.s("model")),
            ],
            vec![
                th(self.t("camp.num_serie")),
                tdo(c.s("num_serie")),
                th(self.t("camp.fianca")),
                td(c.n("fianca").map(euros).unwrap_or_else(|| "—".into())),
            ],
            vec![
                th(self.t("camp.data_entrega")),
                td(dl(&entrega)),
                th(self.t("camp.data_prevista")),
                tdo(dlo(c.s("data_prevista"))),
            ],
            vec![th(self.t("camp.estat_entrega")), tdo(c.s("estat_entrega")).span(3)],
        ]));
        let condicions = self
            .cfg("cessio_condicions")
            .unwrap_or_else(|| self.tf("cessio.condicions_defecte", &[&societat]));
        let re = regex::Regex::new(r"^\d+[.)]\s*").unwrap();
        b.push(Bloc::Apartat {
            text: self.t("cessio.condicions"),
        });
        b.push(Bloc::Llista {
            ordenada: true,
            items: condicions
                .lines()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty())
                .map(|l| re.replace(l, "").to_string())
                .collect(),
        });
        b.push(p("justificat", self.t("cessio.duplicat")));
        let lloc = match self.cfg("societat_poblacio") {
            Some(pob) => self.tf("cessio.lloc_data", &[&pob, &self.data_llarga(Some(&entrega))]),
            None => self.t("consent.lloc_data"),
        };
        b.push(Bloc::Signatures {
            lloc: Some(lloc),
            signes: vec![
                Signa {
                    rol: Some(self.t("cessio.signa_entitat")),
                    nom: per_entitat.unwrap_or_default(),
                    carrec: None,
                },
                Signa {
                    rol: Some(self.t(if menor { "cessio.signa_tutor" } else { "cessio.signa_cessionari" })),
                    nom: if menor {
                        tutors.first().map(nom_natural).unwrap_or_default()
                    } else {
                        nom.clone()
                    },
                    carrec: None,
                },
            ],
        });
        b.push(Bloc::Requadre {
            titol: self.t("cessio.devolucio"),
            linies: vec![
                self.t("cessio.devolucio_data"),
                self.t("cessio.devolucio_estat"),
                self.t("cessio.devolucio_signa"),
            ],
        });
        Ok(self.doc(
            format!("{} · {nom}", self.t("cessio.titol")),
            format!("{nom} · {}", c.txt("inventari")),
            self.t("cessio.consell"),
            vec![Full {
                classe: "document contracte",
                capcalera: true,
                blocs: b,
            }],
        ))
    }

    /* ---------- Full d'alta de soci ---------- */

    fn doc_full_alta(&mut self) -> Result<Document> {
        self.requereix("socis.view")?;
        let societat = self.societat();
        let nif = self.cfg("sepa_nif").or(self.cfg("societat_cif"));
        let mut tarifes: std::collections::HashMap<String, Valors> = Default::default();
        for t in self.consulta(
            "SELECT * FROM tarifes WHERE tipus = 'quota_soci' AND estat = 'actiu' ORDER BY id",
            [],
        )? {
            tarifes.entry(t.txt("tipus_soci")).or_insert(t);
        }
        let mut items = vec![];
        for ts in self.consulta(
            "SELECT * FROM tipus_socis WHERE estat = 'actiu' AND full_alta = 1 ORDER BY COALESCE(ordre, 999999), nom",
            [],
        )? {
            let t = tarifes.get(&ts.txt("id")).or(tarifes.get(""));
            items.push(Casella {
                text: ts.txt("nom"),
                detall: t.map(|t| {
                    format!(
                        "({} {})",
                        euros(t.n("import").unwrap_or(0.0)),
                        self.t(&format!("opt.{}", t.txt("periodicitat"))).to_lowercase()
                    )
                }),
                descripcio: ts.s("descripcio"),
            });
        }
        let cas = |ks: &[&str]| Bloc::Caselles {
            items: ks
                .iter()
                .map(|k| Casella {
                    text: self.t(k),
                    detall: None,
                    descripcio: None,
                })
                .collect(),
        };
        let intro = self
            .cfg("full_alta_intro")
            .unwrap_or_else(|| self.tf("alta.intro_defecte", &[&societat]));
        let contacte = self
            .cfg("societat_email")
            .or(self.cfg("societat_adreca"))
            .unwrap_or_else(|| "…".into());
        let peu = self
            .cfg("full_alta_peu")
            .unwrap_or_else(|| self.tf("alta.peu_defecte", &[&societat, &contacte]));
        let buida = || td("");
        let id_creditor = nif
            .map(|n| identificador_creditor(&n, &self.cfg("sepa_sufix").unwrap_or_else(|| "000".into())))
            .unwrap_or_else(|| "…".into());
        let b = vec![
            Bloc::Titol {
                text: self.t("alta.titol"),
            },
            p("justificat", intro),
            Bloc::Apartat {
                text: self.t("alta.dades"),
            },
            paper(vec![
                vec![th(self.t("camp.nom")), buida(), th(self.t("camp.cognoms")), buida()],
                vec![th(self.t("camp.document")), buida(), th(self.t("camp.data_naixement")), buida()],
                vec![th(self.t("camp.adreca")), buida().span(3)],
                vec![th(self.t("camp.codi_postal")), buida(), th(self.t("camp.poblacio")), buida()],
                vec![th(self.t("camp.telefon")), buida(), th(self.t("camp.email")), buida()],
            ]),
            Bloc::Apartat {
                text: self.t("alta.tipus"),
            },
            Bloc::Caselles { items },
            Bloc::Apartat {
                text: self.t("alta.pagament"),
            },
            cas(&["opt.domiciliacio", "opt.efectiu", "opt.transferencia"]),
            Bloc::Iban {
                titol: self.t("alta.sepa_titol"),
                detall: self.tf("alta.sepa_ref", &[&id_creditor]),
                titular: self.t("mandat.titular"),
                legal: self.tf("mandat.text_legal", &[&societat]),
            },
            Bloc::Apartat {
                text: self.t("alta.imatge"),
            },
            cas(&["opt.autoritza", "opt.no_autoritza"]),
            Bloc::Signatures {
                lloc: Some(self.t("alta.lloc_data")),
                signes: vec![Signa {
                    rol: None,
                    nom: self.t("alta.signatura"),
                    carrec: None,
                }],
            },
            p("legal", peu),
        ];
        let t = self.t("alta.titol");
        Ok(self.doc(
            t.clone(),
            t,
            self.t("alta.consell"),
            vec![Full {
                classe: "document full-alta",
                capcalera: true,
                blocs: b,
            }],
        ))
    }

    /* ---------- Registre de les activitats de tractament (RGPD) ---------- */

    fn doc_rgpd(&mut self) -> Result<Document> {
        self.requereix("societat.view")?;
        let n = |sql: &str| -> i64 { self.conn.query_row(sql, [], |r| r.get(0)).unwrap_or(0) };
        let activitats: Vec<(&str, i64, Option<&str>)> = vec![
            ("socis", n("SELECT COUNT(*) FROM socis WHERE estat = 'actiu'"), None),
            (
                "escola",
                n("SELECT COUNT(*) FROM alumnes WHERE estat = 'actiu'") + n("SELECT COUNT(DISTINCT tutor_id) FROM tutories"),
                Some("escola"),
            ),
            (
                "professorat",
                n("SELECT COUNT(*) FROM professors WHERE estat = 'actiu'"),
                Some("escola"),
            ),
            (
                "agrupacions",
                n("SELECT COUNT(DISTINCT persona_id) FROM membres WHERE estat = 'actiu'"),
                Some("agrupacions"),
            ),
            (
                "cobraments",
                n("SELECT COUNT(DISTINCT persona_id) FROM rebuts") + n("SELECT COUNT(*) FROM mandats WHERE estat = 'actiu'"),
                Some("economia"),
            ),
            (
                "imatge",
                n("SELECT COUNT(*) FROM persones WHERE consentiment_imatge <> 'pendent'"),
                None,
            ),
            ("junta", n("SELECT COUNT(DISTINCT persona_id) FROM carrecs"), Some("junta")),
            (
                "comunicacions",
                n("SELECT COUNT(*) FROM persones WHERE actiu = 1 AND COALESCE(email, '') <> ''"),
                None,
            ),
            (
                "loteria",
                n("SELECT COUNT(DISTINCT persona_id) FROM loteria_entregues"),
                Some("loteria"),
            ),
            (
                "instruments",
                n("SELECT COUNT(DISTINCT persona_id) FROM cessions"),
                Some("instruments"),
            ),
            (
                "uniformes",
                n("SELECT COUNT(DISTINCT persona_id) FROM uniforme_lliuraments"),
                Some("uniformes"),
            ),
        ];
        let mut dades = vec![];
        if let Some(c) = self.cfg("societat_cif") {
            dades.push(format!("CIF {c}"));
        }
        for k in ["societat_adreca", "societat_poblacio", "societat_email", "societat_telefon"] {
            if let Some(v) = self.cfg(k) {
                dades.push(v);
            }
        }
        let mut mesures = vec![
            self.t("rgpd.mes.local"),
            self.t("rgpd.mes.comptes"),
            self.t("rgpd.mes.registre"),
            self.t("rgpd.mes.copies"),
        ];
        if self.carpeta_externa()?.is_some() {
            mesures.push(self.t(if self.xifrat_actiu()? {
                "rgpd.mes.externa_xifrada"
            } else {
                "rgpd.mes.externa"
            }));
        }
        mesures.push(self.t("rgpd.mes.paper"));
        let fila2 = |a: String, b: String| vec![th(a), td(b)];
        let mut b = vec![
            Bloc::Titol {
                text: self.t("rgpd.titol"),
            },
            Bloc::Subtitol {
                text: self.tf("rgpd.subtitol", &[&self.data_llarga(None)]),
            },
            Bloc::Apartat {
                text: self.t("rgpd.responsable"),
            },
            paper(vec![
                fila2(self.t("rgpd.entitat"), self.societat()),
                fila2(
                    self.t("rgpd.dades_contacte"),
                    if dades.is_empty() { "……".into() } else { dades.join(" · ") },
                ),
                fila2(self.t("rgpd.dpd"), self.t("rgpd.dpd_text")),
            ]),
        ];
        let mut i = 0;
        for (k, quants, modul) in activitats {
            if (quants == 0 && k != "socis" && k != "comunicacions") || modul.is_some_and(|m| !self.modul_actiu(m)) {
                continue;
            }
            i += 1;
            b.push(Bloc::Apartat {
                text: format!("{i}. {}", self.t(&format!("rgpd.act.{k}"))),
            });
            let mut files = vec![];
            for camp in ["finalitat", "base", "interessats", "dades", "destinataris", "conservacio"] {
                let mut text = self.t(&format!("rgpd.{k}.{camp}"));
                if camp == "interessats" && quants > 0 {
                    text += &format!(" {}", self.tf("rgpd.aprox", &[&quants.to_string()]));
                }
                files.push(fila2(self.t(&format!("rgpd.camp.{camp}")), text));
            }
            files.push(fila2(self.t("rgpd.camp.transferencies"), self.t("rgpd.cap_transferencia")));
            b.push(paper(files));
        }
        b.push(Bloc::Apartat {
            text: self.t("rgpd.mesures"),
        });
        b.push(Bloc::Llista {
            ordenada: false,
            items: mesures,
        });
        b.push(p("legal", self.t("rgpd.avis")));
        self.audita("rgpd", None, None, None)?;
        let t = self.t("rgpd.titol");
        Ok(self.doc(
            t.clone(),
            t,
            self.t("rgpd.consell"),
            vec![Full {
                classe: "document llistat rgpd",
                capcalera: true,
                blocs: b,
            }],
        ))
    }

    /* ---------- Relació de despeses d'una subvenció ---------- */

    fn despeses_subvencio(&self, id: i64) -> Result<(Valors, Vec<Valors>)> {
        let f = self
            .consulta_una(
                "SELECT s.*, o.nom AS organisme FROM subvencions s LEFT JOIN organismes o ON o.id = s.organisme_id WHERE s.id = ?",
                [id],
            )?
            .ok_or_else(|| self.no_trobat())?;
        let d = self.consulta(
            "SELECT d.import AS imputat, d.observacions AS obs, m.* FROM subvencio_despeses d JOIN moviments m ON m.id = d.moviment_id \
             WHERE d.subvencio_id = ? ORDER BY m.data, m.id",
            [id],
        )?;
        Ok((f, d))
    }

    fn columnes_relacio(&self) -> Vec<String> {
        [
            "subv.col_num",
            "camp.data",
            "camp.proveidor",
            "camp.nif_proveidor",
            "subv.col_factura",
            "camp.concepte",
            "subv.col_import_factura",
            "camp.import_imputat",
        ]
        .iter()
        .map(|k| self.t(k))
        .collect()
    }

    fn doc_subvencio(&mut self, id: i64) -> Result<Document> {
        self.requereix("economia.view")?;
        let (f, despeses) = self.despeses_subvencio(id)?;
        let total: f64 = despeses.iter().filter_map(|d| d.n("imputat")).sum();
        let factures: f64 = despeses.iter().filter_map(|d| d.n("import")).sum();
        let (signant, carrec, president) = self.signants()?;
        let titol = self.t("subv.relacio_titol");
        let mut dades = vec![];
        for (k, v) in [
            ("camp.organisme_id", f.s("organisme")),
            ("camp.convocatoria", f.s("nom")),
            ("camp.exercici", f.s("exercici")),
            ("camp.expedient", f.s("expedient")),
            ("camp.objecte", f.s("objecte")),
            ("camp.import_concedit", f.n("import_concedit").map(euros)),
            ("camp.import_justificar", f.n("import_justificar").map(euros)),
        ] {
            if let Some(v) = v {
                dades.push(vec![th(self.t(k)), td(v)]);
            }
        }
        let files = despeses
            .iter()
            .enumerate()
            .map(|(i, d)| {
                vec![
                    (i + 1).to_string(),
                    dl(&d.txt("data")),
                    d.txt("proveidor"),
                    d.txt("nif"),
                    d.txt("justificant"),
                    d.txt("concepte"),
                    euros(d.n("import").unwrap_or(0.0)),
                    euros(d.n("imputat").unwrap_or(0.0)),
                ]
            })
            .collect();
        let mut peu = vec![
            self.t("total"),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ];
        peu.extend([euros(factures), euros(total)]);
        let data = self.data_llarga(None);
        let b = vec![
            Bloc::Titol { text: titol.clone() },
            paper(dades),
            llistat(self.columnes_relacio(), vec![6, 7], files, peu, Some(self.t("subv.sense_despeses"))),
            p(
                "justificat",
                self.tf("subv.relacio_peu", &[&despeses.len().to_string(), &euros(total)]),
            ),
            p(
                "justificat",
                self.cfg("societat_poblacio").map(|x| format!("{x}, {data}")).unwrap_or(data),
            ),
            self.signatures(&signant, &carrec, &president),
        ];
        self.audita("subvencio_relacio", Some("subvencions"), Some(id), None)?;
        Ok(self.doc(
            format!("{titol} · {}", f.txt("nom")),
            titol,
            self.t("cert.consell"),
            vec![Full {
                classe: "document",
                capcalera: true,
                blocs: b,
            }],
        ))
    }

    /// La relació de despeses en CSV (separat per punt i coma, amb BOM, com PHP). Retorna (nom del fitxer, contingut)
    pub fn csv_subvencio(&self, id: i64) -> Result<(String, String)> {
        self.requereix("economia.view")?;
        let (f, despeses) = self.despeses_subvencio(id)?;
        let num = |x: f64| format!("{x:.2}").replace('.', ",");
        let mut files = vec![self.columnes_relacio()];
        for (i, d) in despeses.iter().enumerate() {
            files.push(vec![
                (i + 1).to_string(),
                dl(&d.txt("data")),
                d.txt("proveidor"),
                d.txt("nif"),
                d.txt("justificant"),
                d.txt("concepte"),
                num(d.n("import").unwrap_or(0.0)),
                num(d.n("imputat").unwrap_or(0.0)),
            ]);
        }
        let mut peu = vec![String::new(); 5];
        peu.push(self.t("total"));
        peu.push(num(despeses.iter().filter_map(|d| d.n("import")).sum()));
        peu.push(num(despeses.iter().filter_map(|d| d.n("imputat")).sum()));
        files.push(peu);
        self.audita("exporta", Some("subvencions"), Some(id), Some("relacio"))?;
        let nom = format!(
            "justificacio-{}-{}.csv",
            crate::informes::slug(&f.txt("nom")),
            f.i("exercici").unwrap_or(0)
        );
        Ok((nom, crate::informes::csv(&files)))
    }

    /// Duplica una subvenció per a l'any següent: dades i requisits (sense fer), sense imports concedits ni cobraments
    pub fn duplica_subvencio(&mut self, id: i64) -> Result<i64> {
        self.requereix("economia.edit")?;
        let f = self
            .consulta_una("SELECT * FROM subvencions WHERE id = ?", [id])?
            .ok_or_else(|| self.no_trobat())?;
        let mes_un = |d: Option<String>| {
            d.and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok())
                .and_then(|d| d.checked_add_months(Months::new(12)))
                .map(|d| d.format("%Y-%m-%d").to_string())
        };
        let any = f.i("exercici").filter(|x| *x > 0).unwrap_or_else(|| Local::now().year() as i64) + 1;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO subvencions(nom, organisme_id, exercici, objecte, estat, data_limit_sollicitud, data_limit_justificacio, import_pressupost, import_sollicitat, observacions) \
             VALUES(?, ?, ?, ?, 'prevista', ?, ?, ?, ?, ?)",
            rusqlite::params![
                f.s("nom"),
                f.i("organisme_id"),
                any,
                f.s("objecte"),
                mes_un(f.s("data_limit_sollicitud")),
                mes_un(f.s("data_limit_justificacio")),
                f.n("import_pressupost"),
                f.n("import_sollicitat"),
                f.s("observacions")
            ],
        )?;
        let nou = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO subvencio_requisits(subvencio_id, requisit_id) SELECT ?, requisit_id FROM subvencio_requisits WHERE subvencio_id = ?",
            [nou, id],
        )?;
        tx.commit()?;
        self.audita("crea", Some("subvencions"), Some(nou), Some(&format!("duplica {id}")))?;
        Ok(nou)
    }

    /* ---------- Llista d'inscrits d'una activitat ---------- */

    fn doc_activitat(&mut self, id: i64) -> Result<Document> {
        self.requereix("societat.view")?;
        let a = self
            .consulta_una(
                "SELECT t.*, ag.nom AS agrupacio FROM activitats t LEFT JOIN agrupacions ag ON ag.id = t.agrupacio_id WHERE t.id = ?",
                [id],
            )?
            .ok_or_else(|| self.no_trobat())?;
        let ins = self.consulta(
            "SELECT i.*, p.nom, p.cognoms, p.telefon, r.numero AS rebut, r.estat AS estat_rebut FROM activitat_inscripcions i \
             JOIN persones p ON p.id = i.persona_id LEFT JOIN rebuts r ON r.id = i.rebut_id WHERE i.activitat_id = ? \
             ORDER BY p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
            [id],
        )?;
        let mut quan = dl(&a.txt("data"));
        if let Some(h) = a.s("hora") {
            quan += &format!(" · {h}");
        }
        if let Some(fi) = a.s("data_fi").filter(|f| Some(f) != a.s("data").as_ref()) {
            quan += &format!(" – {}", dl(&fi));
        }
        let sub: Vec<String> = [
            a.s("tipus").map(|t| self.t(&format!("opt.{t}"))),
            Some(quan),
            a.s("lloc"),
            a.s("agrupacio"),
        ]
        .into_iter()
        .flatten()
        .collect();
        let amb_import = ins.iter().any(|i| i.n("import").unwrap_or(0.0) > 0.0);
        let mut cap = vec![
            "#".to_string(),
            self.t("ent1.persones"),
            self.t("camp.telefon"),
            self.t("camp.places_inscripcio"),
        ];
        if amb_import {
            cap.extend([self.t("camp.import"), self.t("ent1.rebuts")]);
        }
        cap.extend([self.t("camp.observacions"), "✓".into()]);
        let (mut places, mut total) = (0, 0.0);
        let files: Vec<Vec<String>> = ins
            .iter()
            .enumerate()
            .map(|(n, i)| {
                places += i.i("places").unwrap_or(0);
                total += i.n("import").unwrap_or(0.0);
                let mut f = vec![
                    (n + 1).to_string(),
                    nom_llista(i),
                    i.txt("telefon"),
                    i.i("places").unwrap_or(0).to_string(),
                ];
                if amb_import {
                    f.push(i.n("import").map(euros).unwrap_or_default());
                    f.push(
                        i.s("rebut")
                            .map(|r| format!("{r} · {}", self.t(&format!("opt.{}", i.txt("estat_rebut")))))
                            .unwrap_or_default(),
                    );
                }
                f.extend([i.txt("observacions"), "☐".into()]);
                f
            })
            .collect();
        let mut peu = vec![self.t("total"), String::new(), String::new()];
        peu.push(match a.i("places") {
            Some(p) if p > 0 => format!("{places} / {p}"),
            _ => places.to_string(),
        });
        if amb_import {
            peu.extend([euros(total), String::new()]);
        }
        peu.extend([String::new(), String::new()]);
        let num = if amb_import { vec![0, 3, 4] } else { vec![0, 3] };
        let b = vec![
            Bloc::Apartat { text: a.txt("nom") },
            Bloc::Subtitol { text: sub.join(" · ") },
            llistat(cap, num, files, peu, Some(self.t("cap_element"))),
            p(
                "peu",
                self.tf("llist.generat", &[&Local::now().format("%d/%m/%Y %H:%M").to_string()]),
            ),
        ];
        self.audita("llistat", Some("activitats"), Some(id), None)?;
        Ok(self.doc(
            format!("{} · {}", self.t("act.llista_inscrits"), a.txt("nom")),
            a.txt("nom"),
            self.t("llist.consell"),
            vec![Full {
                classe: "llistat",
                capcalera: true,
                blocs: b,
            }],
        ))
    }
}
