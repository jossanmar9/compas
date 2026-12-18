// Persones: el registre central (cada persona una sola vegada), com l'entitat «persones» de la versió PHP
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{avui, data_valida, net, Compas, Error, Pagina, Result, MAJORIA_EDAT, PER_PAGINA};
use rusqlite::{params, params_from_iter, types::Value, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

pub const CONSENTIMENTS: [&str; 3] = ["pendent", "autoritza", "no_autoritza"];

/// Una persona tal com es guarda
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Persona {
    pub id: Option<i64>,
    pub nom: Option<String>,
    pub cognoms: Option<String>,
    pub data_naixement: Option<String>,
    pub document: Option<String>,
    pub telefon: Option<String>,
    pub email: Option<String>,
    pub adreca: Option<String>,
    pub codi_postal: Option<String>,
    pub poblacio: Option<String>,
    pub provincia: Option<String>,
    pub observacions: Option<String>,
    pub consentiment_imatge: Option<String>,
    pub consentiment_data: Option<String>,
    pub actiu: Option<bool>,
    /// IBAN de la domiciliació (només si es pot tocar l'economia): es desa com a domiciliació, no a la persona
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub iban: Option<String>,
}

/// El que es veu de cada persona en la llista i a la fitxa
#[derive(Debug, Clone, Serialize)]
pub struct PersonaFitxa {
    #[serde(flatten)]
    pub persona: Persona,
    pub nom_complet: String,
    pub edat: Option<i32>,
    pub major_edat: bool,
    pub categoria: Option<String>,
    /// Què li falta (noms dels camps ja traduïts)
    pub falten: Vec<String>,
    /// Altres fitxes de la persona: soci, alumne, professor… (per a enllaçar-les)
    pub perfils: Vec<Perfil>,
    pub creat: Option<String>,
    pub modificat: Option<String>,
    /// Si es pot posar l'IBAN de la domiciliació a la fitxa (economia activa i permís)
    pub pot_iban: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Perfil {
    pub tipus: String,
    pub id: i64,
    pub estat: Option<String>,
    pub detall: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct FiltrePersones {
    pub cerca: Option<String>,
    /// incomplets | imatge_pendent | imatge_no | inactius | tots (per defecte, les actives)
    pub filtre: Option<String>,
    pub pagina: Option<i64>,
}

const COLUMNES: &str = "id, nom, cognoms, data_naixement, document, telefon, email, adreca, codi_postal, poblacio, provincia, \
    observacions, consentiment_imatge, consentiment_data, actiu, creat, modificat";

/// Persona incompleta (com PERSONA_INCOMPLETA_SQL de PHP): sense cognoms o data de naixement, o major d'edat sense document o telèfon
pub const INCOMPLETA_SQL: &str = "(COALESCE(t.cognoms, '') = '' OR t.data_naixement IS NULL \
    OR (date(t.data_naixement, '+18 years') <= date('now', 'localtime') AND (COALESCE(t.document, '') = '' OR COALESCE(t.telefon, '') = '')))";

fn llig(r: &Row) -> rusqlite::Result<(Persona, Option<String>, Option<String>)> {
    Ok((
        Persona {
            id: r.get(0)?,
            nom: r.get(1)?,
            cognoms: r.get(2)?,
            data_naixement: r.get(3)?,
            document: r.get(4)?,
            telefon: r.get(5)?,
            email: r.get(6)?,
            adreca: r.get(7)?,
            codi_postal: r.get(8)?,
            poblacio: r.get(9)?,
            provincia: r.get(10)?,
            observacions: r.get(11)?,
            consentiment_imatge: r.get(12)?,
            consentiment_data: r.get(13)?,
            actiu: Some(r.get::<_, i64>(14)? != 0),
            iban: None,
        },
        r.get(15)?,
        r.get(16)?,
    ))
}

pub fn nom_complet(nom: &Option<String>, cognoms: &Option<String>) -> String {
    match (cognoms.as_deref().filter(|c| !c.is_empty()), nom.as_deref()) {
        (Some(c), Some(n)) => format!("{c}, {n}"),
        (None, Some(n)) => n.to_string(),
        (Some(c), None) => c.to_string(),
        _ => String::new(),
    }
}

/// Edat en anys complits en una data (AAAA-MM-DD)
pub fn edat(naixement: &str, en: &str) -> Option<i32> {
    let n = chrono::NaiveDate::parse_from_str(naixement, "%Y-%m-%d").ok()?;
    let d = chrono::NaiveDate::parse_from_str(en, "%Y-%m-%d").ok()?;
    let mut anys = d.format("%Y").to_string().parse::<i32>().ok()? - n.format("%Y").to_string().parse::<i32>().ok()?;
    if d.format("%m-%d").to_string() < n.format("%m-%d").to_string() {
        anys -= 1;
    }
    Some(anys)
}

impl Compas {
    pub fn persones(&self, f: &FiltrePersones) -> Result<Pagina<PersonaFitxa>> {
        self.requereix("persones.view")?;
        let mut on = vec![];
        let mut vals: Vec<Value> = vec![];
        match f.filtre.as_deref() {
            Some("incomplets") => on.push(INCOMPLETA_SQL.to_string()),
            Some("imatge_pendent") => {
                on.push("t.consentiment_imatge = 'pendent' AND t.id IN (SELECT persona_id FROM alumnes WHERE estat = 'actiu')".into())
            }
            Some("imatge_no") => on.push("t.consentiment_imatge = 'no_autoritza'".into()),
            Some("inactius") => on.push("t.actiu = 0".into()),
            Some("tots") => {}
            _ => on.push("t.actiu = 1".into()),
        }
        if let Some(c) = net(&f.cerca) {
            // Cada paraula ha d'aparéixer en algun camp (nom, cognoms, correu, telèfon, document o població)
            for paraula in c.split_whitespace() {
                on.push(
                    "(CLAU(t.nom) LIKE ?1x OR CLAU(t.cognoms) LIKE ?1x OR CLAU(t.email) LIKE ?1x OR CLAU(t.poblacio) LIKE ?1x \
                     OR REPLACE(t.telefon, ' ', '') LIKE ?2x OR UPPER(t.document) LIKE UPPER(?2x))"
                        .replace("?1x", "?")
                        .replace("?2x", "?"),
                );
                let clau = format!("%{}%", crate::db::clau_alfabetica(paraula));
                let tal = format!("%{paraula}%");
                vals.extend([clau.clone(), clau.clone(), clau.clone(), clau].map(Value::Text));
                vals.extend([tal.clone(), tal].map(Value::Text));
            }
        }
        let on = if on.is_empty() { "1".to_string() } else { on.join(" AND ") };
        let total: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM persones t WHERE {on}"),
            params_from_iter(vals.iter()),
            |r| r.get(0),
        )?;
        let pagina = f.pagina.unwrap_or(1).max(1);
        let sql = format!(
            "SELECT {} FROM persones t WHERE {on} ORDER BY t.cognoms COLLATE ALFA, t.nom COLLATE ALFA LIMIT {PER_PAGINA} OFFSET {}",
            COLUMNES
                .split(", ")
                .map(|c| format!("t.{}", c.trim()))
                .collect::<Vec<_>>()
                .join(", "),
            (pagina - 1) * PER_PAGINA
        );
        let mut st = self.conn.prepare(&sql)?;
        let files = st
            .query_map(params_from_iter(vals.iter()), llig)?
            .collect::<std::result::Result<Vec<_>, _>>()?
            .into_iter()
            .map(|(p, creat, modificat)| self.fitxa(p, creat, modificat, false))
            .collect::<Result<Vec<_>>>()?;
        Ok(Pagina {
            files,
            total,
            pagina,
            per_pagina: PER_PAGINA,
            suma: None,
        })
    }

    pub fn persona(&self, id: i64) -> Result<PersonaFitxa> {
        self.requereix("persones.view")?;
        let (p, creat, modificat) = self
            .conn
            .query_row(&format!("SELECT {COLUMNES} FROM persones WHERE id = ?"), [id], llig)
            .optional()?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))?;
        self.fitxa(p, creat, modificat, true)
    }

    fn fitxa(&self, p: Persona, creat: Option<String>, modificat: Option<String>, perfils: bool) -> Result<PersonaFitxa> {
        let edat = p.data_naixement.as_deref().and_then(|d| edat(d, &avui()));
        let major_edat = edat.is_some_and(|e| e >= MAJORIA_EDAT);
        let mut falten = vec![];
        for (c, v) in [("cognoms", &p.cognoms), ("data_naixement", &p.data_naixement)] {
            if v.as_deref().unwrap_or("").is_empty() {
                falten.push(self.t(&format!("camp.{c}")));
            }
        }
        if major_edat {
            for (c, v) in [("document", &p.document), ("telefon", &p.telefon)] {
                if v.as_deref().unwrap_or("").is_empty() {
                    falten.push(self.t(&format!("camp.{c}")));
                }
            }
        }
        let categoria = match edat {
            Some(e) => self
                .conn
                .query_row(
                    "SELECT nom FROM categories WHERE ? BETWEEN edat_min AND edat_max ORDER BY COALESCE(ordre, 999999), id LIMIT 1",
                    [e],
                    |r| r.get(0),
                )
                .optional()?,
            None => None,
        };
        let amb_perfils = perfils;
        let perfils = if perfils { self.perfils(p.id.unwrap_or(0))? } else { vec![] };
        let pot_iban = amb_perfils && self.pot("economia.edit") && self.modul_actiu("economia");
        let mut p = p;
        if pot_iban {
            p.iban = self
                .conn
                .query_row(
                    "SELECT iban FROM mandats WHERE persona_id = ? AND estat = 'actiu' ORDER BY data_signatura DESC LIMIT 1",
                    [p.id.unwrap_or(0)],
                    |r| r.get(0),
                )
                .optional()?;
        }
        Ok(PersonaFitxa {
            pot_iban,
            nom_complet: nom_complet(&p.nom, &p.cognoms),
            edat,
            major_edat,
            categoria,
            falten,
            perfils,
            creat,
            modificat,
            persona: p,
        })
    }

    fn perfils(&self, id: i64) -> Result<Vec<Perfil>> {
        let mut v = vec![];
        let consultes = [
            ("socis", "SELECT id, estat, numero FROM socis WHERE persona_id = ?"),
            ("alumnes", "SELECT id, estat, nia FROM alumnes WHERE persona_id = ?"),
            ("professors", "SELECT id, estat, NULL FROM professors WHERE persona_id = ?"),
        ];
        for (tipus, sql) in consultes {
            let mut st = self.conn.prepare(sql)?;
            for f in st.query_map([id], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<String>>(2)?))
            })? {
                let (pid, estat, detall) = f?;
                v.push(Perfil {
                    tipus: tipus.into(),
                    id: pid,
                    estat,
                    detall,
                });
            }
        }
        Ok(v)
    }

    /// Valida i neteja les dades d'una persona (com normalitza i 'req' de PHP)
    pub(crate) fn neteja_persona(&self, d: &Persona) -> Result<Persona> {
        let mut p = Persona {
            id: d.id,
            nom: net(&d.nom),
            cognoms: net(&d.cognoms),
            data_naixement: net(&d.data_naixement),
            document: net(&d.document).map(|s| s.to_uppercase()),
            telefon: net(&d.telefon),
            email: net(&d.email).map(|s| s.to_lowercase()),
            adreca: net(&d.adreca),
            codi_postal: net(&d.codi_postal),
            poblacio: net(&d.poblacio),
            provincia: net(&d.provincia),
            observacions: net(&d.observacions),
            consentiment_imatge: net(&d.consentiment_imatge),
            consentiment_data: net(&d.consentiment_data),
            actiu: Some(d.actiu.unwrap_or(true)),
            iban: d.iban.as_deref().map(crate::economia::iban_entrada),
        };
        for (camp, v) in [("nom", &p.nom), ("cognoms", &p.cognoms), ("data_naixement", &p.data_naixement)] {
            if v.is_none() {
                return Err(Error::validacio(
                    Some(camp),
                    self.tf("err.obligatori", &[&self.t(&format!("camp.{camp}"))]),
                ));
            }
        }
        for (camp, v) in [("data_naixement", &p.data_naixement), ("consentiment_data", &p.consentiment_data)] {
            if let Some(d) = v {
                if !data_valida(d) {
                    return Err(Error::validacio(
                        Some(camp),
                        self.tf("err.data_no_valida", &[&self.t(&format!("camp.{camp}"))]),
                    ));
                }
            }
        }
        if p.data_naixement.as_deref().is_some_and(|d| d > avui().as_str()) {
            return Err(Error::validacio(Some("data_naixement"), self.t("err.naixement_futur")));
        }
        if let Some(e) = &p.email {
            let re = regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$").unwrap();
            if !re.is_match(e) {
                return Err(Error::validacio(Some("email"), self.t("err.email")));
            }
        }
        match p.consentiment_imatge.as_deref() {
            None => p.consentiment_imatge = Some("pendent".into()),
            Some(c) if !CONSENTIMENTS.contains(&c) => p.consentiment_imatge = Some("pendent".into()),
            _ => {}
        }
        Ok(p)
    }

    /// Crea (sense id) o modifica una persona. Torna l'id.
    pub fn desa_persona(&mut self, d: &Persona) -> Result<i64> {
        self.requereix("persones.edit")?;
        let p = self.neteja_persona(d)?;
        // L'IBAN, si ve i es pot tocar l'economia: correcte i d'una persona major d'edat
        let iban = p.iban.clone().filter(|_| self.pot("economia.edit") && self.modul_actiu("economia"));
        if let Some(i) = iban.as_deref().filter(|i| !i.is_empty()) {
            if !crate::economia::iban_valid(i) {
                return Err(Error::validacio(Some("iban"), self.t("err.iban")));
            }
            if !p.data_naixement.as_deref().is_some_and(crate::escola::es_major_edat) {
                return Err(Error::validacio(Some("iban"), self.t("err.iban_menor")));
            }
        }
        let tx = self.conn.unchecked_transaction()?;
        let id = self.escriu_persona(&p)?;
        if let Some(i) = iban {
            self.desa_iban_persona(id, Some(&i), None, true)?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// Desa una persona ja neta (sense mirar permisos: qui la crida ja ho ha fet)
    pub(crate) fn escriu_persona(&self, p: &Persona) -> Result<i64> {
        let vals = params![
            p.nom,
            p.cognoms,
            p.data_naixement,
            p.document,
            p.telefon,
            p.email,
            p.adreca,
            p.codi_postal,
            p.poblacio,
            p.provincia,
            p.observacions,
            p.consentiment_imatge,
            p.consentiment_data,
            p.actiu.unwrap_or(true) as i64
        ];
        let id = match p.id {
            Some(id) => {
                let n = self.conn.execute(
                    "UPDATE persones SET nom = ?1, cognoms = ?2, data_naixement = ?3, document = ?4, telefon = ?5, email = ?6, adreca = ?7, \
                     codi_postal = ?8, poblacio = ?9, provincia = ?10, observacions = ?11, consentiment_imatge = ?12, consentiment_data = ?13, \
                     actiu = ?14, modificat = datetime('now','localtime') WHERE id = ?15",
                    rusqlite::params_from_iter(vals.iter().copied().chain(std::iter::once(&id as &dyn rusqlite::ToSql))),
                )?;
                if n == 0 {
                    return Err(Error::NoTrobat(self.t("err.no_trobat")));
                }
                self.audita("modifica", Some("persones"), Some(id), None)?;
                id
            }
            None => {
                self.conn.execute(
                    "INSERT INTO persones(nom, cognoms, data_naixement, document, telefon, email, adreca, codi_postal, poblacio, provincia, \
                     observacions, consentiment_imatge, consentiment_data, actiu) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                    vals,
                )?;
                let id = self.conn.last_insert_rowid();
                self.audita("crea", Some("persones"), Some(id), None)?;
                id
            }
        };
        Ok(id)
    }

    /// Només si no té cap altra dada lligada (soci, alumne, rebuts…): si no, millor marcar-la com a inactiva
    pub fn elimina_persona(&mut self, id: i64) -> Result<()> {
        self.requereix("persones.edit")?;
        match self.conn.execute("DELETE FROM persones WHERE id = ?", [id]) {
            Ok(0) => Err(Error::NoTrobat(self.t("err.no_trobat"))),
            Ok(_) => self.audita("elimina", Some("persones"), Some(id), None),
            Err(e) if e.to_string().contains("FOREIGN KEY") => Err(Error::validacio(None, self.t("err.no_eliminable"))),
            Err(e) => Err(e.into()),
        }
    }

    /// Possibles duplicats en donar d'alta: mateix document, o mateix nom, cognoms i data de naixement
    pub fn persones_semblants(&self, d: &Persona) -> Result<Vec<PersonaFitxa>> {
        self.requereix("persones.view")?;
        let doc = net(&d.document).map(|s| s.to_uppercase());
        // Mateix nom i cognoms sense mirar majúscules ni accents (es compara en Rust)
        let clau = |s: &Option<String>| crate::db::clau_alfabetica(s.as_deref().unwrap_or(""));
        let (nom, cognoms) = (clau(&net(&d.nom)), clau(&net(&d.cognoms)));
        let mut st = self.conn.prepare(&format!(
            "SELECT {COLUMNES} FROM persones WHERE id IS NOT ?1 AND ((?2 IS NOT NULL AND document = ?2) OR (?3 IS NOT NULL AND data_naixement = ?3))"
        ))?;
        let v = st
            .query_map(params![d.id, doc, net(&d.data_naixement)], llig)?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        v.into_iter()
            .filter(|(p, _, _)| {
                (doc.is_some() && p.document == doc) || (clau(&p.nom) == nom && clau(&p.cognoms) == cognoms && !nom.is_empty())
            })
            .take(5)
            .map(|(p, c, m)| self.fitxa(p, c, m, false))
            .collect()
    }
}

#[cfg(test)]
mod proves {
    use super::*;
    #[test]
    fn edats() {
        assert_eq!(edat("2000-06-15", "2018-06-14"), Some(17));
        assert_eq!(edat("2000-06-15", "2018-06-15"), Some(18));
        assert_eq!(nom_complet(&Some("Anna".into()), &Some("Puig".into())), "Puig, Anna");
    }
}
