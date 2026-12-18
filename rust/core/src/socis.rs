// Socis: número únic que no es torna a donar, tipus, alta i baixa (com l'entitat «socis» de la versió PHP)
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::persones::nom_complet;
use crate::{avui, data_valida, db, net, Compas, Error, Pagina, Result, PER_PAGINA};
use rusqlite::{params, params_from_iter, types::Value, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

pub const ESTATS: [&str; 2] = ["actiu", "baixa"];

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Soci {
    pub id: Option<i64>,
    pub persona_id: Option<i64>,
    pub numero: Option<String>,
    /// id de tipus_socis (guardat com a text, igual que a PHP)
    pub tipus: Option<String>,
    pub data_alta: Option<String>,
    pub data_baixa: Option<String>,
    pub estat: Option<String>,
    pub observacions: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SociFitxa {
    #[serde(flatten)]
    pub soci: Soci,
    pub persona: String,
    pub tipus_nom: Option<String>,
    pub telefon: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TipusSoci {
    pub id: i64,
    pub nom: String,
    pub estat: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct FiltreSocis {
    pub cerca: Option<String>,
    /// actiu (per defecte) | baixa | tots
    pub estat: Option<String>,
    pub tipus: Option<String>,
    pub pagina: Option<i64>,
}

const SELECT: &str = "SELECT t.id, t.persona_id, t.numero, t.tipus, t.data_alta, t.data_baixa, t.estat, t.observacions, \
    p.nom, p.cognoms, ts.nom, p.telefon, p.email \
    FROM socis t JOIN persones p ON p.id = t.persona_id LEFT JOIN tipus_socis ts ON CAST(ts.id AS TEXT) = t.tipus";

fn llig(r: &Row) -> rusqlite::Result<SociFitxa> {
    Ok(SociFitxa {
        soci: Soci {
            id: r.get(0)?,
            persona_id: r.get(1)?,
            numero: r.get(2)?,
            tipus: r.get(3)?,
            data_alta: r.get(4)?,
            data_baixa: r.get(5)?,
            estat: r.get(6)?,
            observacions: r.get(7)?,
        },
        persona: nom_complet(&r.get(8)?, &r.get(9)?),
        tipus_nom: r.get(10)?,
        telefon: r.get(11)?,
        email: r.get(12)?,
    })
}

impl Compas {
    pub fn tipus_socis(&self) -> Result<Vec<TipusSoci>> {
        self.requereix("socis.view")?;
        let mut st = self
            .conn
            .prepare("SELECT id, nom, estat FROM tipus_socis ORDER BY COALESCE(ordre, 999999), nom COLLATE ALFA")?;
        let v = st
            .query_map([], |r| {
                Ok(TipusSoci {
                    id: r.get(0)?,
                    nom: r.get(1)?,
                    estat: r.get(2)?,
                })
            })?
            .collect::<std::result::Result<_, _>>()?;
        Ok(v)
    }

    pub fn socis(&self, f: &FiltreSocis) -> Result<Pagina<SociFitxa>> {
        self.requereix("socis.view")?;
        let mut on = vec![];
        let mut vals: Vec<Value> = vec![];
        match f.estat.as_deref() {
            Some("tots") => {}
            Some("baixa") => on.push("t.estat = 'baixa'".to_string()),
            _ => on.push("t.estat = 'actiu'".to_string()),
        }
        if let Some(tp) = net(&f.tipus) {
            on.push("t.tipus = ?".into());
            vals.push(Value::Text(tp));
        }
        if let Some(c) = net(&f.cerca) {
            for paraula in c.split_whitespace() {
                on.push("(CLAU(p.nom) LIKE ? OR CLAU(p.cognoms) LIKE ? OR t.numero = ?)".into());
                let p = format!("%{}%", crate::db::clau_alfabetica(paraula));
                vals.extend([Value::Text(p.clone()), Value::Text(p), Value::Text(paraula.to_string())]);
            }
        }
        let on = if on.is_empty() { "1".to_string() } else { on.join(" AND ") };
        let total: i64 = self.conn.query_row(
            &format!("SELECT COUNT(*) FROM socis t JOIN persones p ON p.id = t.persona_id WHERE {on}"),
            params_from_iter(vals.iter()),
            |r| r.get(0),
        )?;
        let pagina = f.pagina.unwrap_or(1).max(1);
        // Els números en ordre natural (2 abans que 10)
        let mut st = self.conn.prepare(&format!(
            "{SELECT} WHERE {on} ORDER BY t.numero COLLATE ALFA, p.cognoms COLLATE ALFA LIMIT {PER_PAGINA} OFFSET {}",
            (pagina - 1) * PER_PAGINA
        ))?;
        let files = st
            .query_map(params_from_iter(vals.iter()), llig)?
            .collect::<std::result::Result<_, _>>()?;
        Ok(Pagina {
            files,
            total,
            pagina,
            per_pagina: PER_PAGINA,
            suma: None,
        })
    }

    pub fn soci(&self, id: i64) -> Result<SociFitxa> {
        self.requereix("socis.view")?;
        self.conn
            .query_row(&format!("{SELECT} WHERE t.id = ?"), [id], llig)
            .optional()?
            .ok_or_else(|| Error::NoTrobat(self.t("err.no_trobat")))
    }

    /// El soci d'una persona, si en té
    pub fn soci_de(&self, persona_id: i64) -> Result<Option<SociFitxa>> {
        self.requereix("socis.view")?;
        Ok(self
            .conn
            .query_row(&format!("{SELECT} WHERE t.persona_id = ?"), [persona_id], llig)
            .optional()?)
    }

    /// Un més que el més alt que s'ha donat mai: els números dels socis de baixa o esborrats no es tornen a donar
    pub fn seguent_numero_soci(&self) -> Result<String> {
        let max: i64 = self.conn.query_row(
            "SELECT COALESCE(MAX(CAST(numero AS INTEGER)), 0) FROM socis WHERE numero <> '' AND numero NOT GLOB '*[^0-9]*'",
            [],
            |r| r.get(0),
        )?;
        let recordat: i64 = self.config("ultim_numero_soci")?.and_then(|v| v.parse().ok()).unwrap_or(0);
        Ok((max.max(recordat) + 1).to_string())
    }

    pub(crate) fn recorda_numero_soci(&self, numero: &str) -> Result<()> {
        if let Ok(n) = numero.parse::<i64>() {
            if numero.chars().all(|c| c.is_ascii_digit()) {
                let recordat: i64 = self.config("ultim_numero_soci")?.and_then(|v| v.parse().ok()).unwrap_or(0);
                if n > recordat {
                    db::desa_config(&self.conn, "ultim_numero_soci", Some(&n.to_string()))?;
                }
            }
        }
        Ok(())
    }

    pub fn desa_soci(&mut self, d: &Soci) -> Result<i64> {
        self.requereix("socis.edit")?;
        let persona_id = d
            .persona_id
            .ok_or_else(|| Error::validacio(Some("persona_id"), self.tf("err.obligatori", &[&self.t("camp.persona_id")])))?;
        let existeix: bool = self
            .conn
            .query_row("SELECT 1 FROM persones WHERE id = ?", [persona_id], |_| Ok(true))
            .optional()?
            .unwrap_or(false);
        if !existeix {
            return Err(Error::validacio(Some("persona_id"), self.t("err.relacio")));
        }
        let numero = net(&d.numero);
        let estat = net(&d.estat)
            .filter(|e| ESTATS.contains(&e.as_str()))
            .unwrap_or_else(|| "actiu".into());
        let data_alta = net(&d.data_alta).or_else(|| if d.id.is_none() { Some(avui()) } else { None });
        let data_baixa = net(&d.data_baixa);
        for (camp, v) in [("data_alta", &data_alta), ("data_baixa", &data_baixa)] {
            if v.as_deref().is_some_and(|x| !data_valida(x)) {
                return Err(Error::validacio(
                    Some(camp),
                    self.tf("err.data_no_valida", &[&self.t(&format!("camp.{camp}"))]),
                ));
            }
        }
        if let Some(tp) = net(&d.tipus) {
            let ok: bool = self
                .conn
                .query_row("SELECT 1 FROM tipus_socis WHERE CAST(id AS TEXT) = ?", [&tp], |_| Ok(true))
                .optional()?
                .unwrap_or(false);
            if !ok {
                return Err(Error::validacio(Some("tipus"), self.t("err.relacio")));
            }
        }
        // Cada número és d'una sola persona, encara que s'haja donat de baixa
        if let Some(n) = &numero {
            let altre: Option<String> = self
                .conn
                .query_row(
                    "SELECT COALESCE(NULLIF(p.cognoms,'') || ', ', '') || p.nom FROM socis s JOIN persones p ON p.id = s.persona_id \
                     WHERE s.numero = ? AND s.id IS NOT ?",
                    params![n, d.id],
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(nom) = altre {
                return Err(Error::validacio(Some("numero"), self.tf("err.numero_soci", &[n, &nom])));
            }
        }
        // Una persona només pot tindre una fitxa de soci
        let ja: Option<i64> = self
            .conn
            .query_row(
                "SELECT id FROM socis WHERE persona_id = ? AND id IS NOT ?",
                params![persona_id, d.id],
                |r| r.get(0),
            )
            .optional()?;
        if ja.is_some() {
            return Err(Error::validacio(Some("persona_id"), self.t("err.ja_es_soci")));
        }
        let tx = self.conn.unchecked_transaction()?;
        let id = match d.id {
            Some(id) => {
                let n = tx.execute(
                    "UPDATE socis SET persona_id = ?, numero = ?, tipus = ?, data_alta = ?, data_baixa = ?, estat = ?, observacions = ? WHERE id = ?",
                    params![persona_id, numero, net(&d.tipus), data_alta, data_baixa, estat, net(&d.observacions), id],
                )?;
                if n == 0 {
                    return Err(Error::NoTrobat(self.t("err.no_trobat")));
                }
                id
            }
            None => {
                tx.execute(
                    "INSERT INTO socis(persona_id, numero, tipus, data_alta, data_baixa, estat, observacions) VALUES(?,?,?,?,?,?,?)",
                    params![
                        persona_id,
                        numero,
                        net(&d.tipus),
                        data_alta,
                        data_baixa,
                        estat,
                        net(&d.observacions)
                    ],
                )?;
                tx.last_insert_rowid()
            }
        };
        // Sense número: el següent lliure
        if numero.is_none() {
            let n = self.seguent_numero_soci()?;
            tx.execute("UPDATE socis SET numero = ? WHERE id = ?", params![n, id])?;
        }
        let n: Option<String> = tx.query_row("SELECT numero FROM socis WHERE id = ?", [id], |r| r.get(0))?;
        self.recorda_numero_soci(n.as_deref().unwrap_or(""))?;
        tx.commit()?;
        self.audita(if d.id.is_some() { "modifica" } else { "crea" }, Some("socis"), Some(id), None)?;
        Ok(id)
    }

    /// Donar de baixa (el número es queda reservat)
    pub fn baixa_soci(&mut self, id: i64, data: Option<String>) -> Result<()> {
        self.requereix("socis.edit")?;
        let data = net(&data).unwrap_or_else(avui);
        if !data_valida(&data) {
            return Err(Error::validacio(
                Some("data_baixa"),
                self.tf("err.data_no_valida", &[&self.t("camp.data_baixa")]),
            ));
        }
        let n = self
            .conn
            .execute("UPDATE socis SET estat = 'baixa', data_baixa = ? WHERE id = ?", params![data, id])?;
        if n == 0 {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        }
        self.audita("baixa", Some("socis"), Some(id), None)
    }

    pub fn elimina_soci(&mut self, id: i64) -> Result<()> {
        self.requereix("socis.edit")?;
        match self.conn.execute("DELETE FROM socis WHERE id = ?", [id]) {
            Ok(0) => Err(Error::NoTrobat(self.t("err.no_trobat"))),
            Ok(_) => self.audita("elimina", Some("socis"), Some(id), None),
            Err(e) if e.to_string().contains("FOREIGN KEY") => Err(Error::validacio(None, self.t("err.no_eliminable"))),
            Err(e) => Err(e.into()),
        }
    }
}
