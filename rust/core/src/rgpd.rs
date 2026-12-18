// Protecció de dades (RGPD):
//  - Exportar totes les dades d'una persona (dret d'accés i de portabilitat): un Excel amb un full per a cada cosa.
//  - Anonimitzar les persones que fa anys que no tenen res a vore amb l'entitat: es lleven el nom, els contactes,
//    el document i el compte, però es queden els rebuts i els moviments (la comptabilitat s'ha de guardar).
// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::informes::slug;
use crate::xlsx::{llibre, nom_full, FullXlsx, Valor};
use crate::{avui, Compas, Error, Result};
use rusqlite::params;
use serde::Serialize;

/// Anys que han de passar, per defecte, des de l'última relació amb l'entitat
/// (la comptabilitat i els justificants s'han de guardar sis anys)
pub const ANYS_ANONIMITZAR: i64 = 6;

#[derive(Debug, Clone, Serialize)]
pub struct Candidat {
    pub id: i64,
    pub nom: String,
    /// L'última data en què va tindre relació amb l'entitat (alta, baixa, rebut, inscripció…)
    pub darrera: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EstatRgpd {
    pub anys: i64,
    pub candidats: Vec<Candidat>,
    pub anonimitzades: i64,
}

impl Compas {
    /// Taules que tenen una columna que apunta a una persona: (taula, columna)
    fn taules_persona(&self) -> Result<Vec<(String, String)>> {
        let mut st = self
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY rowid")?;
        let taules: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<std::result::Result<_, _>>()?;
        let mut v = vec![];
        for t in taules {
            if t == "persones" || t == "auditoria" {
                continue;
            }
            let mut fk = self.conn.prepare(&format!("PRAGMA foreign_key_list(\"{t}\")"))?;
            let cols: Vec<(String, String)> = fk
                .query_map([], |r| Ok((r.get::<_, String>(2)?, r.get::<_, String>(3)?)))?
                .collect::<std::result::Result<_, _>>()?;
            for (taula, col) in cols {
                if taula == "persones" {
                    v.push((t.clone(), col));
                }
            }
        }
        Ok(v)
    }

    /// Les columnes i les files d'una consulta, tal com són
    fn files_crues(&self, sql: &str, id: i64) -> Result<(Vec<String>, Vec<Vec<rusqlite::types::Value>>)> {
        let mut st = self.conn.prepare(sql)?;
        let cols: Vec<String> = st.column_names().iter().map(|c| c.to_string()).collect();
        let n = cols.len();
        let files = st
            .query_map([id], |r| {
                (0..n)
                    .map(|i| r.get::<_, rusqlite::types::Value>(i))
                    .collect::<std::result::Result<Vec<_>, _>>()
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok((cols, files))
    }

    fn nom_columna(&self, c: &str) -> String {
        let clau = format!("camp.{c}");
        let t = self.t(&clau);
        if t == clau {
            c.to_string()
        } else {
            t
        }
    }

    /// Totes les dades d'una persona en un Excel. Retorna (nom del fitxer, contingut)
    pub fn exporta_persona(&mut self, id: i64) -> Result<(String, Vec<u8>)> {
        self.requereix("persones.view")?;
        self.requereix("dades.exporta")?;
        let (cols, files) = self.files_crues("SELECT * FROM persones WHERE id = ?", id)?;
        let Some(p) = files.first() else {
            return Err(Error::NoTrobat(self.t("err.no_trobat")));
        };
        let text = |v: &rusqlite::types::Value| -> Valor {
            use rusqlite::types::Value as V;
            match v {
                V::Null => Valor::Buit,
                V::Integer(i) => Valor::Num(*i as f64),
                V::Real(f) => Valor::Num(*f),
                V::Text(s) => Valor::Text(s.clone()),
                V::Blob(b) => Valor::Text(format!("({} bytes)", b.len())),
            }
        };
        let nom = |i: usize| match &p[i] {
            rusqlite::types::Value::Text(s) => s.clone(),
            _ => String::new(),
        };
        let nom_complet = {
            let n = cols.iter().position(|c| c == "nom").map(nom).unwrap_or_default();
            let c = cols.iter().position(|c| c == "cognoms").map(nom).unwrap_or_default();
            format!("{n} {c}").trim().to_string()
        };
        let mut fulls: Vec<FullXlsx> = vec![];
        // Primer full: la persona, un camp per fila
        let mut f = FullXlsx {
            nom: nom_full(&self.t("ent1.persones"), &[]),
            ..Default::default()
        };
        f.posa(1, 1, Valor::Text(self.tf("prot.titol_export", &[&nom_complet])), 1);
        f.posa(
            2,
            1,
            Valor::Text(self.tf(
                "prot.subtitol_export",
                &[
                    &self.cfg("societat_nom").unwrap_or_default(),
                    &crate::economia::data_llegible(&avui()),
                ],
            )),
            2,
        );
        for (i, c) in cols.iter().enumerate() {
            f.posa(4 + i as u32, 1, Valor::Text(self.nom_columna(c)), 3);
            f.posa(4 + i as u32, 2, text(&p[i]), 0);
        }
        f.amplades.insert(1, 28.0);
        f.amplades.insert(2, 50.0);
        fulls.push(f);
        // Un full per cada taula on apareix
        for (taula, col) in self.taules_persona()? {
            let (cols, files) = self.files_crues(&format!("SELECT * FROM \"{taula}\" WHERE \"{col}\" = ? ORDER BY id"), id)?;
            if files.is_empty() {
                continue;
            }
            let usats: Vec<String> = fulls.iter().map(|f| f.nom.clone()).collect();
            let titol = {
                let clau = format!("ent.{taula}");
                let t = self.t(&clau);
                if t == clau {
                    taula.clone()
                } else {
                    t
                }
            };
            let mut f = FullXlsx {
                nom: nom_full(&titol, &usats),
                ..Default::default()
            };
            for (j, c) in cols.iter().enumerate() {
                f.posa(1, j as u32 + 1, Valor::Text(self.nom_columna(c)), 3);
                f.amplades.insert(j as u32 + 1, 18.0);
            }
            for (i, fila) in files.iter().enumerate() {
                for (j, v) in fila.iter().enumerate() {
                    f.posa(i as u32 + 2, j as u32 + 1, text(v), 0);
                }
            }
            f.fixa = Some((1, 2));
            fulls.push(f);
        }
        let s = slug(&nom_complet);
        let fitxer = format!("dades-{}.xlsx", if s.is_empty() { format!("persona-{id}") } else { s });
        let x = llibre(&fulls, &self.tf("prot.titol_export", &[&nom_complet]));
        self.audita("exporta_dades", Some("persones"), Some(id), None)?;
        Ok((fitxer, x))
    }

    /// Per què no es pot anonimitzar (encara té alguna cosa activa), o None si es pot
    fn impediment_anonimitzar(&self, id: i64) -> Result<Option<String>> {
        let n = |sql: &str| -> Result<i64> { Ok(self.conn.query_row(sql, [id], |r| r.get(0))?) };
        let comprova: [(&str, &str); 11] = [
            (
                "SELECT COUNT(*) FROM socis WHERE persona_id = ?1 AND estat = 'actiu'",
                "prot.imp_soci",
            ),
            (
                "SELECT COUNT(*) FROM alumnes WHERE persona_id = ?1 AND estat = 'actiu'",
                "prot.imp_alumne",
            ),
            (
                "SELECT COUNT(*) FROM professors WHERE persona_id = ?1 AND estat = 'actiu'",
                "prot.imp_professor",
            ),
            (
                "SELECT COUNT(*) FROM membres WHERE persona_id = ?1 AND estat = 'actiu'",
                "prot.imp_membre",
            ),
            (
                "SELECT COUNT(*) FROM cessions WHERE persona_id = ?1 AND data_retorn IS NULL",
                "prot.imp_cessio",
            ),
            (
                "SELECT COUNT(*) FROM carrecs WHERE persona_id = ?1 AND (data_fi IS NULL OR data_fi >= date('now','localtime'))",
                "prot.imp_carrec",
            ),
            (
                "SELECT COUNT(*) FROM rebuts WHERE persona_id = ?1 AND estat IN ('per_cobrar', 'retornat')",
                "prot.imp_rebuts",
            ),
            (
                "SELECT COUNT(*) FROM tutories t JOIN alumnes a ON a.id = t.alumne_id WHERE t.tutor_id = ?1 AND a.estat = 'actiu'",
                "prot.imp_tutor",
            ),
            (
                "SELECT COUNT(*) FROM alumnes WHERE pagador_id = ?1 AND estat = 'actiu'",
                "prot.imp_tutor",
            ),
            (
                "SELECT COUNT(*) FROM entitats_federades WHERE persona_id = ?1 AND estat = 'actiu'",
                "prot.imp_federada",
            ),
            (
                "SELECT COUNT(*) FROM llicencies WHERE persona_id = ?1 AND estat = 'actiu'",
                "prot.imp_llicencia",
            ),
        ];
        for (sql, clau) in comprova {
            if n(sql)? > 0 {
                return Ok(Some(self.t(clau)));
            }
        }
        Ok(None)
    }

    fn ja_anonimitzada(&self, id: i64) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM auditoria WHERE accio = 'anonimitza' AND entitat = 'persones' AND element_id = ?)",
            [id],
            |r| r.get(0),
        )?)
    }

    /// L'última data en què la persona va tindre alguna relació amb l'entitat
    fn darrera_relacio(&self, id: i64) -> Result<Option<String>> {
        let mut dates: Vec<String> = vec![];
        let mut afig = |sql: &str| -> Result<()> {
            if let Some(d) = self.conn.query_row(sql, [id], |r| r.get::<_, Option<String>>(0))? {
                dates.push(d.chars().take(10).collect());
            }
            Ok(())
        };
        afig("SELECT MAX(COALESCE(modificat, creat)) FROM persones WHERE id = ?")?;
        for (taula, col) in self.taules_persona()? {
            let mut st = self.conn.prepare(&format!("PRAGMA table_info(\"{taula}\")"))?;
            let dates_t: Vec<String> = st
                .query_map([], |r| r.get::<_, String>(1))?
                .filter_map(|c| c.ok())
                .filter(|c| c.starts_with("data") || c == "creat" || c == "modificat")
                .collect();
            for d in dates_t {
                afig(&format!("SELECT MAX(\"{d}\") FROM \"{taula}\" WHERE \"{col}\" = ?"))?;
            }
        }
        dates.retain(|d| d.len() == 10);
        Ok(dates.into_iter().max())
    }

    /// Les persones que es podrien anonimitzar: sense res actiu i sense relació des de fa «anys» anys
    pub fn estat_rgpd(&self, anys: Option<i64>) -> Result<EstatRgpd> {
        self.requereix("config.manage")?;
        let anys = anys
            .or_else(|| self.config("rgpd_anys").ok().flatten().and_then(|v| v.parse().ok()))
            .filter(|a| (1..=50).contains(a))
            .unwrap_or(ANYS_ANONIMITZAR);
        let limit = (chrono::Local::now().date_naive() - chrono::Duration::days(365 * anys + anys / 4))
            .format("%Y-%m-%d")
            .to_string();
        let mut st = self.conn.prepare(&format!(
            "SELECT p.id, {} FROM persones p WHERE p.id NOT IN (SELECT element_id FROM auditoria WHERE accio = 'anonimitza' AND entitat = 'persones' AND element_id IS NOT NULL) \
             ORDER BY p.cognoms COLLATE ALFA, p.nom COLLATE ALFA",
            crate::entitats::NOM_PERSONA_SQL
        ))?;
        let persones: Vec<(i64, String)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        let mut candidats = vec![];
        for (id, nom) in persones {
            let darrera = self.darrera_relacio(id)?;
            if darrera.as_deref().is_some_and(|d| d >= limit.as_str()) {
                continue;
            }
            if self.impediment_anonimitzar(id)?.is_some() {
                continue;
            }
            candidats.push(Candidat { id, nom, darrera });
        }
        let anonimitzades = self.conn.query_row(
            "SELECT COUNT(DISTINCT element_id) FROM auditoria WHERE accio = 'anonimitza' AND entitat = 'persones'",
            [],
            |r| r.get(0),
        )?;
        Ok(EstatRgpd {
            anys,
            candidats,
            anonimitzades,
        })
    }

    pub fn desa_anys_rgpd(&mut self, anys: i64) -> Result<()> {
        self.requereix("config.manage")?;
        if !(1..=50).contains(&anys) {
            return Err(Error::validacio(None, self.t("prot.err_anys")));
        }
        crate::db::desa_config(&self.conn, "rgpd_anys", Some(&anys.to_string()))?;
        self.audita("modifica", Some("config"), None, Some("rgpd_anys"))
    }

    /// Lleva les dades personals d'unes quantes persones. No es pot desfer (només tornant a una còpia de seguretat).
    pub fn anonimitza(&mut self, ids: &[i64]) -> Result<usize> {
        self.requereix("config.manage")?;
        for &id in ids {
            if let Some(motiu) = self.impediment_anonimitzar(id)? {
                let nom: String = self
                    .conn
                    .query_row(
                        &format!("SELECT {} FROM persones p WHERE p.id = ?", crate::entitats::NOM_PERSONA_SQL),
                        [id],
                        |r| r.get(0),
                    )
                    .unwrap_or_default();
                return Err(Error::validacio(None, self.tf("prot.err_actiu", &[&nom, &motiu])));
            }
        }
        // Abans de res, una còpia de seguretat: és l'única manera de tornar arrere
        self.fes_copia("abans-anonimitzar").ok();
        let anonim = self.t("prot.anonim");
        let tx = self.conn.unchecked_transaction()?;
        let mut n = 0;
        for &id in ids {
            if self.ja_anonimitzada(id)? {
                continue;
            }
            tx.execute(
                "UPDATE persones SET nom = ?, cognoms = ?, data_naixement = NULL, document = NULL, telefon = NULL, email = NULL, \
                 adreca = NULL, codi_postal = NULL, poblacio = NULL, provincia = NULL, observacions = NULL, \
                 consentiment_imatge = 'pendent', consentiment_data = NULL, actiu = 0, modificat = datetime('now','localtime') WHERE id = ?",
                params![anonim, format!("#{id}"), id],
            )?;
            tx.execute(
                "UPDATE mandats SET iban = '', bic = NULL, titular = NULL, observacions = NULL, estat = 'baixa' WHERE persona_id = ?",
                [id],
            )?;
            for t in [
                "socis",
                "alumnes",
                "professors",
                "membres",
                "cessions",
                "carrecs",
                "llicencies",
                "carrecs_festa",
                "uniforme_lliuraments",
                "activitat_inscripcions",
                "loteria_entregues",
            ] {
                tx.execute(&format!("UPDATE \"{t}\" SET observacions = NULL WHERE persona_id = ?"), [id])?;
            }
            tx.execute("UPDATE alumnes SET nia = NULL WHERE persona_id = ?", [id])?;
            tx.execute("UPDATE professors SET certificat_delictes = NULL WHERE persona_id = ?", [id])?;
            tx.execute("UPDATE tutories SET observacions = NULL WHERE tutor_id = ?", [id])?;
            // Els documents de la persona (consentiments, contractes…) porten dades seues: s'esborren amb el fitxer
            tx.execute("DELETE FROM documents WHERE persona_id = ?", [id])?;
            tx.execute(
                "UPDATE auditoria SET detall = NULL WHERE entitat = 'persones' AND element_id = ?",
                [id],
            )?;
            tx.execute(
                "INSERT INTO auditoria(usuari_id, usuari, accio, entitat, element_id) VALUES (?, ?, 'anonimitza', 'persones', ?)",
                params![
                    self.usuari.as_ref().map(|u| u.id),
                    self.usuari.as_ref().map(|u| u.usuari.clone()),
                    id
                ],
            )?;
            n += 1;
        }
        tx.commit()?;
        Ok(n)
    }
}
